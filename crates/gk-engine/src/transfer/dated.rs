// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Keeping an imported task's own dates: when the other tool says it was
//! made, moved and closed.
//!
//! A task is imported as every task is made, through `task.create`, and
//! its history row says so at the time of the import. Only an importer
//! then calls [`keep`], which gives the task its original creation, status
//! and close times and adds the history of its past: its creation and each
//! move between statuses, at the other tool's times. Those rows are in the
//! import's history group, by the person who imported, and marked with the
//! tool they came from. They have no inverse: undoing the import moves the
//! tasks to the trash and leaves the record. No operation takes a time from
//! its caller, so ordinary edits can't back-date anything.

use std::collections::BTreeMap;

use gk_api::ops::history::FieldChange;
use gk_core::{Id, StatusCategory};
use gk_store::rusqlite::params;
use serde_json::Value;

use crate::failure::Failure;
use crate::ops::fields::{TASK, id_value};
use crate::ops::lookup::{self, List, b};
use crate::ops::task;
use crate::write::{ImportedRow, WriteCtx};

/// The earliest time kept: 1 January 1990. Earlier times in a file are
/// taken as mistakes.
const EARLIEST: i64 = 631_152_000_000;

/// What another tool knows of a task's past, in milliseconds since the
/// epoch. Each part is optional.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct SourceDates {
    /// When it was made.
    pub(crate) created: Option<i64>,
    /// When it was closed (resolved, completed).
    pub(crate) closed: Option<i64>,
    /// When it last changed.
    pub(crate) updated: Option<i64>,
    /// When it entered the status it has now, when that is all the tool
    /// says (Jira's "Status Category Changed").
    pub(crate) entered: Option<i64>,
    /// Its moves into statuses of the project, oldest first.
    pub(crate) moves: Vec<(i64, Id)>,
    /// A sprint it was in and since when.
    pub(crate) sprint: Option<(Id, i64)>,
}

impl SourceDates {
    /// Whether there is anything to keep.
    pub(crate) fn is_empty(&self) -> bool {
        self.created.is_none()
            && self.closed.is_none()
            && self.updated.is_none()
            && self.entered.is_none()
            && self.moves.is_empty()
            && self.sprint.is_none()
    }
}

/// A time of the file, if it is one to keep: not before [`EARLIEST`] and
/// not after `now`.
fn usable(at: Option<i64>, now: i64) -> Option<i64> {
    at.filter(|t| (EARLIEST..=now).contains(t))
}

fn change(before: Option<Value>, after: Option<Value>) -> FieldChange {
    FieldChange {
        before,
        after,
        truncated: false,
    }
}

