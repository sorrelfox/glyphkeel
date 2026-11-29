// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Workload: week by week, the estimated work still to do on open tasks
//! against the working time there is to do it in.
//!
//! A task's remaining work is its estimate less the time logged on it,
//! never below 0. It is planned on working days from today on:
//!
//! - with a start and a due date, spread over the working days from the
//!   later of its start and today to its due date, in proportion to each
//!   day's working hours;
//! - with only a due date, on the working days before it: the due day
//!   first, then backwards, each day up to its working hours, as late as
//!   the work allows; what doesn't fit between today and the due day goes
//!   on the first working day from today;
//! - a task with subtasks that have estimates of their own counts only
//!   through them: its own estimate and logged time are left out, so the
//!   work isn't counted twice; a parent whose subtasks have no estimates
//!   counts as any task;
//! - with only a start date, the same forwards from the later of its start
//!   and today;
//! - without dates, it is listed as unscheduled; with a due date before
//!   today, as overdue.
//!
//! When the days a task is planned for hold no working day, its work goes
//! on its last day. Capacity is the working hours of the week's days from
//! today on: the workspace's hours per day on each of its working days.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::catalog::{Exposure, Meta, OpDescriptor, OpKind, Safety};
use crate::ops::common::Hue;
use crate::ops::settings::WeekStart;

/// How a week's planned work is split.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum WorkloadGroupBy {
    /// Not split.
    #[default]
    None,
    /// By project.
    Project,
    /// By label; a task with several labels splits its work evenly
    /// between them.
    Label,
}

/// Which weeks and which tasks the workload covers.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WorkloadInput {
    /// A day in the first week: `YYYY-MM-DD`, `today` or `yesterday`;
    /// default today.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// The first day of each week; default the workspace's (a chart drawn
    /// with the reader's own weeks passes theirs).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub week_start: Option<WeekStart>,
    /// How many weeks, 1 to 26; default 6.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weeks: Option<u32>,
    /// Only this project (key or ID) and its sub-projects.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    /// Only open tasks that match this query.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    /// `none` (default), `project` or `label`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_by: Option<WorkloadGroupBy>,
    /// Also return the weeks as CSV text.
    #[serde(default)]
    pub csv: bool,
}

/// One open task's part in a week, or outside the weeks.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WorkloadTask {
    /// The task's key.
    pub key: String,
    /// Its title.
    pub title: String,
    /// Its project's key.
    pub project: String,
    /// Its start date.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    /// Its due date.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due_date: Option<String>,
    /// Its remaining work, in hours (two decimals).
    pub remaining_hours: f64,
    /// The part of it planned in this week, in hours (two decimals); the
    /// same as `remaining_hours` outside the weeks.
    pub hours: f64,
    /// The task's version, for `expected_version` when moving its dates.
    pub version: i64,
}

/// One group's part of a week's work.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WorkloadSegment {
    /// The group's key, as in the report's `groups`.
    pub key: String,
    /// Its hours in the week (two decimals).
    pub hours: f64,
}

/// A group of the report: a project or a label.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WorkloadGroup {
    /// A project's key or a label's folded name; empty for tasks without a
    /// label.
    pub key: String,
    /// The name to show; empty like `key`.
    pub name: String,
    /// Its colour.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hue: Option<Hue>,
    /// Its hours over all the weeks (two decimals).
    pub hours: f64,
}

/// One week.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WorkloadWeek {
    /// Its first day.
    pub start: String,
    /// Its last day.
    pub end: String,
    /// Its working days from today on.
    pub working_days: u32,
    /// Their working hours.
    pub capacity_hours: f64,
    /// The work planned in it, in hours (two decimals).
    pub planned_hours: f64,
    /// Whether the planned work is more than the capacity.
    pub over: bool,
    /// The planned work beyond the capacity, in hours; 0 when it fits.
    pub over_hours: f64,
    /// The planned work by group, in the order of the report's `groups`;
    /// only groups with work in the week; empty without `group_by`.
    pub segments: Vec<WorkloadSegment>,
    /// How many tasks have work in it.
    pub task_count: u32,
    /// Those tasks, the most hours first; the first 200.
    pub tasks: Vec<WorkloadTask>,
}

/// Open tasks with remaining work that the weeks don't hold.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WorkloadOutside {
    /// How many.
    pub count: u32,
    /// Their remaining work, in hours (two decimals).
    pub hours: f64,
    /// The first 200, the most work first.
    pub tasks: Vec<WorkloadTask>,
}

/// The workload, week by week.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WorkloadReport {
    /// The first day of the first week.
    pub from: String,
    /// The last day of the last week.
    pub to: String,
    /// Today, in the personal time zone: no work is planned before it.
    pub today: String,
    /// Working hours in a day, from the workspace settings.
    pub hours_per_day: u32,
    /// Working days in a week, from the workspace settings.
    pub days_per_week: u32,
    /// The first day of the weeks: as asked, else from the workspace
    /// settings.
    pub week_start: WeekStart,
    /// How the weeks' work is split.
    pub group_by: WorkloadGroupBy,
    /// The groups with work in the weeks, the most hours first; tasks
    /// without a label last.
    pub groups: Vec<WorkloadGroup>,
    /// The weeks, in order.
    pub weeks: Vec<WorkloadWeek>,
    /// The work planned over all the weeks, in hours.
    pub planned_hours: f64,
    /// The capacity over all the weeks, in hours.
    pub capacity_hours: f64,
    /// How many weeks are over capacity.
    pub over_weeks: u32,
    /// Open tasks with remaining work and no dates.
    pub unscheduled: WorkloadOutside,
    /// Open tasks with remaining work due before today.
    pub overdue: WorkloadOutside,
    /// Open tasks with dates in the weeks but no estimate, left out.
    pub without_estimate: u32,
    /// One line per week as CSV text, when asked for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub csv: Option<String>,
}

op!(
    /// The workload per week against capacity.
    ReportWorkload,
    "report.workload",
    WorkloadInput,
    WorkloadReport
);

pub(crate) const REPORT_WORKLOAD: OpDescriptor = OpDescriptor::of::<ReportWorkload>(Meta {
    summary: "The workload per week: the remaining estimated work of open tasks, spread over the working days from their start to their due date, against the capacity of each week (hours per day on its working days), with the weeks over capacity, the tasks in each week, and the unscheduled and overdue work apart.",
    kind: OpKind::Query,
    safety: Safety::Read,
    exposure: Exposure::Data,
    cli: Some("report workload"),
    input_name: "WorkloadInput",
    output_name: "WorkloadReport",
});
