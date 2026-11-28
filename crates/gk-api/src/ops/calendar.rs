// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Calendar feeds: tasks' dates as an iCalendar (`.ics`) file that a
//! calendar program subscribes to, without a server.
//!
//! A feed is a query and its options. Each person keeps their own feeds;
//! the program that runs the background jobs writes each enabled feed's
//! file when its tasks change, and at least once a day. The file goes to a
//! folder the person chose, else the workspace's `exports` folder. Feeds
//! are set up in the app; `calendar.export` gives the same text once, for
//! scripts.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::catalog::{Exposure, Meta, OpDescriptor, OpKind, Safety};

/// What a feed holds besides the tasks its query finds, and how.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CalendarOptions {
    /// A task with a start and a due date becomes one event over the whole
    /// span; otherwise each task is an event on its due date.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub spans: bool,
    /// Add every open milestone with a date, whether the query finds it or
    /// not.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub milestones: bool,
    /// Add the versions' dates (release on the due date).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub versions: bool,
    /// Add the sprints, from their start to their end.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub sprints: bool,
    /// Keep closed tasks the query finds for this many days after they were
    /// closed, 0 to 365; 0: closed tasks are left out.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub closed_days: u32,
    /// Leave out titles, labels and links: each event only says that a task
    /// is due, by its key.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hide_titles: bool,
    /// Add an alarm at the time of each task's personal reminder.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub alarms: bool,
}

#[allow(clippy::trivially_copy_pass_by_ref)]
const fn is_zero(n: &u32) -> bool {
    *n == 0
}

/// One calendar feed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CalendarFeed {
    /// Its ID.
    pub id: String,
    /// Its name, which calendar programs show.
    pub name: String,
    /// The query that picks its tasks; only tasks with a date take part.
    pub query: String,
    /// What else it holds, and how.
    pub options: CalendarOptions,
    /// The folder the person chose; left out: the workspace's `exports`
    /// folder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder: Option<String>,
    /// The file's full path, to subscribe to.
    pub file: String,
    /// Whether the file is kept up to date.
    pub enabled: bool,
    /// Whether the person allowed titles in the feed of an encrypted
    /// workspace, whose feed file is not encrypted.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub plaintext_allowed: bool,
    /// When the file was last written (RFC 3339, UTC); left out while it
    /// doesn't exist.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub written_at: Option<String>,
    /// Why it was not written last time, if it wasn't.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// Why it is not written: the workspace is encrypted and titles were
    /// not allowed.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub held_back: bool,
}

/// No input.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CalendarFeedListInput {}

/// The caller's calendar feeds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CalendarFeedList {
    /// The feeds, by name.
    pub items: Vec<CalendarFeed>,
    /// The folder feeds go to unless another is chosen.
    pub default_folder: String,
    /// Whether the workspace is encrypted, so a feed with titles needs the
    /// person's consent.
    pub encrypted: bool,
}

/// A new feed, or changes to one.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CalendarFeedSaveInput {
    /// The feed to change; left out: a new one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Its name, 1 to 100 characters.
    pub name: String,
    /// The query that picks its tasks, as in the list's query field.
    pub query: String,
    /// What else it holds, and how.
    #[serde(default)]
    pub options: CalendarOptions,
    /// The folder for the file, an absolute path outside the workspace's
    /// own folder; left out: the workspace's `exports` folder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder: Option<String>,
    /// Whether the file is kept up to date (default true).
    #[serde(default = "yes")]
    pub enabled: bool,
    /// For an encrypted workspace: the person allows titles in the feed
    /// file, which is not encrypted. Without it, a feed with titles of an
    /// encrypted workspace is refused; one with `hide_titles` needs none.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub allow_plaintext: bool,
}

const fn yes() -> bool {
    true
}

/// One feed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CalendarFeedOutput {
    /// The feed.
    pub feed: CalendarFeed,
}

/// Names one feed.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CalendarFeedRef {
    /// The feed's ID.
    pub id: String,
}

