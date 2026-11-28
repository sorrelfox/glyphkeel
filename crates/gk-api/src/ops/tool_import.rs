// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Importing from the files other tools export: a Trello board's JSON, a
//! Todoist backup, a repository's issues as the GitHub command line lists
//! them, and Markdown notes with checklists and outlines.
//!
//! Every importer reads a file the person exported, and never calls the
//! other tool: there is no network access. A dry run reports what would
//! be made, item by item, with the statuses the file's lists, sections or
//! states become and each item's problems. The import is one change by
//! the person, so one Undo moves everything it made to the trash. With
//! `keep_dates` (on by default) the tasks keep the other tool's dates, and
//! their past is history marked as imported from it, so reports cover the
//! time before the move.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::catalog::{Exposure, Meta, OpDescriptor, OpKind, Safety};
use crate::ops::common::Category;
use crate::ops::csv_import::CsvProblem;

/// What the headings of a Markdown note become.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum HeadingsAs {
    /// A label per heading, on the items under it.
    #[default]
    Labels,
    /// A status per heading.
    Statuses,
    /// Nothing.
    Nothing,
}

/// What the sections of a Todoist project become.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SectionsAs {
    /// A status per section, in order, and a Done status.
    #[default]
    Statuses,
    /// A label per section.
    Labels,
}

/// How priorities are written in a Markdown note, besides the emoji of
/// Obsidian's Tasks plugin, which are always read.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PriorityMarks {
    /// No other marks.
    #[default]
    None,
    /// `!!!` urgent, `!!` high, `!` normal.
    Bangs,
    /// `(A)` urgent, `(B)` high, `(C)` normal, `(D)` low, as todo.txt writes them.
    Letters,
}

/// An import from another tool's file.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ToolImportInput {
    /// The project the tasks go to (key or ID). For a Todoist backup with
    /// several projects, each becomes a sub-project of this one. Left out:
    /// a new project, named after the board, repository or file, with
    /// `new_key` or a key made from its name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    /// The key of the new project when `project` is left out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_key: Option<String>,
    /// The exported file: a Trello board's `.json`, a Todoist backup `.zip`
    /// or one project's `.csv`, the `.json` of `gh issue list`, or a `.md`
    /// file or folder of them. For agents, a plain name is a file in the
    /// workspace's `exports` folder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Markdown only: the note itself, pasted, instead of `path`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Which status each of the file's lists, sections, states or headings
    /// becomes, by name, over the matching by name: the file's name to a
    /// status here. A status that doesn't exist is made.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub statuses: BTreeMap<String, String>,
    /// The category of each status the import makes, by the file's name,
    /// over the guess (a Trello list named Done, or the board's last list,
    /// is done).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub categories: BTreeMap<String, Category>,
    /// Trello: also import archived cards and the cards of archived lists,
    /// as closed tasks. Left out: they are skipped.
    #[serde(default)]
    pub archived: bool,
    /// Trello: record the people on each card (Trello's members) in a
    /// multi-select field "Trello people" of the project. Left out: they
    /// are skipped.
    #[serde(default)]
    pub members: bool,
    /// Todoist: what sections become.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sections_as: Option<SectionsAs>,
    /// GitHub: also import pull requests, when the file has them.
    #[serde(default)]
    pub pull_requests: bool,
    /// Markdown: what headings become.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub headings_as: Option<HeadingsAs>,
    /// Markdown: how priorities are written.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub priorities: Option<PriorityMarks>,
    /// Markdown files only: after the import, put each new task's key at
    /// the start of its item in the file, keeping a copy of the file as it
    /// was next to it (`.bak`). Off by default.
    #[serde(default)]
    pub write_back: bool,
    /// Keep the other tool's dates (made, moved, closed), with the past as
    /// history marked as imported. Default true.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keep_dates: Option<bool>,
    /// Only check the file and report what would be made.
    #[serde(default)]
    pub dry_run: bool,
}

/// What became of one of the file's statuses (a list, section, state or
/// heading).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ToolStatus {
    /// The file's name.
    pub source: String,
    /// The status here.
    pub to: String,
    /// Its category.
    pub category: Category,
    /// Whether the import makes it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub new: bool,
    /// How many items go to it.
    pub items: u64,
}

/// What became of one item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ToolOutcome {
    /// A task was made.
    Created,
    /// A task of an earlier import was changed to match the file.
    Updated,
    /// A task of an earlier import matches the file already.
    Unchanged,
    /// Left out: archived, a pull request, an error, or already imported.
    Skipped,
}

/// One item of the file and what it becomes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ToolItem {
    /// Where it is in the file: a card's or issue's number or ID, a line.
    pub source: String,
    /// Its title.
    pub title: String,
    /// How deep it is: 0 for a task, 1 for its subtask.
    pub depth: u32,
    /// What became of it.
    pub outcome: ToolOutcome,
    /// The task's key (on a dry run, the key it would get).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// The project it goes to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    /// Its status here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Whether it is closed.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub closed: bool,
    /// Its labels.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub labels: Vec<String>,
    /// Its due date.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub due_date: Option<String>,
    /// Its checklist: items done and in all.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checklist: Option<[u32; 2]>,
    /// What wasn't taken as it is, and why.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub problems: Vec<CsvProblem>,
}