/// Gives the task `id`, which this command just made, the dates of
/// `dates` and records its past as history imported from `source`.
/// Returns whether anything was kept.
pub(crate) fn keep(
    w: &mut WriteCtx<'_>,
    id: Id,
    source: &'static str,
    dates: &SourceDates,
) -> Result<bool, Failure> {
    let now = w.now();
    let created = usable(dates.created, now);
    let closed = usable(dates.closed, now);
    let updated = usable(dates.updated, now);
    let entered = usable(dates.entered, now);
    let mut moves: Vec<(i64, Id)> = dates
        .moves
        .iter()
        .filter_map(|(at, s)| usable(Some(*at), now).map(|at| (at, *s)))
        .collect();
    moves.sort_by_key(|(at, _)| *at);
    if created.is_none()
        && closed.is_none()
        && entered.is_none()
        && moves.is_empty()
        && dates.sprint.is_none()
    {
        return Ok(false);
    }

    let Some(row) = lookup::task_by_id(w.tx(), id)? else {
        return Ok(false);
    };
    let Some(project) = lookup::project_by_id(w.tx(), row.project)? else {
        return Ok(false);
    };
    let current = row.status;
    let category = |w: &WriteCtx<'_>, s: Id| task::category_of(w.tx(), s);
    let current_closed = category(w, current)?.is_closed();
    let first_open = lookup::all(w.tx(), List::Statuses, project.id)?
        .into_iter()
        .find(|s| s.kind == StatusCategory::Todo.as_str())
        .map_or(current, |s| s.id);

    // The earliest moment known is the creation, if the file gives none.
    let earliest_given = [closed, entered, updated]
        .into_iter()
        .flatten()
        .chain(moves.first().map(|m| m.0))
        .min();
    let created = match (created, earliest_given) {
        (Some(c), Some(e)) => c.min(e),
        (Some(c), None) => c,
        (None, Some(e)) => e,
        (None, None) => now,
    };

    // The statuses it was in: from its creation, through the moves, to the
    // status it has now.
    let mut timeline: Vec<(i64, Id)> = Vec::new();
    if moves.is_empty() {
        let since = if current_closed {
            closed.or(entered)
        } else {
            entered
        };
        match since {
            Some(at) if at > created && first_open != current => {
                timeline.push((created, first_open));
                timeline.push((at, current));
            }
            _ => timeline.push((created, current)),
        }
    } else {
        if moves[0].0 > created {
            timeline.push((created, first_open));
        }
        for (at, s) in moves {
            if timeline.last().is_some_and(|(_, last)| *last == s) {
                continue;
            }
            timeline.push((at.max(created), s));
        }
        let last_at = timeline.last().map_or(created, |(at, _)| *at);
        if timeline.last().map(|(_, s)| *s) != Some(current) {
            let at = if current_closed { closed } else { entered }
                .unwrap_or(last_at)
                .max(last_at);
            timeline.push((at, current));
        }
    }

    // Each step as a history row, with the close it makes or takes back.
    let pid = Some(project.id);
    let mut before: Option<(Id, bool)> = None;
    let mut closed_at: Option<i64> = None;
    for (i, &(at, status)) in timeline.iter().enumerate() {
        let is_closed = category(w, status)?.is_closed();
        let mut fields = BTreeMap::new();
        if i == 0 {
            fields.insert("created".to_owned(), change(None, Some(Value::Bool(true))));
        }
        fields.insert(
            "status".to_owned(),
            change(before.and_then(|(s, _)| id_value(s)), id_value(status)),
        );
        let was_closed = before.is_some_and(|(_, c)| c);
        if is_closed && !was_closed {
            // The file's close time, when this is the last close.
            let when = if i + 1 == timeline.len() {
                closed.unwrap_or(at).max(at)
            } else {
                at
            };
            fields.insert(
                "closed_at".to_owned(),
                change(None, Some(Value::from(when))),
            );
            closed_at = Some(when);
        } else if !is_closed && was_closed {
            fields.insert(
                "closed_at".to_owned(),
                change(closed_at.map(Value::from), None),
            );
            closed_at = None;
        }
        w.record_imported(ImportedRow {
            entity: TASK,
            id,
            project: pid,
            at,
            source,
            fields,
        });
        before = Some((status, is_closed));
    }
    if let Some((sprint, since)) = dates.sprint {
        let at = since.clamp(created, now);
        let mut fields = BTreeMap::new();
        fields.insert(
            crate::ops::sprint::TASK_FIELD.to_owned(),
            change(None, id_value(sprint)),
        );
        w.record_imported(ImportedRow {
            entity: TASK,
            id,
            project: pid,
            at,
            source,
            fields,
        });
        w.tx()
            .prepare_cached("UPDATE tasks SET sprint_id = ?2 WHERE id = ?1")?
            .execute(params![b(id), b(sprint)])?;
    }

    let entered_at = timeline.last().map_or(created, |(at, _)| *at);
    let edited = updated.unwrap_or(entered_at).max(entered_at).min(now);
    let closed_at = if current_closed { closed_at } else { None };
    w.tx()
        .prepare_cached(
            "UPDATE tasks SET created_at = ?2, status_entered_at = ?3, edited_at = ?4,
                    closed_at = CASE WHEN closed_at IS NULL THEN NULL ELSE coalesce(?5, closed_at) END
              WHERE id = ?1",
        )?
        .execute(params![b(id), created, entered_at, edited, closed_at])?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::usable;

    #[test]
    fn times_out_of_range_are_left_out() {
        let now = 1_800_000_000_000;
        assert_eq!(usable(Some(0), now), None);
        assert_eq!(usable(Some(now + 1), now), None);
        assert_eq!(usable(Some(now), now), Some(now));
        assert_eq!(usable(Some(700_000_000_000), now), Some(700_000_000_000));
    }
}
