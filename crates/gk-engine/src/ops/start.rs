// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Starting and finishing work on a task in one change: the status, an
//! agent's claim and the timer, through the same handlers as each on its
//! own, so status rules, claims and the timer behave as they always do.

use gk_api::ops::common::Category;
use gk_api::ops::start::{
    TaskFinish, TaskFinishInput, TaskFinished, TaskStart, TaskStartInput, TaskStarted,
};
use gk_api::ops::task::{TaskClaimInput, TaskMoveInput};
use gk_api::ops::time::{TimerStartInput, TimerStopInput};
use gk_store::rusqlite::Transaction;

use super::desc;
use super::lookup::{self, List, b};
use crate::failure::Failure;
use crate::messages;
use crate::registry::Registry;
use crate::write::WriteCtx;

pub(super) fn register(r: &mut Registry) {
    r.command::<TaskStart, _>(desc::<TaskStart>(), start);
    r.command::<TaskFinish, _>(desc::<TaskFinish>(), finish);
}

fn category_of(tx: &Transaction<'_>, status: gk_core::Id) -> Result<String, Failure> {
    Ok(tx.query_row(
        "SELECT category FROM statuses WHERE id = ?1",
        [b(status)],
        |r| r.get(0),
    )?)
}

fn start(w: &mut WriteCtx<'_>, input: TaskStartInput) -> Result<TaskStarted, Failure> {
    if input.no_status && input.status.is_some() {
        return Err(messages::invalid("status", "start-status-or-keep", &[]));
    }
    let task = lookup::task(w.tx(), "key", &input.key)?;
    let project = lookup::project_by_id(w.tx(), task.project)?.ok_or_else(|| {
        Failure::Op(messages::not_found(
            "task-not-found",
            &[("task", input.key.clone())],
        ))
    })?;
    lookup::ensure_active(&project)?;
    let mut warnings = Vec::new();
    let claimed = w.caller().is_agent() && w.caller().session.is_some();
    if claimed {
        let change = super::claim::claim(
            w,
            TaskClaimInput {
                key: task.id.to_string(),
                lease_minutes: input.lease_minutes,
                status: input.status.clone(),
                keep_status: input.no_status,
                override_claim: false,
            },
        )?;
        warnings.extend(change.warnings);
    } else if !input.no_status {
        let target = match &input.status {
            Some(s) => Some(lookup::named(w.tx(), List::Statuses, &project, "status", s)?.id),
            None if category_of(w.tx(), task.status)?
                == super::project::enum_text(Category::InProgress) =>
            {
                None
            }
            None => lookup::all(w.tx(), List::Statuses, project.id)?
                .into_iter()
                .find(|s| s.kind == "in_progress")
                .map(|s| s.id),
        };
        if let Some(status) = target.filter(|s| *s != task.status) {
            let moved = super::task::move_task(
                w,
                TaskMoveInput {
                    key: task.id.to_string(),
                    status: Some(status.to_string()),
                    ..TaskMoveInput::default()
                },
            )?;
            warnings.extend(moved.warnings);
        }
    }
    // The one timer is the person's: an agent never starts it, so it
    // never stops or takes over a timer the person has running.
    let (timer, logged) = if input.no_timer || w.caller().is_agent() {
        (None, None)
    } else {
        let change = super::time::start(
            w,
            TimerStartInput {
                key: Some(task.id.to_string()),
                ..TimerStartInput::default()
            },
        )?;
        warnings.extend(change.warnings);
        (change.timer, change.entry)
    };
    let branch = super::git::branch_of(w.tx(), task.id, input.branch_template.as_deref())?;
    let task_now = super::task::changed(w, task.id, Vec::new())?.task;
    Ok(TaskStarted {
        task: task_now,
        timer,
        logged,
        claimed,
        branch,
        group: w.group_if_changed(),
        warnings,
    })
}

fn finish(w: &mut WriteCtx<'_>, input: TaskFinishInput) -> Result<TaskFinished, Failure> {
    if input.no_status && input.status.is_some() {
        return Err(messages::invalid("status", "start-status-or-keep", &[]));
    }
    let task = lookup::task(w.tx(), "key", &input.key)?;
    let project = lookup::project_by_id(w.tx(), task.project)?.ok_or_else(|| {
        Failure::Op(messages::not_found(
            "task-not-found",
            &[("task", input.key.clone())],
        ))
    })?;
    lookup::ensure_active(&project)?;
    let mut warnings = Vec::new();
    let mut logged = None;
    let mut timer_stopped = false;
    if !input.no_timer
        && !w.caller().is_agent()
        && super::time::timer_row(w.tx())?.is_some_and(|row| row.task == task.id)
    {
        let change = super::time::stop(w, TimerStopInput::default())?;
        warnings.extend(change.warnings);
        logged = change.entry;
        timer_stopped = true;
    }
    if !input.no_status {
        let target = match &input.status {
            Some(s) => Some(lookup::named(w.tx(), List::Statuses, &project, "status", s)?.id),
            None => lookup::all(w.tx(), List::Statuses, project.id)?
                .into_iter()
                .find(|s| s.kind == "done")
                .map(|s| s.id),
        };
        if let Some(status) = target.filter(|s| *s != task.status) {
            let moved = super::task::move_task(
                w,
                TaskMoveInput {
                    key: task.id.to_string(),
                    status: Some(status.to_string()),
                    ..TaskMoveInput::default()
                },
            )?;
            warnings.extend(moved.warnings);
        }
    }
    let task_now = super::task::changed(w, task.id, Vec::new())?.task;
    Ok(TaskFinished {
        task: task_now,
        logged,
        timer_stopped,
        group: w.group_if_changed(),
        warnings,
    })
}
