// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Starting and finishing work on a task in one step.
//!
//! Starting moves the task to its project's first in-progress status and
//! starts the timer on it (a timer running on another task is stopped and
//! logged first, as the app does). An agent claims it instead and never
//! touches the timer, which is the person's: its start and finish leave a
//! running timer as it is. Finishing
//! stops the timer and moves the task to a done status, or another status
//! given. Each is one change, so one Undo takes it back. Status rules
//! apply as for any move.
//!
//! `glyphkeel start` adds the git part, creating or switching to the
//! task's branch in the repository it runs in; agents work in checkouts of
//! their own and use these operations without it.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::catalog::{Exposure, Meta, OpDescriptor, OpKind, Safety};
use crate::ops::task::Task;
use crate::ops::time::{TimeEntry, Timer};

/// Starting work on a task.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TaskStartInput {
    /// The task: its key or ID.
    pub key: String,
    /// The status to move it to; default: the first in-progress status,
    /// unless it is in progress already.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Leave the status as it is.
    #[serde(default)]
    pub no_status: bool,
    /// Don't start the timer. An agent never starts it.
    #[serde(default)]
    pub no_timer: bool,
    /// For an agent: how long the claim lasts, 1 to 480 minutes; default
    /// 60.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lease_minutes: Option<u32>,
    /// The template for the branch name in the output, used before the
    /// project's (as `glyphkeel start` passes the repository's
    /// `glyphkeel.branchTemplate`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branch_template: Option<String>,
}

/// A task work started on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TaskStarted {
    /// The task after the change.
    pub task: Task,
    /// The timer, when it runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timer: Option<Timer>,
    /// The entry logged for a timer that was running on another task.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logged: Option<TimeEntry>,
    /// Whether the task is claimed by the calling agent.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub claimed: bool,
    /// The task's branch name, from the template.
    pub branch: String,
    /// The history group, for revert and Undo; left out when nothing
    /// changed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    /// Problems that did not stop the change.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
}

/// Finishing work on a task.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TaskFinishInput {
    /// The task: its key or ID.
    pub key: String,
    /// The status to move it to (Review, for example); default: the first
    /// done status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Leave the status as it is.
    #[serde(default)]
    pub no_status: bool,
    /// Leave the timer running. An agent never stops it.
    #[serde(default)]
    pub no_timer: bool,
}

/// A task work finished on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TaskFinished {
    /// The task after the change.
    pub task: Task,
    /// The entry the stopped timer logged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logged: Option<TimeEntry>,
    /// Whether the timer was on this task and was stopped.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub timer_stopped: bool,
    /// The history group, for revert and Undo; left out when nothing
    /// changed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    /// Problems that did not stop the change.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
}

op!(
    /// Starts work on a task: status, claim and timer.
    TaskStart,
    "task.start",
    TaskStartInput,
    TaskStarted
);
op!(
    /// Finishes work on a task: timer and status.
    TaskFinish,
    "task.finish",
    TaskFinishInput,
    TaskFinished
);

pub(crate) const TASK_START: OpDescriptor = OpDescriptor::of::<TaskStart>(Meta {
    summary: "Start work on a task in one step: move it to the first in-progress status and start the timer on it; an agent claims it instead of starting the timer.",
    kind: OpKind::Command,
    safety: Safety::Write,
    exposure: Exposure::Data,
    cli: None,
    input_name: "TaskStartInput",
    output_name: "TaskStarted",
});

pub(crate) const TASK_FINISH: OpDescriptor = OpDescriptor::of::<TaskFinish>(Meta {
    summary: "Finish work on a task in one step: stop its timer (not for an agent) and move it to a done status, or the status given.",
    kind: OpKind::Command,
    safety: Safety::Write,
    exposure: Exposure::Data,
    cli: None,
    input_name: "TaskFinishInput",
    output_name: "TaskFinished",
});
