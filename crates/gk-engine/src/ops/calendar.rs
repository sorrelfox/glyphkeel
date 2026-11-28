// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! The calendar operations: the caller's feeds (list, save, delete) and a
//! calendar's text once (`calendar.export`). The text and the files are in
//! `calendar.rs`.
//!
//! Rules: a feed belongs to the person who made it (the caller's typed
//! actor), as drafts do, and is not history; its folder is one the person
//! chose, an absolute path that exists, outside the workspace's own folder
//! (else the workspace's `exports` folder); a feed with titles of an
//! encrypted workspace needs the person's consent, because its file is not
//! encrypted.

use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use gk_api::ops::calendar::{
    CalendarExport, CalendarExportInput, CalendarExportOp, CalendarFeedDelete, CalendarFeedDeleted,
    CalendarFeedList, CalendarFeedListOp, CalendarFeedOutput, CalendarFeedRef, CalendarFeedSave,
    CalendarFeedSaveInput, CalendarOptions,
};
use gk_api::{OpError, descriptor};
use gk_core::Id;
use gk_store::rusqlite::params;
use serde_json::{Value, json};

use super::desc;
use super::lookup::b;
use super::settings::in_range;
use crate::calendar::{self, COLUMNS, Spec, StoredFeed, feed_row};
use crate::failure::Failure;
use crate::messages;
use crate::registry::{CommandFn, Registry};
use crate::write::WriteCtx;

/// The query of a calendar when none is given.
const DEFAULT_QUERY: &str = "is:open has:due";
/// The most feeds one person keeps.
const MAX_FEEDS: i64 = 50;

pub(super) fn register(r: &mut Registry) {
    r.query::<CalendarExportOp, _>(
        desc::<CalendarExportOp>(),
        |q, input: CalendarExportInput| {
            let options = CalendarOptions {
                spans: input.spans,
                milestones: input.milestones,
                versions: input.versions,
                sprints: input.sprints,
                closed_days: input.closed_days.unwrap_or(0),
                hide_titles: input.hide_titles,
                alarms: input.alarms,
            };
            in_range("closed_days", options.closed_days, 0, 365)?;
            let spec = Spec {
                name: input.name.unwrap_or_else(|| q.env.name.clone()),
                query: input.query.unwrap_or_else(|| DEFAULT_QUERY.to_owned()),
                options,
            };
            let (ics, events) = calendar::build(q.tx, &q.env.zone, q.now, &spec)?;
            Ok(CalendarExport { ics, events })
        },
    );
    r.engine_op::<CalendarFeedListOp, _>(desc::<CalendarFeedListOp>(), |engine, ctx, _| {
        let actor = (ctx.actor.kind.as_str(), ctx.actor.name.as_str());
        let feeds = engine
            .store
            .read(|tx| {
                let mut stmt = tx.prepare_cached(&format!(
                    "SELECT {COLUMNS} FROM calendar_feeds
                      WHERE actor_kind = ?1 AND actor_name = ?2 ORDER BY name, id"
                ))?;
                let rows = stmt
                    .query_map(params![actor.0, actor.1], feed_row)?
                    .collect::<Result<Vec<_>, _>>()?;
                Ok::<_, Failure>(rows)
            })
            .map_err(OpError::from)?;
        Ok(CalendarFeedList {
            items: feeds.iter().map(|f| engine.public_feed(f)).collect(),
            default_folder: engine
                .store
                .layout()
                .exports_dir()
                .to_string_lossy()
                .into_owned(),
            encrypted: engine.is_encrypted(),
        })
    });
    r.engine_op::<CalendarFeedSave, _>(desc::<CalendarFeedSave>(), |engine, ctx, input| {
        let encrypted = engine.is_encrypted();
        let f: CommandFn = Arc::new(move |w, _| {
            let id = save(w, &input, encrypted)?;
            Ok(Value::String(id.to_string()))
        });
        let op = descriptor("calendar.feed.save")
            .ok_or_else(|| OpError::storage("no calendar.feed.save"))?;
        let output = engine.execute_command(ctx, op, f, Value::Null)?;
        let shown = output.as_str().unwrap_or_default().to_owned();
        let id = shown.parse::<Id>().map_err(|_| not_found(&shown))?;
        // The file is written now, so the person can subscribe to it at
        // once.
        if let Err(e) = engine.write_calendar_feeds(true) {
            tracing::warn!(error = %e, "writing the calendar feeds failed");
        }
        let feed = one(engine, ctx, id)?;
        Ok(CalendarFeedOutput { feed })
    });
    r.engine_op::<CalendarFeedDelete, _>(desc::<CalendarFeedDelete>(), |engine, ctx, input| {
        let id = parse_id(&input)?;
        let actor = (ctx.actor.kind.as_str().to_owned(), ctx.actor.name.clone());
        let stored = engine
            .store
            .read(|tx| calendar::find(tx, (actor.0.as_str(), actor.1.as_str()), id))
            .map_err(OpError::from)?
            .ok_or_else(|| not_found(&input.id))?;
        let f: CommandFn = Arc::new(move |w, _| {
            w.tx().execute(
                "DELETE FROM calendar_feeds WHERE id = ?1 AND actor_kind = ?2 AND actor_name = ?3",
                params![b(id), actor.0, actor.1],
            )?;
            Ok(json!({}))
        });
        let op = descriptor("calendar.feed.delete")
            .ok_or_else(|| OpError::storage("no calendar.feed.delete"))?;
        engine.execute_command(ctx, op, f, Value::Null)?;
        let path = stored.path(engine.store.layout());
        let file_removed =
            path.is_file() && calendar::is_ours(&path) && std::fs::remove_file(&path).is_ok();
        Ok(CalendarFeedDeleted {
            id: input.id,
            file_removed,
        })
    });
}

