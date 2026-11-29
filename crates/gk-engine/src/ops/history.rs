// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! The activity log, revert, Undo and Redo.
//!
//! Every history row stores the fields a command changed, each with its
//! value before and after, and the inverse change (`{"set": {field:
//! before}}`). Reverting a group applies the inverse as a new command, after
//! checking that every field still has the value the group left there; a
//! group that something changed since is skipped, never overwritten.
//!
//! Each kind of item has an applier that reads and writes its fields. Kinds
//! without one can't be reverted yet and are reported as skipped.

use std::collections::BTreeMap;

use gk_api::OpError;
use gk_api::ops::agent::AgentSessionsInput;
use gk_api::ops::common::{Actor, ActorKind, DEFAULT_LIMIT, MAX_LIMIT, Via};
use gk_api::ops::history::{
    ActivityEntry, ActivityPage, ActivityQuery, ActivityTask, FieldChange, HistoryFeed,
    HistoryRedo, HistoryRevert, HistoryUndo, RevertResult, SkippedGroup, UndoResult,
};
use gk_core::Id;
use gk_store::StoreError;
use gk_store::rusqlite::types::Value as SqlValue;
use gk_store::rusqlite::{OptionalExtension, Row, Transaction, params, params_from_iter};
use serde_json::{Map, Value};

use super::description::{self, Owner};
use super::{
    agent, board, claim, comment, custom_field, desc, fields, file, gantt_layout, list_layout,
    lookup, project, relation, reminder, settings, sprint, task, time, trash, version, view, wiki,
    work_kind,
};
use super::{
    automation, baseline, dashboard, file_version, folder, git, recurrence, template, workdays,
};
use crate::failure::Failure;
use crate::messages;
use crate::registry::{QueryCtx, Registry};
use crate::time::rfc3339;
use crate::write::WriteCtx;

pub(super) fn register(r: &mut Registry) {
    r.query::<HistoryFeed, _>(desc::<HistoryFeed>(), feed);
    r.engine_op::<HistoryRevert, _>(desc::<HistoryRevert>(), |engine, ctx, input| {
        let mut groups = Vec::new();
        for g in &input.groups {
            groups.push(parse_id("groups", g)?);
        }
        if let Some(session) = &input.session {
            let session = session_id(ctx.session, session)?;
            let of_session = engine
                .store()
                .read(|tx| session_groups(tx, session).map_err(Failure::from))
                .map_err(OpError::from)?;
            groups.extend(of_session);
        }
        if groups.is_empty() {
            return Err(messages::hint(
                messages::with("history-revert-what", &[], OpError::invalid),
                "history-revert-what-hint",
                &[],
            ));
        }
        let newest_first = engine
            .store()
            .read(|tx| newest_first(tx, groups).map_err(Failure::from))
            .map_err(OpError::from)?;
        engine.revert(ctx, "history.revert", newest_first, input.dry_run)
    });
    r.engine_op::<HistoryUndo, _>(desc::<HistoryUndo>(), |engine, ctx, _| {
        let (target, group, op) = engine.undo_or_redo(ctx, false)?;
        Ok(UndoResult {
            target: target.to_string(),
            group: group.to_string(),
            op,
        })
    });
    r.engine_op::<HistoryRedo, _>(desc::<HistoryRedo>(), |engine, ctx, _| {
        let (target, group, op) = engine.undo_or_redo(ctx, true)?;
        Ok(UndoResult {
            target: target.to_string(),
            group: group.to_string(),
            op,
        })
    });
}

fn parse_id(field: &str, text: &str) -> Result<Id, OpError> {
    text.parse().map_err(|_| {
        messages::hint(
            messages::invalid_at(field, "input-not-an-id", &[("text", text.to_owned())]),
            "input-id-hint",
            &[],
        )
    })
}

fn session_id(own: Option<Id>, text: &str) -> Result<Id, OpError> {
    if text == "current" {
        own.ok_or_else(|| messages::invalid_at("session", "history-no-session", &[]))
    } else {
        parse_id("session", text)
    }
}

/// The activity rows of one task: its own (fields and description
/// revisions), its comments', its time entries', its files' (also those on
/// its comments) and its links', live or removed. Takes the task's ID seven
/// times as bytes, then four times as text.
const OF_TASK: &str = "(
    (entity_kind = 'task' AND entity_id = ?)
    OR (entity_kind = 'comment'
        AND entity_id IN (SELECT id FROM comments WHERE task_id = ?))
    OR (entity_kind = 'time_entry'
        AND entity_id IN (SELECT id FROM time_entries WHERE task_id = ?))
    OR (entity_kind = 'attachment'
        AND entity_id IN (SELECT id FROM attachments
                           WHERE (owner_kind = 'task' AND owner_id = ?)
                              OR (owner_kind = 'comment'
                                  AND owner_id IN (SELECT id FROM comments WHERE task_id = ?))))
    OR (entity_kind = 'relation'
        AND (entity_id IN (SELECT id FROM task_relations WHERE from_task = ? OR to_task = ?)
             OR ? = json_extract(changes, '$.fields.link.before.from')
             OR ? = json_extract(changes, '$.fields.link.before.to')
             OR ? = json_extract(changes, '$.fields.link.after.from')
             OR ? = json_extract(changes, '$.fields.link.after.to'))))";

