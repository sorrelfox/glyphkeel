// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! The list of operations and what is known about each one.

use schemars::{JsonSchema, Schema};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::ops::{
    agent, backup, board, bulk, comment, csv_import, dashboard, date, description, draft, field,
    file, history, link, planning, project, query, report, rules, schedule, search, settings,
    sprint, task, time, today, tool_import, transfer, trash, version, view, wiki, wiki_mirror,
    workdays, workspace,
};
use crate::ops::{
    automation, baseline, calendar, digest, folder, git, proposal, recurrence, start, task_context,
    template, workload,
};
use crate::schema;

/// One operation of the catalog, as a type: its name and its input and
/// output types.
pub trait Operation {
    /// The operation's name, `area.verb`.
    const ID: &'static str;
    /// What the caller sends. Unknown fields are refused.
    type Input: DeserializeOwned + Serialize + JsonSchema;
    /// What the operation returns.
    type Output: DeserializeOwned + Serialize + JsonSchema;
}

/// How much an operation can change, which decides who may call it and
/// whether it is confirmed first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Safety {
    /// Changes nothing.
    Read,
    /// Creates or changes data; can be undone.
    Write,
    /// Moves data into the trash; can be restored.
    Trash,
    /// Can't be undone inside the app (a backup still has the data). The
    /// person confirms it first.
    Permanent,
    /// Changes the application rather than the data. Never offered to
    /// agents.
    App,
}

impl Safety {
    /// The name used in schemas, logs and the generated client.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Write => "write",
            Self::Trash => "trash",
            Self::Permanent => "permanent",
            Self::App => "app",
        }
    }
}

/// Whether an operation reads or changes the workspace.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpKind {
    /// Runs on a read connection, in one snapshot.
    Query,
    /// Runs in one write transaction, with history and a change event.
    Command,
}

/// Where an operation can be reached from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exposure {
    /// The app, the command line and MCP. The default.
    Data,
    /// The app only (some also from the command line), never agents. The
    /// reason says why the operation is not about the workspace's data; code
    /// review checks that it holds.
    App {
        /// Why agents can't reach this operation.
        reason: &'static str,
    },
}

/// What every adapter needs to know about one operation.
#[derive(Debug, Clone, Copy)]
pub struct OpDescriptor {
    /// `area.verb`.
    pub id: &'static str,
    /// One sentence: what the operation does.
    pub summary: &'static str,
    /// Query or command.
    pub kind: OpKind,
    /// The safety class.
    pub safety: Safety,
    /// Who can reach it.
    pub exposure: Exposure,
    /// The `glyphkeel` command, without the program name; `None` while it has
    /// none yet.
    pub cli: Option<&'static str>,
    /// Name of the input type in schemas and the generated client.
    pub input_name: &'static str,
    /// Name of the output type in schemas and the generated client.
    pub output_name: &'static str,
    /// The input's JSON Schema, as deserialization reads it.
    pub input_schema: fn() -> Schema,
    /// The output's JSON Schema, as serialization writes it.
    pub output_schema: fn() -> Schema,
}

impl OpDescriptor {
    /// The descriptor of `O` with the given metadata.
    #[must_use]
    pub const fn of<O: Operation>(meta: Meta) -> Self {
        Self {
            id: O::ID,
            summary: meta.summary,
            kind: meta.kind,
            safety: meta.safety,
            exposure: meta.exposure,
            cli: meta.cli,
            input_name: meta.input_name,
            output_name: meta.output_name,
            input_schema: schema::input::<O::Input>,
            output_schema: schema::output::<O::Output>,
        }
    }

    /// Whether agents can never reach this operation.
    #[must_use]
    pub const fn is_app_only(&self) -> bool {
        matches!(self.exposure, Exposure::App { .. }) || matches!(self.safety, Safety::App)
    }
}

/// The metadata of an operation, given to [`OpDescriptor::of`].
#[derive(Debug, Clone, Copy)]
pub struct Meta {
    /// See [`OpDescriptor::summary`].
    pub summary: &'static str,
    /// See [`OpDescriptor::kind`].
    pub kind: OpKind,
    /// See [`OpDescriptor::safety`].
    pub safety: Safety,
    /// See [`OpDescriptor::exposure`].
    pub exposure: Exposure,
    /// See [`OpDescriptor::cli`].
    pub cli: Option<&'static str>,
    /// See [`OpDescriptor::input_name`].
    pub input_name: &'static str,
    /// See [`OpDescriptor::output_name`].
    pub output_name: &'static str,
}