/// The counts of an import.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ToolCounts {
    /// Items in the file.
    pub items: u64,
    /// Tasks made.
    pub created: u64,
    /// Tasks of an earlier import changed.
    pub updated: u64,
    /// Tasks of an earlier import already as the file has them.
    pub unchanged: u64,
    /// Items left out.
    pub skipped: u64,
    /// Of the tasks made, those made as subtasks.
    pub subtasks: u64,
    /// Of the tasks made, those closed.
    pub closed: u64,
    /// Comments added.
    pub comments: u64,
    /// Labels made.
    pub labels: u64,
    /// Statuses made.
    pub statuses: u64,
    /// Versions made.
    pub versions: u64,
    /// Repeating tasks set up.
    pub recurring: u64,
    /// Tasks that kept the other tool's dates.
    pub dated: u64,
    /// Items with problems.
    pub problems: u64,
}

/// The result of an import from another tool's file, or of checking one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ToolImportResult {
    /// Whether this only checked the file.
    pub dry_run: bool,
    /// The tool: `trello`, `todoist`, `github` or `markdown`.
    pub source: String,
    /// The projects the tasks go to, by key; new ones too.
    pub projects: Vec<String>,
    /// The projects the import makes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub new_projects: Vec<String>,
    /// The counts.
    pub counts: ToolCounts,
    /// What the file's lists, sections, states or headings become.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub statuses: Vec<ToolStatus>,
    /// Every item, in the file's order, parents before their subtasks.
    pub items: Vec<ToolItem>,
    /// Problems of the file as a whole.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub problems: Vec<CsvProblem>,
    /// The history group, for revert and Undo; left out on a dry run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    /// Markdown with `write_back`: the copy of the file as it was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub backup: Option<String>,
}

op!(
    /// Import a Trello board's JSON export.
    TransferImportTrello,
    "transfer.import_trello",
    ToolImportInput,
    ToolImportResult
);
op!(
    /// Import a Todoist backup.
    TransferImportTodoist,
    "transfer.import_todoist",
    ToolImportInput,
    ToolImportResult
);
op!(
    /// Import GitHub issues from a file.
    TransferImportGithub,
    "transfer.import_github",
    ToolImportInput,
    ToolImportResult
);
op!(
    /// Import tasks from Markdown checklists and outlines.
    TransferImportMarkdown,
    "transfer.import_markdown",
    ToolImportInput,
    ToolImportResult
);

pub(crate) const TRANSFER_IMPORT_TRELLO: OpDescriptor = OpDescriptor::of::<TransferImportTrello>(
    Meta {
        summary: "Import a Trello board from its JSON export (Menu, Print and export, Export as JSON): lists become statuses, cards tasks with their labels, checklists, comments and dates; attachments become links. A dry run reports every card's outcome; the import is one change that Undo takes back. The file is read offline.",
        kind: OpKind::Command,
        safety: Safety::Write,
        exposure: Exposure::Data,
        cli: Some("import trello <path>"),
        input_name: "ToolImportInput",
        output_name: "ToolImportResult",
    },
);

pub(crate) const TRANSFER_IMPORT_TODOIST: OpDescriptor = OpDescriptor::of::<TransferImportTodoist>(
    Meta {
        summary: "Import Todoist projects from a backup (the .zip of Settings, Backups) or one project's .csv export: sections become statuses or labels, tasks keep their nesting, priorities, labels, dates, repeats and notes. A dry run lists dates and repeats it couldn't read; the import is one change that Undo takes back.",
        kind: OpKind::Command,
        safety: Safety::Write,
        exposure: Exposure::Data,
        cli: Some("import todoist <path>"),
        input_name: "ToolImportInput",
        output_name: "ToolImportResult",
    },
);

pub(crate) const TRANSFER_IMPORT_GITHUB: OpDescriptor = OpDescriptor::of::<TransferImportGithub>(
    Meta {
        summary: "Import a repository's issues from the JSON file `gh issue list --json` writes: labels, milestones as versions, comments, dates and a \"GitHub #\" field. Importing the file again updates the tasks it made instead of making new ones. The file is read offline; the import is one change that Undo takes back.",
        kind: OpKind::Command,
        safety: Safety::Write,
        exposure: Exposure::Data,
        cli: Some("import github <path>"),
        input_name: "ToolImportInput",
        output_name: "ToolImportResult",
    },
);

pub(crate) const TRANSFER_IMPORT_MARKDOWN: OpDescriptor = OpDescriptor::of::<TransferImportMarkdown>(
    Meta {
        summary: "Import tasks from Markdown notes (a file, a folder of them, or pasted text): checklist items and outline items become tasks, nesting subtasks, #tags labels, headings labels or statuses, and due dates, priorities and repeats as Obsidian's Tasks plugin writes them are read. A dry run shows the tree; the import is one change that Undo takes back.",
        kind: OpKind::Command,
        safety: Safety::Write,
        exposure: Exposure::Data,
        cli: Some("import markdown <path>"),
        input_name: "ToolImportInput",
        output_name: "ToolImportResult",
    },
);