/// The activity rows of one project and its sub-projects, also those in
/// the trash. Takes the project's ID once.
const OF_PROJECT: &str = "project_id IN (
    WITH RECURSIVE tree(id) AS (
        SELECT ?
        UNION SELECT p.id FROM projects p JOIN tree ON p.parent_id = tree.id)
    SELECT id FROM tree)";

pub(crate) fn feed(q: &QueryCtx<'_>, input: ActivityQuery) -> Result<ActivityPage, Failure> {
    let limit = input.limit.unwrap_or(DEFAULT_LIMIT);
    if !(1..=MAX_LIMIT).contains(&limit) {
        return Err(messages::invalid_at(
            "limit",
            "input-limit",
            &[("max", MAX_LIMIT.to_string())],
        )
        .into());
    }
    let mut filters: Vec<&str> = Vec::new();
    let mut args: Vec<SqlValue> = Vec::new();
    if let Some(session) = &input.session {
        filters.push("session_id = ?");
        args.push(SqlValue::Blob(
            session_id(q.caller.session, session)?.as_bytes().to_vec(),
        ));
    }
    if let Some(actor) = &input.actor {
        filters.push("lower(actor_name) = lower(?)");
        args.push(SqlValue::Text(actor.clone()));
    }
    if let Some(kind) = input.actor_kind {
        filters.push("actor_kind = ?");
        args.push(SqlValue::Text(kind.as_str().to_owned()));
    }
    if let Some(project) = &input.project {
        let root = lookup::project(q.tx, "project", project)?.id;
        filters.push(OF_PROJECT);
        args.push(SqlValue::Blob(root.as_bytes().to_vec()));
    }
    let day = |field: &str, text: &str| task::parse_date(q.tx, &q.env.zone, q.now, field, text);
    let from = input.from.as_deref().map(|t| day("from", t)).transpose()?;
    let to = input.to.as_deref().map(|t| day("to", t)).transpose()?;
    if let (Some(from), Some(to)) = (from, to)
        && to < from
    {
        return Err(messages::invalid("to", "activity-to-before-from", &[]));
    }
    if let Some(from) = from {
        filters.push("at >= ?");
        args.push(SqlValue::Integer(q.env.zone.moment(from, 0)));
    }
    if let Some(to) = to {
        let next = to.add_days(1).map_err(|e| task::invalid("to", e))?;
        filters.push("at < ?");
        args.push(SqlValue::Integer(q.env.zone.moment(next, 0)));
    }
    match input.imported {
        Some(true) => filters.push(IS_IMPORTED),
        Some(false) => filters.push(NOT_IMPORTED),
        None => {}
    }
    if let Some(group) = &input.group {
        filters.push("group_id = ?");
        args.push(SqlValue::Blob(
            parse_id("group", group)?.as_bytes().to_vec(),
        ));
    }
    if let Some(task) = &input.task {
        let id = match task.trim().parse::<Id>() {
            Ok(id) => id,
            Err(_) => lookup::task(q.tx, "task", task)?.id,
        };
        filters.push(OF_TASK);
        let blob = SqlValue::Blob(id.as_bytes().to_vec());
        let text = SqlValue::Text(id.to_string());
        args.extend([blob.clone(), blob.clone(), blob.clone(), blob.clone()]);
        args.extend([blob.clone(), blob.clone(), blob]);
        args.extend(std::iter::repeat_n(text, 4));
    }
    let base = if filters.is_empty() {
        String::new()
    } else {
        format!("WHERE {}", filters.join(" AND "))
    };
    let total: i64 = q.tx.query_row(
        &format!("SELECT count(*) FROM activity {base}"),
        params_from_iter(args.iter()),
        |r| r.get(0),
    )?;

    let mut page_filters = filters.clone();
    let mut page_args = args.clone();
    if let Some(cursor) = &input.cursor {
        let seq: i64 = cursor
            .parse()
            .map_err(|_| messages::invalid_at("cursor", "input-cursor-unknown", &[]))?;
        page_filters.push("seq < ?");
        page_args.push(SqlValue::Integer(seq));
    }
    page_args.push(SqlValue::Integer(i64::from(limit) + 1));
    let page_where = if page_filters.is_empty() {
        String::new()
    } else {
        format!("WHERE {}", page_filters.join(" AND "))
    };
    let mut stmt = q.tx.prepare(&format!(
        "SELECT seq, group_id, at, op, actor_kind, actor_name, via, session_id, project_id,
                entity_kind, entity_id, changes, reverted_by
           FROM activity {page_where} ORDER BY seq DESC LIMIT ?"
    ))?;
    let mut items = stmt
        .query_map(params_from_iter(page_args.iter()), entry)?
        .collect::<Result<Vec<_>, _>>()?;
    let next_cursor = if items.len() > limit as usize {
        items.truncate(limit as usize);
        items.last().map(|e| e.seq.to_string())
    } else {
        None
    };
    for item in &mut items {
        item.task = task_of(q.tx, &item.entity, &item.id)?;
    }
    let sessions = if input.sessions {
        Some(agent::list(q.tx, &AgentSessionsInput::default())?.items)
    } else {
        None
    };
    Ok(ActivityPage {
        items,
        total: u64::try_from(total).unwrap_or(0),
        next_cursor,
        sessions,
    })
}