/// A deleted feed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CalendarFeedDeleted {
    /// The feed's ID.
    pub id: String,
    /// Whether its file was removed. A file that Glyphkeel didn't write
    /// stays.
    pub file_removed: bool,
}

/// Tasks' dates as iCalendar text, once.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CalendarExportInput {
    /// The query that picks the tasks (default `is:open has:due`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    /// The calendar's name (default: the workspace's).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// A task with a start and a due date becomes one event over the span.
    #[serde(default)]
    pub spans: bool,
    /// Add every open milestone with a date.
    #[serde(default)]
    pub milestones: bool,
    /// Add the versions' dates.
    #[serde(default)]
    pub versions: bool,
    /// Add the sprints.
    #[serde(default)]
    pub sprints: bool,
    /// Keep closed tasks for this many days after they were closed, 0 to
    /// 365.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closed_days: Option<u32>,
    /// Leave out titles, labels and links.
    #[serde(default)]
    pub hide_titles: bool,
    /// Add an alarm at each task's personal reminder.
    #[serde(default)]
    pub alarms: bool,
}

/// iCalendar text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CalendarExport {
    /// The calendar (RFC 5545), lines ending in CRLF.
    pub ics: String,
    /// How many events it holds.
    pub events: u32,
}

op!(
    /// The caller's calendar feeds.
    CalendarFeedListOp,
    "calendar.feed.list",
    CalendarFeedListInput,
    CalendarFeedList
);
op!(
    /// Make or change a calendar feed.
    CalendarFeedSave,
    "calendar.feed.save",
    CalendarFeedSaveInput,
    CalendarFeedOutput
);
op!(
    /// Delete a calendar feed.
    CalendarFeedDelete,
    "calendar.feed.delete",
    CalendarFeedRef,
    CalendarFeedDeleted
);
op!(
    /// Tasks' dates as iCalendar text.
    CalendarExportOp,
    "calendar.export",
    CalendarExportInput,
    CalendarExport
);

const FEED_REASON: &str = "a feed writes the person's tasks to a file in a folder they chose, outside the workspace, so only the person sets one up, in the app";

pub(crate) const CALENDAR_FEED_LIST: OpDescriptor = OpDescriptor::of::<CalendarFeedListOp>(Meta {
    summary: "The caller's calendar feeds, with each one's file and when it was last written.",
    kind: OpKind::Query,
    safety: Safety::Read,
    exposure: Exposure::App {
        reason: FEED_REASON,
    },
    cli: None,
    input_name: "CalendarFeedListInput",
    output_name: "CalendarFeedList",
});

pub(crate) const CALENDAR_FEED_SAVE: OpDescriptor = OpDescriptor::of::<CalendarFeedSave>(Meta {
    summary: "Make a calendar feed, or change one: a query whose tasks' dates are written to an .ics file a calendar program subscribes to.",
    kind: OpKind::Command,
    safety: Safety::App,
    exposure: Exposure::App {
        reason: FEED_REASON,
    },
    cli: None,
    input_name: "CalendarFeedSaveInput",
    output_name: "CalendarFeedOutput",
});

pub(crate) const CALENDAR_FEED_DELETE: OpDescriptor =
    OpDescriptor::of::<CalendarFeedDelete>(Meta {
        summary: "Delete a calendar feed and the file it wrote.",
        kind: OpKind::Command,
        safety: Safety::App,
        exposure: Exposure::App {
            reason: FEED_REASON,
        },
        cli: None,
        input_name: "CalendarFeedRef",
        output_name: "CalendarFeedDeleted",
    });

pub(crate) const CALENDAR_EXPORT: OpDescriptor = OpDescriptor::of::<CalendarExportOp>(Meta {
    summary: "The dates of the tasks a query finds as iCalendar text, for a calendar program or a script.",
    kind: OpKind::Query,
    safety: Safety::Read,
    exposure: Exposure::App {
        reason: "the text is meant for calendar programs and the person's own scripts; agents read the same dates with search_tasks",
    },
    cli: Some("calendar export"),
    input_name: "CalendarExportInput",
    output_name: "CalendarExport",
});