/// Every operation, in catalog order: by area, then by how often it is
/// needed. Adapters and generated files keep this order.
pub static CATALOG: &[OpDescriptor] = &[
    workspace::WORKSPACE_GET,
    settings::SETTINGS_GET,
    settings::SETTINGS_UPDATE,
    search::SEARCH_QUERY,
    project::PROJECT_LIST,
    project::PROJECT_GET,
    project::PROJECT_CREATE,
    project::PROJECT_UPDATE,
    project::PROJECT_MOVE,
    project::PROJECT_CHANGE_KEY,
    project::PROJECT_ARCHIVE,
    project::PROJECT_UNARCHIVE,
    project::PROJECT_DELETE,
    project::PROJECT_BRIEF,
    folder::FOLDER_LIST,
    folder::FOLDER_CREATE,
    folder::FOLDER_UPDATE,
    folder::FOLDER_RENAME,
    folder::FOLDER_DELETE,
    folder::FOLDER_MOVE,
    project::STATUS_CREATE,
    project::STATUS_UPDATE,
    project::STATUS_REORDER,
    project::STATUS_DELETE,
    project::TYPE_CREATE,
    project::TYPE_UPDATE,
    project::TYPE_DELETE,
    project::LABEL_CREATE,
    project::LABEL_UPDATE,
    project::LABEL_DELETE,
    version::VERSION_LIST,
    version::VERSION_GET,
    version::VERSION_CREATE,
    version::VERSION_UPDATE,
    version::VERSION_DELETE,
    sprint::SPRINT_LIST,
    sprint::SPRINT_GET,
    sprint::SPRINT_CREATE,
    sprint::SPRINT_UPDATE,
    sprint::SPRINT_DELETE,
    sprint::SPRINT_START,
    sprint::SPRINT_COMPLETE,
    sprint::SPRINT_ADD_TASKS,
    sprint::SPRINT_REMOVE_TASKS,
    sprint::SPRINT_BURNDOWN,
    field::FIELD_LIST,
    field::FIELD_CREATE,
    field::FIELD_UPDATE,
    field::FIELD_DELETE,
    query::TASK_SEARCH,
    task::TASK_GET,
    task_context::TASK_CONTEXT,
    task::TASK_CREATE,
    task::TASK_UPDATE,
    task::TASK_MOVE,
    task::TASK_MOVE_CHECK,
    task::TASK_DELETE,
    bulk::TASK_BULK_UPDATE,
    task::TASK_REORDER_SUBTASK,
    description::TASK_RESOLVE_CONFLICT,
    description::CHECKLIST_UPDATE,
    task::TASK_DUPLICATE,
    task::TASK_CLAIM,
    task::TASK_RELEASE,
    start::TASK_START,
    start::TASK_FINISH,
    task::RELATION_ADD,
    task::RELATION_REMOVE,
    recurrence::RECURRENCE_SET,
    recurrence::RECURRENCE_CLEAR,
    recurrence::RECURRENCE_SKIP,
    recurrence::RECURRENCE_PREVIEW,
    recurrence::RECURRENCE_RUN,
    template::TEMPLATE_LIST,
    template::TEMPLATE_GET,
    template::TEMPLATE_CREATE,
    template::TEMPLATE_UPDATE,
    template::TEMPLATE_DELETE,
    template::TEMPLATE_APPLY,
    description::DESCRIPTION_HISTORY,
    description::DESCRIPTION_REVISION,
    description::MARKDOWN_RENDER,
    comment::COMMENT_LIST,
    comment::COMMENT_ADD,
    comment::COMMENT_UPDATE,
    comment::COMMENT_DELETE,
    draft::DRAFT_GET,
    draft::DRAFT_LIST,
    draft::DRAFT_SAVE,
    draft::DRAFT_DISCARD,
    time::TIME_LOG,
    time::TIME_UPDATE,
    time::TIME_DELETE,
    time::TIME_REPORT,
    time::WORK_KIND_LIST,
    time::WORK_KIND_CREATE,
    time::WORK_KIND_UPDATE,
    time::WORK_KIND_DELETE,
    report::REPORT_CREATED_CLOSED,
    report::REPORT_CUMULATIVE_FLOW,
    report::REPORT_CYCLE_TIME,
    planning::REPORT_VELOCITY,
    planning::REPORT_BURNUP,
    planning::REPORT_ESTIMATES,
    workload::REPORT_WORKLOAD,
    time::TIMER_GET,
    time::TIMER_START,
    time::TIMER_PAUSE,
    time::TIMER_STOP,
    time::REMINDER_SET,
    time::REMINDER_CLEAR,
    time::REMINDER_DUE,
    time::REMINDER_ACKNOWLEDGE,
    today::TODAY_GET,
    digest::DIGEST_GET,
    digest::DIGEST_DISMISS,
    board::BOARD_GET,
    board::BOARD_GET_ACROSS,
    board::LAYOUT_GET,
    board::LAYOUT_UPDATE,
    view::VIEW_LIST,
    view::VIEW_CREATE,
    view::VIEW_UPDATE,
    view::VIEW_DELETE,
    dashboard::DASHBOARD_LIST,
    dashboard::DASHBOARD_SHOW,
    dashboard::DASHBOARD_WIDGET,
    dashboard::DASHBOARD_CREATE,
    dashboard::DASHBOARD_UPDATE,
    dashboard::DASHBOARD_DELETE,
    dashboard::DASHBOARD_ADD_WIDGET,
    dashboard::DASHBOARD_UPDATE_WIDGET,
    dashboard::DASHBOARD_REMOVE_WIDGET,
    view::LIST_LAYOUT_GET,
    view::LIST_LAYOUT_UPDATE,
    query::QUERY_PARSE,
    date::DATE_PARSE,
    schedule::SCHEDULE_GET,
    schedule::SCHEDULE_PREVIEW_MOVE,
    schedule::GANTT_LAYOUT_GET,
    schedule::GANTT_LAYOUT_UPDATE,
    baseline::BASELINE_LIST,
    baseline::BASELINE_CREATE,
    baseline::BASELINE_RENAME,
    baseline::BASELINE_DELETE,
    workdays::WORKDAYS_GET,
    workdays::HOLIDAY_ADD,
    workdays::HOLIDAY_DELETE,
    workdays::HOLIDAY_IMPORT,
    workdays::SCHEDULE_RESCHEDULE,
    git::GIT_GET,
    git::REPOSITORY_ADD,
    git::REPOSITORY_UPDATE,
    git::REPOSITORY_REMOVE,
    git::BRANCH_TEMPLATE,
    git::GIT_SCAN,
    git::GIT_COMMITS,
    wiki::WIKI_LIST,
    wiki::WIKI_SEARCH,
    wiki::WIKI_GET,
    wiki::WIKI_CREATE,
    wiki::WIKI_UPDATE,
    wiki::WIKI_MOVE,
    wiki::WIKI_DELETE,
    wiki::WIKI_HISTORY,
    wiki::WIKI_EXPORT,
    wiki::WIKI_IMPORT,
    wiki::WIKI_RELATED,
    wiki::WIKI_TEMPLATES,
    wiki_mirror::WIKI_MIRROR_GET,
    wiki_mirror::WIKI_MIRROR_UPDATE,
    wiki_mirror::WIKI_MIRROR_REMOVE,
    wiki_mirror::WIKI_SYNC,
    link::WIKI_BACKLINKS,
    link::WIKI_REFERENCES,
    link::TASK_BACKLINKS,
    link::TASK_REFERENCES,
    file::FILE_GET,
    file::FILE_READ,
    file::FILE_THUMBNAIL,
    file::FILE_ATTACH,
    file::FILE_DELETE,
    file::FILE_COVER,
    file::FILE_VERSIONS,
    file::FILE_UPLOAD_VERSION,
    file::FILE_RESTORE_VERSION,
    file::FILE_DELETE_VERSION,
    file::FILE_INDEX_STATUS,
    file::FILE_REINDEX,
    agent::AGENT_SESSIONS,
    agent::AGENT_POLICY_UPDATE,
    agent::AGENT_LIMITS_UPDATE,
    proposal::PROPOSAL_LIST,
    proposal::PROPOSAL_GET,
    proposal::PROPOSAL_APPROVE,
    proposal::PROPOSAL_REJECT,
    rules::RULES_UPDATE,
    automation::AUTOMATION_LIST,
    automation::AUTOMATION_GET,
    automation::AUTOMATION_CREATE,
    automation::AUTOMATION_UPDATE,
    automation::AUTOMATION_DELETE,
    automation::AUTOMATION_RUNS,
    automation::AUTOMATION_TEST,
    automation::AUTOMATION_RUN,
    history::HISTORY_FEED,
    history::HISTORY_REVERT,
    history::HISTORY_UNDO,
    history::HISTORY_REDO,
    trash::TRASH_LIST,
    trash::TRASH_RESTORE,
    trash::TRASH_PURGE,
    backup::BACKUP_CREATE,
    backup::BACKUP_LIST,
    backup::BACKUP_VERIFY,
    backup::BACKUP_RESTORE,
    backup::BACKUP_DELETE,
    backup::BACKUP_FOLDER_UPDATE,
    backup::BACKUP_SCHEDULE_UPDATE,
    backup::BACKUP_RUN,
    transfer::TRANSFER_EXPORT,
    transfer::TRANSFER_IMPORT,
    csv_import::TRANSFER_IMPORT_CSV,
    csv_import::CSV_PRESET_LIST,
    csv_import::CSV_PRESET_SAVE,
    csv_import::CSV_PRESET_DELETE,
    tool_import::TRANSFER_IMPORT_TRELLO,
    tool_import::TRANSFER_IMPORT_TODOIST,
    tool_import::TRANSFER_IMPORT_GITHUB,
    tool_import::TRANSFER_IMPORT_MARKDOWN,
    calendar::CALENDAR_EXPORT,
    calendar::CALENDAR_FEED_LIST,
    calendar::CALENDAR_FEED_SAVE,
    calendar::CALENDAR_FEED_DELETE,
];