/// The task an item of the log belongs to, as it is now: the task itself,
/// or the task of a comment, time entry or file.
pub(crate) fn task_of(
    tx: &Transaction<'_>,
    entity: &str,
    id: &str,
) -> Result<Option<ActivityTask>, Failure> {
    let owner = match entity {
        fields::TASK => "?1",
        comment::ENTITY => "(SELECT task_id FROM comments WHERE id = ?1)",
        time::ENTRY => "(SELECT task_id FROM time_entries WHERE id = ?1)",
        recurrence::ENTITY => "(SELECT current_task FROM task_series WHERE id = ?1)",
        file::ENTITY => {
            "(SELECT CASE a.owner_kind
                       WHEN 'task' THEN a.owner_id
                       WHEN 'comment' THEN (SELECT c.task_id FROM comments c WHERE c.id = a.owner_id)
                     END
                FROM attachments a WHERE a.id = ?1)"
        }
        file_version::ENTITY => {
            "(SELECT CASE a.owner_kind
                       WHEN 'task' THEN a.owner_id
                       WHEN 'comment' THEN (SELECT c.task_id FROM comments c WHERE c.id = a.owner_id)
                     END
                FROM attachment_versions v JOIN attachments a ON a.id = v.attachment_id
               WHERE v.id = ?1)"
        }
        _ => return Ok(None),
    };
    let Ok(id) = id.parse::<Id>() else {
        return Ok(None);
    };
    let found = tx
        .query_row(
            &format!(
                "SELECT t.id, p.key || '-' || t.number, t.title
                   FROM tasks t JOIN projects p ON p.id = t.project_id
                  WHERE t.id = {owner}"
            ),
            [id.as_bytes().as_slice()],
            |r| Ok((id_at(r, 0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?)),
        )
        .optional()?;
    Ok(found.and_then(|(id, key, title)| id.map(|id| ActivityTask { id, key, title })))
}

fn id_at(r: &Row<'_>, i: usize) -> gk_store::rusqlite::Result<Option<String>> {
    let bytes: Option<Vec<u8>> = r.get(i)?;
    Ok(bytes
        .and_then(|b| Id::from_slice(&b).ok())
        .map(|id| id.to_string()))
}

