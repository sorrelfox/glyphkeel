// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Working-day calendars and automatic scheduling.
//!
//! The workspace's calendar is its working days of the week (a setting)
//! and its holidays. A project may have working days of its own, and
//! holidays of its own that add to the workspace's. The critical path and
//! automatic scheduling count working days on the calendar of each task's
//! project.
//!
//! A project that schedules automatically (`schedule_automatically` on the
//! project) moves the tasks that depend on a task later, as far as they
//! must, when that task's start, due date or estimate changes: in the same
//! change, so one Undo takes it all back. Tasks marked `pinned` (scheduled
//! by hand) don't move; a change that would move one is refused.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::catalog::{Exposure, Meta, OpDescriptor, OpKind, Safety};
use crate::ops::recurrence::Weekday;
use crate::ops::schedule::MovedTask;

/// A day off.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Holiday {
    /// The holiday's ID.
    pub id: String,
    /// The day (`YYYY-MM-DD`).
    pub day: String,
    /// Its name; may be empty.
    pub name: String,
    /// The project's key, for a project's own holiday; left out for the
    /// workspace's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
}

/// Whose calendar to read.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WorkCalendarInput {
    /// The project (key or ID); left out: the workspace's calendar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    /// Only holidays from this day on (`YYYY-MM-DD`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// Only holidays up to this day (`YYYY-MM-DD`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
}

/// A calendar of working days.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WorkCalendar {
    /// The project's key; left out for the workspace's calendar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    /// The working days of the week, from Monday.
    pub work_days: Vec<Weekday>,
    /// Whether the project has working days of its own, rather than the
    /// workspace's.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub own_work_days: bool,
    /// Whether the project schedules automatically.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub schedule_automatically: bool,
    /// The holidays, by day: the workspace's, and for a project its own
    /// too.
    pub holidays: Vec<Holiday>,
}

/// A day off to add.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HolidayAddInput {
    /// The project (key or ID) whose calendar gets it; left out: the
    /// workspace's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    /// The day: `YYYY-MM-DD` or a natural date.
    pub day: String,
    /// Its name, up to 200 characters.
    #[serde(default)]
    pub name: String,
}

/// A day off to remove.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HolidayDeleteInput {
    /// The project (key or ID) of a project's own holiday; left out: the
    /// workspace's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    /// The holiday: its day (`YYYY-MM-DD`) or its ID.
    pub holiday: String,
}

/// Holidays added or removed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HolidayChange {
    /// The holidays added or removed.
    pub holidays: Vec<Holiday>,
    /// Days the file had that are holidays already, and were left alone.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub skipped: u32,
    /// The history group; left out when nothing changed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
}

#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_zero(n: &u32) -> bool {
    *n == 0
}

/// A holiday list to import.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct HolidayImportInput {
    /// The project (key or ID) whose calendar gets them; left out: the
    /// workspace's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    /// The iCalendar (`.ics`) file on this computer: every event's days
    /// become holidays, named by its summary. Nothing is fetched from the
    /// network. For agents, a plain name is a file in the workspace's
    /// `exports` folder; other paths must be inside a folder agents may
    /// use.
    pub path: String,
    /// Only check the file: say what would be added.
    #[serde(default)]
    pub dry_run: bool,
}

/// Which project to reschedule.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RescheduleInput {
    /// The project (key or ID); its sub-projects' tasks are not included.
    pub project: String,
    /// Also move tasks earlier, to the first working day their blockers
    /// allow. Without it, tasks only move later.
    #[serde(default)]
    pub earlier: bool,
    /// Only say what would move.
    #[serde(default)]
    pub dry_run: bool,
}

/// What rescheduling moved, or would move.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RescheduleResult {
    /// The tasks that moved, blockers first, with their new dates; `days`
    /// is negative for a task moved earlier.
    pub moved: Vec<MovedTask>,
    /// Whether nothing was changed (`dry_run`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub dry_run: bool,
    /// The history group; left out when nothing changed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
}

op!(
    /// The working days and holidays of the workspace or of a project.
    WorkCalendarGet,
    "workdays.get",
    WorkCalendarInput,
    WorkCalendar
);
op!(
    /// Adds a holiday.
    HolidayAdd,
    "holiday.add",
    HolidayAddInput,
    HolidayChange
);
op!(
    /// Removes a holiday.
    HolidayDelete,
    "holiday.delete",
    HolidayDeleteInput,
    HolidayChange
);
op!(
    /// Adds the days of a local iCalendar file as holidays.
    HolidayImport,
    "holiday.import",
    HolidayImportInput,
    HolidayChange
);
op!(
    /// Moves a project's tasks to respect their dependencies, on working
    /// days.
    Reschedule,
    "schedule.reschedule",
    RescheduleInput,
    RescheduleResult
);

pub(crate) const WORKDAYS_GET: OpDescriptor = OpDescriptor::of::<WorkCalendarGet>(Meta {
    summary: "The working days of the week and the holidays of the workspace, or of a project (its own working days, or the workspace's, and its holidays with the workspace's), and whether the project schedules automatically.",
    kind: OpKind::Query,
    safety: Safety::Read,
    exposure: Exposure::Data,
    cli: Some("workdays"),
    input_name: "WorkCalendarInput",
    output_name: "WorkCalendar",
});

pub(crate) const HOLIDAY_ADD: OpDescriptor = OpDescriptor::of::<HolidayAdd>(Meta {
    summary: "Add a holiday, a day off, to the workspace's calendar or to a project's.",
    kind: OpKind::Command,
    safety: Safety::Write,
    exposure: Exposure::Data,
    cli: Some("holiday add"),
    input_name: "HolidayAddInput",
    output_name: "HolidayChange",
});

pub(crate) const HOLIDAY_DELETE: OpDescriptor = OpDescriptor::of::<HolidayDelete>(Meta {
    summary: "Remove a holiday from the workspace's calendar or from a project's. Revert brings it back.",
    kind: OpKind::Command,
    safety: Safety::Write,
    exposure: Exposure::Data,
    cli: Some("holiday delete"),
    input_name: "HolidayDeleteInput",
    output_name: "HolidayChange",
});

pub(crate) const HOLIDAY_IMPORT: OpDescriptor = OpDescriptor::of::<HolidayImport>(Meta {
    summary: "Add the days of the events in a local iCalendar (.ics) file as holidays of the workspace or of a project, without the network; days that are holidays already are left alone.",
    kind: OpKind::Command,
    safety: Safety::Write,
    exposure: Exposure::Data,
    cli: Some("holiday import"),
    input_name: "HolidayImportInput",
    output_name: "HolidayChange",
});

pub(crate) const SCHEDULE_RESCHEDULE: OpDescriptor = OpDescriptor::of::<Reschedule>(Meta {
    summary: "Move a project's tasks so that each begins after its blockers end, plus the link's lag, on working days, keeping their lengths in working days; a task scheduled by hand that would have to move refuses the whole change. With dry_run, only say what would move.",
    kind: OpKind::Command,
    safety: Safety::Write,
    exposure: Exposure::Data,
    cli: Some("reschedule <project>"),
    input_name: "RescheduleInput",
    output_name: "RescheduleResult",
});