fn not_found(id: &str) -> OpError {
    messages::not_found("calendar-feed-not-found", &[("id", id.to_owned())])
}

fn parse_id(input: &CalendarFeedRef) -> Result<Id, OpError> {
    input.id.parse::<Id>().map_err(|_| not_found(&input.id))
}

fn one(
    engine: &crate::Engine,
    ctx: &crate::Context,
    id: Id,
) -> Result<gk_api::ops::calendar::CalendarFeed, OpError> {
    let actor = (ctx.actor.kind.as_str(), ctx.actor.name.as_str());
    let stored = engine
        .store
        .read(|tx| calendar::find(tx, actor, id))
        .map_err(OpError::from)?
        .ok_or_else(|| not_found(&id.to_string()))?;
    Ok(engine.public_feed(&stored))
}

/// Checks a folder the person chose for a feed: an absolute path that
/// exists, outside the workspace's own folder unless it is its `exports`
/// folder.
fn check_folder(layout: &gk_store::WorkspaceLayout, text: &str) -> Result<PathBuf, Failure> {
    let field = "folder";
    let path = PathBuf::from(text.trim());
    let shown = [("path", text.trim().to_owned())];
    if text.trim().is_empty()
        || !path.is_absolute()
        || path.components().any(|c| matches!(c, Component::ParentDir))
    {
        return Err(messages::invalid(
            field,
            "backup-folder-not-absolute",
            &shown,
        ));
    }
    let real = gk_store::canonical_path(&path)
        .ok()
        .filter(|p| p.is_dir())
        .ok_or_else(|| messages::invalid(field, "calendar-folder-missing", &shown))?;
    let root = gk_store::canonical_path(layout.root()).unwrap_or_else(|_| layout.root().into());
    let exports =
        gk_store::canonical_path(&layout.exports_dir()).unwrap_or_else(|_| layout.exports_dir());
    let inside = |p: &Path| p.starts_with(&root) && !p.starts_with(&exports);
    if inside(&real) {
        return Err(messages::invalid(
            field,
            "backup-folder-inside-workspace",
            &shown,
        ));
    }
    Ok(path.components().collect())
}