fn entry(r: &Row<'_>) -> gk_store::rusqlite::Result<ActivityEntry> {
    let changes: String = r.get(11)?;
    let changes = serde_json::from_str::<Value>(&changes).ok();
    let confirmed_by_person = changes
        .as_ref()
        .and_then(|v| v.get("confirmed"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let approved_by_person = changes
        .as_ref()
        .and_then(|v| v.get("approved"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let imported_from = changes.as_ref().and_then(imported_from);
    let moved_by_scheduling = changes
        .as_ref()
        .and_then(|v| v.get(crate::write::SCHEDULED))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let mut fields = changes
        .and_then(|v| v.get("fields").cloned())
        .and_then(|f| serde_json::from_value::<BTreeMap<String, FieldChange>>(f).ok())
        .unwrap_or_default();
    for change in fields.values_mut() {
        change.cut_long_text();
    }
    let kind: String = r.get(4)?;
    let via: String = r.get(6)?;
    Ok(ActivityEntry {
        seq: r.get(0)?,
        group: id_at(r, 1)?.unwrap_or_default(),
        at: rfc3339(r.get(2)?),
        op: r.get(3)?,
        actor: Actor {
            kind: ActorKind::from_stored(&kind),
            name: r.get(5)?,
        },
        via: match via.as_str() {
            "cli" => Via::Cli,
            "mcp" => Via::Mcp,
            _ => Via::App,
        },
        session: id_at(r, 7)?,
        project: id_at(r, 8)?,
        entity: r.get(9)?,
        id: id_at(r, 10)?.unwrap_or_default(),
        fields,
        task: None,
        reverted_by: id_at(r, 12)?,
        confirmed_by_person,
        approved_by_person,
        imported_from,
        moved_by_scheduling,
    })
}

/// Where a history row was imported from with its original time: the
/// tool an import read (`imported_from`), or `archive` for the rows of an
/// imported archive.
fn imported_from(changes: &Value) -> Option<String> {
    if let Some(source) = changes.get(IMPORTED_FROM).and_then(Value::as_str) {
        return Some(source.to_owned());
    }
    changes
        .get("imported")
        .and_then(Value::as_bool)
        .filter(|b| *b)
        .map(|_| "archive".to_owned())
}

/// The key of a history row's changes that names the tool it was imported
/// from; such rows keep the tool's own time and are never reverted.
pub(crate) const IMPORTED_FROM: &str = "imported_from";

/// The condition on `activity` that leaves out the rows imported with
/// their original times.
pub(crate) const NOT_IMPORTED: &str = "NOT (json_type(changes, '$.imported_from') IS NOT NULL \
     OR coalesce(json_extract(changes, '$.imported'), 0) = 1)";

/// The condition on `activity` that picks the rows imported with their
/// original times.
pub(crate) const IS_IMPORTED: &str = "(json_type(changes, '$.imported_from') IS NOT NULL \
     OR json_extract(changes, '$.imported') = 1)";

/// The operation that made `group`.
pub(crate) fn group_op(tx: &Transaction<'_>, group: Id) -> Result<Option<String>, StoreError> {
    Ok(tx
        .query_row(
            "SELECT op FROM activity WHERE group_id = ?1 LIMIT 1",
            [group.as_bytes().as_slice()],
            |r| r.get(0),
        )
        .optional()?)
}

/// The groups of `session` that are not reverted yet.
fn session_groups(tx: &Transaction<'_>, session: Id) -> Result<Vec<Id>, StoreError> {
    let mut stmt = tx.prepare(
        "SELECT DISTINCT group_id FROM activity
          WHERE session_id = ?1 AND reverted_by IS NULL AND entity_kind <> 'proposal'",
    )?;
    let rows = stmt.query_map([session.as_bytes().as_slice()], |r| r.get::<_, Vec<u8>>(0))?;
    let mut out = Vec::new();
    for bytes in rows {
        if let Ok(id) = Id::from_slice(&bytes?) {
            out.push(id);
        }
    }
    Ok(out)
}

/// `groups` without repeats, the newest (highest sequence number) first;
/// unknown groups last, in the order given.
fn newest_first(tx: &Transaction<'_>, groups: Vec<Id>) -> Result<Vec<Id>, StoreError> {
    let mut keyed = Vec::new();
    for g in groups {
        if keyed.iter().any(|(_, k)| *k == g) {
            continue;
        }
        let seq: Option<i64> = tx.query_row(
            "SELECT max(seq) FROM activity WHERE group_id = ?1",
            [g.as_bytes().as_slice()],
            |r| r.get(0),
        )?;
        keyed.push((seq.unwrap_or(i64::MIN), g));
    }
    keyed.sort_by_key(|k| std::cmp::Reverse(k.0));
    Ok(keyed.into_iter().map(|(_, g)| g).collect())
}

/// The fields of a row that revert writes back: all of them, or for a row
/// that created an item, only its existence.
fn revertible_fields(row: &GroupRow) -> Vec<&String> {
    match row.fields.keys().find(|f| *f == "created") {
        Some(created) => vec![created],
        None => row.fields.keys().collect(),
    }
}

/// The current value of a recorded field, as history records it; `None`
/// (outer) when this kind of change can't be reverted.
pub(crate) fn current(
    tx: &Transaction<'_>,
    entity: &str,
    id: Id,
    field: &str,
) -> Result<Option<Option<Value>>, StoreError> {
    if entity == custom_field::ENTITY
        || (entity == fields::TASK && field.starts_with(custom_field::VALUE_PREFIX))
    {
        return custom_field::current(tx, entity, id, field);
    }
    Ok(Some(match (entity, field) {
        (settings::ENTITY, _) => settings::raw(tx, field)?,
        (board::ENTITY, "settings") => board::raw(tx, id)?,
        (list_layout::ENTITY, list_layout::FIELD) => list_layout::raw(tx, id)?,
        (gantt_layout::ENTITY, gantt_layout::FIELD) => gantt_layout::raw(tx, id)?,
        (view::ENTITY, view::RECORD) => view::raw(tx, id)?,
        (template::ENTITY, template::RECORD) => template::raw(tx, id)?,
        (recurrence::ENTITY, recurrence::RECORD) => recurrence::raw(tx, id)?,
        (automation::ENTITY, automation::RECORD) => automation::raw(tx, id)?,
        (dashboard::ENTITY, dashboard::RECORD) => dashboard::raw(tx, id)?,
        (folder::ENTITY, folder::RECORD) => folder::raw(tx, id)?,
        (baseline::ENTITY, baseline::RECORD) => baseline::raw(tx, id)?,
        (baseline::ENTITY, baseline::TASKS) => baseline::raw_tasks(tx, id)?,
        (workdays::ENTITY, workdays::RECORD) => workdays::raw(tx, id)?,
        (git::ENTITY, git::RECORD) => git::raw(tx, id)?,
        (git::SETTINGS, git::TEMPLATE) => git::raw_template(tx, id)?,
        (version::ENTITY, version::RECORD) => version::raw(tx, id)?,
        (sprint::ENTITY, sprint::RECORD) => sprint::raw(tx, id)?,
        (_, "deleted" | trash::PURGED) => return Ok(None),
        (fields::PROJECT | fields::TASK | fields::WIKI, trash::TRASHED) => {
            trash::raw_trashed(tx, entity, id)?
        }
        (fields::PROJECT, "imported") => trash::raw_imported(tx, id)?,
        (relation::ENTITY, "link") => relation::raw(tx, id)?,
        (comment::ENTITY, "created" | "trashed") => comment::raw_life(tx, id, field)?,
        (comment::ENTITY, "body") => comment::raw_body(tx, id)?,
        (file::ENTITY, "created" | "trashed") => file::raw_life(tx, id, field)?,
        (file::ENTITY, file_version::CURRENT) => file_version::raw_current(tx, id)?,
        (file_version::ENTITY, "created" | "trashed") => file_version::raw_life(tx, id, field)?,
        (time::ENTRY, "created" | "trashed") => time::raw_life(tx, id, field)?,
        (time::ENTRY, "date" | "minutes" | "note" | time::WORK_KIND_FIELD) => {
            time::raw_field(tx, id, field)?
        }
        (work_kind::ENTITY, work_kind::RECORD) => work_kind::raw(tx, id)?,
        (time::TIMER, "timer") => time::raw_timer(tx)?,
        (fields::TASK, "reminder") => reminder::raw(tx, id)?,
        (fields::TASK, "claim") => claim::raw(tx, id)?,
        (fields::PROJECT | fields::TASK, "description") | (fields::WIKI, "body") => {
            match Owner::of_entity(entity, id) {
                Some(owner) => description::raw(tx, owner)?,
                None => return Ok(None),
            }
        }
        (fields::WIKI, "created") => wiki::raw_life(tx, id)?,
        (fields::PROJECT | fields::TASK, "created") => {
            let table = if entity == fields::TASK {
                "tasks"
            } else {
                "projects"
            };
            let live: Option<bool> = tx
                .query_row(
                    &format!("SELECT deleted_at IS NULL FROM {table} WHERE id = ?1"),
                    [id.as_bytes().as_slice()],
                    |r| r.get(0),
                )
                .optional()?;
            live.filter(|l| *l).map(Value::Bool)
        }
        (fields::STATUS | fields::TYPE | fields::LABEL, "created") => {
            let table = match entity {
                fields::STATUS => "statuses",
                fields::TYPE => "task_types",
                _ => "labels",
            };
            let exists: Option<i64> = tx
                .query_row(
                    &format!("SELECT 1 FROM {table} WHERE id = ?1"),
                    [id.as_bytes().as_slice()],
                    |r| r.get(0),
                )
                .optional()?;
            exists.map(|_| Value::Bool(true))
        }
        (fields::TASK, "labels") => {
            let ids = task::label_ids(tx, id).map_err(|e| match e {
                Failure::Store(s) => s,
                Failure::Op(o) => StoreError::Corrupt(o.message),
                Failure::SnapshotFirst { .. } => StoreError::Corrupt(String::new()),
            })?;
            task::labels_value(&ids)
        }
        (entity, field) if fields::is_column(entity, field) => fields::read(tx, entity, id, field)?,
        _ => return Ok(None),
    }))
}

/// Writes a recorded value back and records that change.
fn apply(
    w: &mut WriteCtx<'_>,
    entity: &str,
    id: Id,
    project: Option<Id>,
    field: &str,
    value: Option<Value>,
) -> Result<(), Failure> {
    if entity == custom_field::ENTITY
        || (entity == fields::TASK && field.starts_with(custom_field::VALUE_PREFIX))
    {
        return custom_field::apply(w, entity, id, project, field, value);
    }
    match (entity, field) {
        (settings::ENTITY, _) => settings::write_raw(w, field, value),
        (board::ENTITY, "settings") => {
            let before = board::raw(w.tx(), id)?;
            board::write_raw(w, id, value.as_ref())?;
            w.record_field(entity, id, project, field, before, value);
            Ok(())
        }
        (list_layout::ENTITY, list_layout::FIELD) => {
            let before = list_layout::raw(w.tx(), id)?;
            list_layout::write_raw(w, id, value.as_ref())?;
            w.record_field(entity, id, project, field, before, value);
            Ok(())
        }
        (gantt_layout::ENTITY, gantt_layout::FIELD) => {
            let before = gantt_layout::raw(w.tx(), id)?;
            gantt_layout::write_raw(w, id, value.as_ref())?;
            w.record_field(entity, id, project, field, before, value);
            Ok(())
        }
        (view::ENTITY, view::RECORD) => {
            let before = view::raw(w.tx(), id)?;
            view::write_raw(w, id, value.as_ref())?;
            w.record_field(entity, id, project, field, before, value);
            Ok(())
        }
        (template::ENTITY, template::RECORD) => {
            let before = template::raw(w.tx(), id)?;
            template::write_raw(w, id, value.as_ref())?;
            w.record_field(entity, id, project, field, before, value);
            Ok(())
        }
        (recurrence::ENTITY, recurrence::RECORD) => {
            let before = recurrence::raw(w.tx(), id)?;
            recurrence::write_raw(w, id, value.as_ref())?;
            w.record_field(entity, id, project, field, before, value);
            Ok(())
        }
        (automation::ENTITY, automation::RECORD) => {
            let before = automation::raw(w.tx(), id)?;
            automation::write_raw(w, id, value.as_ref())?;
            w.record_field(entity, id, project, field, before, value);
            Ok(())
        }
        (dashboard::ENTITY, dashboard::RECORD) => {
            let before = dashboard::raw(w.tx(), id)?;
            dashboard::write_raw(w, id, value.as_ref())?;
            w.record_field(entity, id, project, field, before, value);
            Ok(())
        }
        (folder::ENTITY, folder::RECORD) => folder::apply(w, id, value),
        (baseline::ENTITY, baseline::RECORD | baseline::TASKS) => {
            baseline::apply(w, id, project, field, value)
        }
        (workdays::ENTITY, workdays::RECORD) => workdays::apply(w, id, project, value),
        (git::ENTITY, git::RECORD) => git::apply(w, id, project, value),
        (git::SETTINGS, git::TEMPLATE) => git::apply_template(w, id, value),
        (version::ENTITY, version::RECORD) => {
            let before = version::raw(w.tx(), id)?;
            version::write_raw(w, id, value.as_ref())?;
            w.record_field(entity, id, project, field, before, value);
            Ok(())
        }
        (sprint::ENTITY, sprint::RECORD) => {
            let before = sprint::raw(w.tx(), id)?;
            sprint::write_raw(w, id, value.as_ref())?;
            w.record_field(entity, id, project, field, before, value);
            Ok(())
        }
        (fields::PROJECT | fields::TASK | fields::WIKI, trash::TRASHED) => {
            trash::set_row(w, entity, id, project, field, value.is_some()).map(drop)
        }
        (fields::PROJECT, "imported") => {
            trash::set_row(w, entity, id, project, field, value.is_none()).map(drop)
        }
        (relation::ENTITY, "link") => relation::apply(w, id, project, value),
        (comment::ENTITY, "created" | "trashed") => comment::set_live(w, id, project, field, value),
        (comment::ENTITY, "body") => {
            let body = value.as_ref().and_then(Value::as_str).unwrap_or_default();
            comment::set_body(w, id, project, body).map(drop)
        }
        (file::ENTITY, "created" | "trashed") => file::set_live(w, id, project, field, value),
        (file::ENTITY, file_version::CURRENT) => file_version::apply_current(w, id, project, value),
        (file_version::ENTITY, "created" | "trashed") => {
            file_version::set_live(w, id, project, field, value)
        }
        (time::ENTRY, "created" | "trashed") => time::set_live(w, id, project, field, value),
        (time::ENTRY, "date" | "minutes" | "note" | time::WORK_KIND_FIELD) => {
            time::apply_field(w, id, project, field, value)
        }
        (work_kind::ENTITY, work_kind::RECORD) => {
            let before = work_kind::raw(w.tx(), id)?;
            work_kind::write_raw(w, id, value.as_ref())?;
            w.record_field(entity, id, project, field, before, value);
            Ok(())
        }
        (time::TIMER, "timer") => time::apply_timer(w, value.as_ref()),
        (fields::TASK, "reminder") => reminder::write_value(w, id, project, value),
        (fields::TASK, "claim") => claim::apply(w, id, project, value),
        (fields::PROJECT | fields::TASK, "description") | (fields::WIKI, "body") => {
            match Owner::of_entity(entity, id) {
                Some(owner) => description::restore(w, owner, project, value.as_ref()),
                None => Ok(()),
            }
        }
        (fields::WIKI, "created") => wiki::set_live(w, id, project, value),
        (fields::WIKI, _) => wiki::apply_field(w, id, project, field, value),
        (fields::PROJECT | fields::TASK, "created") => {
            let is_task = entity == fields::TASK;
            let (table, child) = if is_task {
                (
                    "tasks",
                    "SELECT count(*) FROM tasks WHERE parent_id = ?1 AND deleted_at IS NULL",
                )
            } else {
                (
                    "projects",
                    "SELECT (SELECT count(*) FROM tasks WHERE project_id = ?1 AND deleted_at IS NULL)
                          + (SELECT count(*) FROM projects WHERE parent_id = ?1 AND deleted_at IS NULL)",
                )
            };
            if value.is_none() {
                let inside: i64 = w
                    .tx()
                    .query_row(child, [id.as_bytes().as_slice()], |r| r.get(0))?;
                if inside > 0 {
                    let id = if is_task {
                        "history-task-holds-subtasks"
                    } else {
                        "history-project-holds-items"
                    };
                    return Err(messages::conflict(id, &[]).into());
                }
                w.tx().execute(
                    &format!(
                        "UPDATE {table} SET deleted_at = ?2, deleted_group = ?3 WHERE id = ?1"
                    ),
                    params![
                        id.as_bytes().as_slice(),
                        w.now(),
                        w.group().as_bytes().as_slice()
                    ],
                )?;
            } else {
                w.tx().execute(
                    &format!(
                        "UPDATE {table} SET deleted_at = NULL, deleted_group = NULL WHERE id = ?1"
                    ),
                    [id.as_bytes().as_slice()],
                )?;
            }
            let before = (value.is_none()).then_some(Value::Bool(true));
            w.record_field(entity, id, project, field, before, value);
            Ok(())
        }
        (fields::STATUS | fields::TYPE | fields::LABEL, "created") => {
            if value.is_some() {
                return Err(messages::conflict(
                    "history-deleted-not-recreated",
                    &[("entity", entity.to_owned())],
                )
                .into());
            }
            let (table, used) = match entity {
                fields::STATUS => (
                    "statuses",
                    "SELECT count(*) FROM tasks WHERE status_id = ?1",
                ),
                fields::TYPE => (
                    "task_types",
                    "SELECT count(*) FROM tasks WHERE type_id = ?1",
                ),
                _ => ("labels", "SELECT 0"),
            };
            let n: i64 = if table == "labels" {
                0
            } else {
                w.tx()
                    .query_row(used, [id.as_bytes().as_slice()], |r| r.get(0))?
            };
            if n > 0 {
                return Err(messages::conflict(
                    "history-in-use",
                    &[("entity", entity.to_owned()), ("count", n.to_string())],
                )
                .into());
            }
            w.tx().execute(
                &format!("DELETE FROM {table} WHERE id = ?1"),
                [id.as_bytes().as_slice()],
            )?;
            w.record_field(entity, id, project, field, Some(Value::Bool(true)), None);
            Ok(())
        }
        (fields::TASK, "labels") => {
            let ids: Vec<Id> = value
                .as_ref()
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(|v| v.as_str()?.parse().ok()).collect())
                .unwrap_or_default();
            let project = project.ok_or_else(|| Failure::Op(OpError::storage("no project")))?;
            task::set_labels(w, id, project, &ids).map(drop)
        }
        (fields::PROJECT, "key") => {
            let old = fields::read(w.tx(), entity, id, field)?;
            if let (Some(Value::String(old)), Some(Value::String(new))) = (&old, &value) {
                project::rekey(w, id, old, new)?;
            }
            fields::set(w, entity, id, project, field, value).map(drop)
        }
        _ => {
            fields::set(w, entity, id, project, field, value)?;
            if entity == fields::TASK && field == "title" {
                task::refresh_text(w, id)?;
            }
            Ok(())
        }
    }
}

struct GroupRow {
    entity: String,
    id: Id,
    project: Option<Id>,
    fields: Map<String, Value>,
    inverse: Map<String, Value>,
    reverted: bool,
    /// The row came from an imported archive; its values may name items of
    /// another workspace, so it is never reverted.
    imported: bool,
}

fn group_rows(tx: &Transaction<'_>, group: Id) -> Result<Vec<GroupRow>, StoreError> {
    let mut stmt = tx.prepare_cached(
        "SELECT entity_kind, entity_id, changes, inverse, reverted_by IS NOT NULL, project_id
           FROM activity WHERE group_id = ?1 ORDER BY seq DESC",
    )?;
    let rows = stmt.query_map([group.as_bytes().as_slice()], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, Vec<u8>>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, Option<String>>(3)?,
            r.get::<_, bool>(4)?,
            r.get::<_, Option<Vec<u8>>>(5)?,
        ))
    })?;
    let mut out = Vec::new();
    for row in rows {
        let (entity, id, changes, inverse, reverted, project) = row?;
        let parsed = serde_json::from_str::<Value>(&changes).ok();
        // The history an import brought from another tool, with that
        // tool's times, is a record of the past: reverting the import
        // takes back what it made here and leaves the record.
        if parsed
            .as_ref()
            .is_some_and(|v| v.get(IMPORTED_FROM).is_some())
        {
            continue;
        }
        let imported = parsed
            .and_then(|v| v.get("imported").and_then(Value::as_bool))
            .unwrap_or(false);
        let object = |text: &str, key: &str| {
            serde_json::from_str::<Value>(text)
                .ok()
                .and_then(|v| v.get(key).and_then(Value::as_object).cloned())
                .unwrap_or_default()
        };
        out.push(GroupRow {
            entity,
            id: Id::from_slice(&id).map_err(|e| StoreError::Corrupt(e.to_string()))?,
            project: project.and_then(|p| Id::from_slice(&p).ok()),
            fields: object(&changes, "fields"),
            inverse: inverse.map(|i| object(&i, "set")).unwrap_or_default(),
            reverted,
            imported,
        });
    }
    Ok(out)
}