/// The descriptor of the operation named `id`.
#[must_use]
pub fn descriptor(id: &str) -> Option<&'static OpDescriptor> {
    CATALOG.iter().find(|d| d.id == id)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn names_are_unique_and_shaped_area_verb() {
        let mut seen = HashSet::new();
        for d in CATALOG {
            assert!(seen.insert(d.id), "{} is listed twice", d.id);
            let (area, verb) = d.id.split_once('.').expect("area.verb");
            for part in [area, verb] {
                assert!(
                    !part.is_empty()
                        && part
                            .chars()
                            .all(|c| c.is_ascii_lowercase() || c == '_' || c == '.'),
                    "{} is not area.verb in lower case",
                    d.id
                );
            }
        }
    }

    #[test]
    fn app_operations_give_a_reason() {
        for d in CATALOG {
            let reason = match d.exposure {
                Exposure::App { reason } => Some(reason),
                Exposure::Data => None,
            };
            if d.safety == Safety::App {
                assert!(
                    reason.is_some(),
                    "{} is app class but exposed as data",
                    d.id
                );
            }
            if let Some(reason) = reason {
                assert!(
                    reason.split_whitespace().count() >= 5,
                    "{} needs a written reason for being app-only",
                    d.id
                );
            }
        }
    }

    #[test]
    fn queries_are_read_class_and_commands_are_not() {
        for d in CATALOG {
            match d.kind {
                OpKind::Query => assert_eq!(d.safety, Safety::Read, "{}", d.id),
                OpKind::Command => assert_ne!(d.safety, Safety::Read, "{}", d.id),
            }
        }
    }

    #[test]
    fn data_operations_without_a_command_are_listed() {
        let missing: Vec<&str> = CATALOG
            .iter()
            .filter(|d| matches!(d.exposure, Exposure::Data) && d.cli.is_none())
            .map(|d| d.id)
            .collect();
        if !missing.is_empty() {
            // A warning until every data operation has a command.
            eprintln!(
                "warning: data operations without a command: {}",
                missing.join(", ")
            );
        }
    }
}