/// Saves the caller's feed as `input` describes; returns its ID.
fn save(
    w: &mut WriteCtx<'_>,
    input: &CalendarFeedSaveInput,
    encrypted: bool,
) -> Result<Id, Failure> {
    let caller = w.caller().clone();
    let actor = (caller.actor.kind.as_str(), caller.actor.name.as_str());
    let name = input.name.trim();
    if name.is_empty() || name.chars().count() > 100 {
        return Err(messages::invalid("name", "calendar-feed-name", &[]));
    }
    let query = if input.query.trim().is_empty() {
        DEFAULT_QUERY.to_owned()
    } else {
        input.query.trim().to_owned()
    };
    if query.chars().count() > 2000 {
        return Err(messages::invalid("query", "calendar-feed-query-long", &[]));
    }
    // A query with a mistake is refused here, with its problem.
    crate::ops::query::compile(w.tx(), w.zone(), w.now(), &query, "query")?;
    in_range("options.closed_days", input.options.closed_days, 0, 365)?;
    let folder = input
        .folder
        .as_deref()
        .map(|f| check_folder(w.layout(), f))
        .transpose()?
        .map(|p| p.to_string_lossy().into_owned());
    let plaintext_ok = input.allow_plaintext;
    if encrypted && input.enabled && !input.options.hide_titles && !plaintext_ok {
        return Err(messages::invalid(
            "allow_plaintext",
            "calendar-feed-plaintext",
            &[],
        ));
    }
    let existing = match &input.id {
        Some(text) => {
            let id = text
                .parse::<Id>()
                .map_err(|_| Failure::Op(not_found(text)))?;
            Some(calendar::find(w.tx(), actor, id)?.ok_or_else(|| Failure::Op(not_found(text)))?)
        }
        None => None,
    };
    let file_name = match &existing {
        Some(feed) if feed.folder == folder => feed.file_name.clone(),
        _ => free_file_name(w, &folder, name, existing.as_ref().map(|f| f.id))?,
    };
    let options = serde_json::to_string(&input.options).map_err(|e| {
        Failure::Op(messages::storage(
            "storage-json",
            &[("error", e.to_string())],
        ))
    })?;
    let now = w.now();
    let id = match existing {
        Some(feed) => {
            w.tx().execute(
                "UPDATE calendar_feeds SET name = ?2, query = ?3, options = ?4, folder = ?5,
                        file_name = ?6, enabled = ?7, plaintext_ok = ?8, updated_at = ?9
                  WHERE id = ?1",
                params![
                    b(feed.id),
                    name,
                    query,
                    options,
                    folder,
                    file_name,
                    input.enabled,
                    plaintext_ok,
                    now
                ],
            )?;
            feed.id
        }
        None => {
            let count: i64 = w.tx().query_row(
                "SELECT count(*) FROM calendar_feeds WHERE actor_kind = ?1 AND actor_name = ?2",
                params![actor.0, actor.1],
                |r| r.get(0),
            )?;
            if count >= MAX_FEEDS {
                return Err(messages::invalid(
                    "name",
                    "calendar-feed-too-many",
                    &[("max", MAX_FEEDS.to_string())],
                ));
            }
            let id = Id::generate_at(u64::try_from(now).unwrap_or(0));
            w.tx().execute(
                "INSERT INTO calendar_feeds (id, actor_kind, actor_name, name, query, options,
                        folder, file_name, enabled, plaintext_ok, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?11)",
                params![
                    b(id),
                    actor.0,
                    actor.1,
                    name,
                    query,
                    options,
                    folder,
                    file_name,
                    input.enabled,
                    plaintext_ok,
                    now
                ],
            )?;
            id
        }
    };
    Ok(id)
}

/// A file name for feed `name` in `folder` that no other feed there uses.
fn free_file_name(
    w: &WriteCtx<'_>,
    folder: &Option<String>,
    name: &str,
    except: Option<Id>,
) -> Result<String, Failure> {
    let mut stmt = w.tx().prepare_cached(&format!(
        "SELECT {COLUMNS} FROM calendar_feeds WHERE folder IS ?1"
    ))?;
    let taken: Vec<StoredFeed> = stmt
        .query_map([folder], feed_row)?
        .collect::<Result<Vec<_>, _>>()?;
    let base = calendar::file_name_for(name);
    let stem = base.trim_end_matches(".ics").to_owned();
    let mut candidate = base;
    let mut n = 2;
    while taken
        .iter()
        .any(|f| Some(f.id) != except && f.file_name == candidate)
    {
        candidate = format!("{stem}-{n}.ics");
        n += 1;
    }
    Ok(candidate)
}