/// Settings only the person changes, in the app; a revert from anywhere
/// else leaves them alone.
const APP_ONLY_SETTINGS: &[&str] = &[
    "agent_max_profile",
    "agent_confirmations",
    super::agent::LIMITS_SETTING,
    super::agent::APPROVALS_SETTING,
    crate::backup::SETTING,
    crate::backup::SCHEDULE_SETTING,
];

/// Why a group can't be reverted: a message ID and its arguments.
type Reason = (&'static str, Vec<(&'static str, String)>);

/// Why `group` can't be reverted now by `caller`, or `None` if it can.
fn blocker(
    tx: &Transaction<'_>,
    rows: &[GroupRow],
    caller: &crate::Context,
) -> Result<Option<Reason>, StoreError> {
    if rows.is_empty() {
        return Ok(Some(("revert-no-group", vec![])));
    }
    if rows.iter().any(|r| r.reverted) {
        return Ok(Some(("revert-already", vec![])));
    }
    if rows.iter().any(|r| r.imported) {
        return Ok(Some(("revert-imported", vec![])));
    }
    // Rows come newest first. A field that a later row of the same group
    // changed again (an automation rule following the change) is checked
    // against that row only: reverting the group takes back both.
    let mut seen: std::collections::HashSet<(&str, Id, &str)> = std::collections::HashSet::new();
    for row in rows {
        let entity = || ("entity", row.entity.clone());
        if row.fields.is_empty() {
            return Ok(Some(("revert-deleted-for-good", vec![entity()])));
        }
        if row.entity == settings::ENTITY
            && caller.via != Via::App
            && row
                .fields
                .keys()
                .any(|f| APP_ONLY_SETTINGS.contains(&f.as_str()))
        {
            return Ok(Some(("revert-app-only-setting", vec![])));
        }
        for field in revertible_fields(row) {
            if !seen.insert((row.entity.as_str(), row.id, field.as_str())) {
                continue;
            }
            let after = row.fields.get(field).and_then(|c| c.get("after")).cloned();
            let Some(now) = current(tx, &row.entity, row.id, field)? else {
                return Ok(Some(if field == "deleted" {
                    ("revert-deleted", vec![entity()])
                } else {
                    ("revert-not-yet", vec![entity(), ("field", field.clone())])
                }));
            };
            if now != after {
                return Ok(Some((
                    "revert-changed-since",
                    vec![entity(), ("field", field.clone())],
                )));
            }
        }
    }
    Ok(None)
}

/// Reverts `groups` in the given order inside `w`'s transaction.
/// Whether the status or type `id` is used by tasks, all of them in
/// `made`.
fn only_used_by(tx: &Transaction<'_>, entity: &str, id: Id, made: &[Id]) -> Result<bool, Failure> {
    if made.is_empty() {
        return Ok(false);
    }
    let column = if entity == fields::STATUS {
        "status_id"
    } else {
        "type_id"
    };
    let mut stmt = tx.prepare(&format!("SELECT id FROM tasks WHERE {column} = ?1"))?;
    let users = stmt
        .query_map([id.as_bytes().as_slice()], |r| r.get::<_, Vec<u8>>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(!users.is_empty()
        && users
            .iter()
            .all(|u| Id::from_slice(u).is_ok_and(|u| made.contains(&u))))
}

pub(crate) fn revert_groups(
    w: &mut WriteCtx<'_>,
    groups: &[Id],
    dry_run: bool,
) -> Result<RevertResult, Failure> {
    let mut reverted = Vec::new();
    let mut skipped = Vec::new();
    for &group in groups {
        // A proposal's record (proposed, approved, rejected) stays as it
        // is: reverting an approved change takes back the change only.
        let (decisions, rows): (Vec<GroupRow>, Vec<GroupRow>) = group_rows(w.tx(), group)?
            .into_iter()
            .partition(|r| r.entity == super::proposal::ENTITY);
        let found = if rows.is_empty() && !decisions.is_empty() {
            Some(("revert-proposal", vec![]))
        } else {
            blocker(w.tx(), &rows, w.caller())?
        };
        if let Some((id, args)) = found {
            skipped.push(SkippedGroup {
                group: group.to_string(),
                reason: messages::text(id, &args),
                reason_id: id.to_owned(),
                reason_args: args.into_iter().map(|(k, v)| (k.to_owned(), v)).collect(),
            });
            continue;
        }
        if !dry_run {
            // The tasks the group made, which reverting it moves to the
            // trash: a status or type the group made for them stays while
            // they are there (an import makes both in one change).
            let made: Vec<Id> = rows
                .iter()
                .filter(|r| r.entity == fields::TASK && r.fields.contains_key("created"))
                .map(|r| r.id)
                .collect();
            for row in &rows {
                if matches!(row.entity.as_str(), fields::STATUS | fields::TYPE)
                    && row.fields.contains_key("created")
                    && only_used_by(w.tx(), &row.entity, row.id, &made)?
                {
                    continue;
                }
                let before = |field: &str| row.inverse.get(field).cloned().filter(|v| !v.is_null());
                let home = row.entity == fields::TASK
                    && row.fields.contains_key("project")
                    && row.fields.contains_key("number");
                if home {
                    task::set_home(w, row.id, row.project, before("project"), before("number"))?;
                }
                let mut order = revertible_fields(row);
                if row.entity == fields::TASK
                    && super::schedule::due_first(w.tx(), row.id, before("start_date").as_ref())?
                {
                    order.sort_by_key(|f| f.as_str() != "due_date");
                } else {
                    order.sort_by_key(|f| f.as_str() == "due_date");
                }
                for field in order {
                    if home && matches!(field.as_str(), "project" | "number") {
                        continue;
                    }
                    apply(w, &row.entity, row.id, row.project, field, before(field))?;
                }
            }
            w.tx().execute(
                "UPDATE activity SET reverted_by = ?2 WHERE group_id = ?1",
                params![group.as_bytes().as_slice(), w.group().as_bytes().as_slice()],
            )?;
        }
        reverted.push(group.to_string());
    }
    Ok(RevertResult {
        reverted,
        skipped,
        group: if dry_run { None } else { w.group_if_changed() },
    })
}
