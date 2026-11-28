// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Importing the files other tools export: Trello boards, Todoist backups,
//! GitHub issues listed by its command line, and Markdown notes.
//!
//! Each tool has a reader that turns its file into a [`Source`]: projects
//! with their statuses, labels and versions, and items in order, parents
//! before their subtasks. The reader never panics on a file and holds it
//! to limits of size and count; what it can't take as it is becomes a
//! problem of the item or of the file. One writer then makes everything
//! in one command, as the person: the projects, statuses, labels, versions
//! and fields that are missing, and each item's task through the code of
//! `task.create`, with its comments, its repeat and, with `keep_dates`, its
//! own dates and past (see [`super::dated`]). A dry run runs the same
//! command and takes it back. Nothing here reaches the network.

mod github;
mod markdown;
mod todoist;
mod trello;

use std::collections::{BTreeMap, HashMap};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gk_api::ops::comment::CommentAddInput;
use gk_api::ops::common::{Category, Hue, Priority};
use gk_api::ops::csv_import::{CsvProblem, CsvSeverity};
use gk_api::ops::field::{CustomFieldCreateInput, CustomFieldKind};
use gk_api::ops::project::{LabelChange, ProjectCreateInput, StatusChange};
use gk_api::ops::recurrence::RecurrenceSetInput;
use gk_api::ops::task::{TaskCreateInput, TaskMoveInput, TaskUpdateInput};
use gk_api::ops::tool_import::{
    ToolCounts, ToolImportInput, ToolImportResult, ToolItem, ToolOutcome, ToolStatus,
    TransferImportGithub, TransferImportMarkdown, TransferImportTodoist, TransferImportTrello,
};
use gk_api::ops::version::VersionCreateInput;
use gk_api::{ErrorCode, OpError, Operation, descriptor};
use gk_core::{Day, Id, fold};
use serde_json::Value;

use super::csv::values::guess_category;
use super::dated::{self, SourceDates};
use super::resolve;
use crate::context::Context;
use crate::engine::Engine;
use crate::failure::Failure;
use crate::messages;
use crate::ops::lookup::{self, List, ProjectRow};
use crate::ops::{comment, custom_field, project, recurrence, rules, task, version};
use crate::registry::{CommandFn, Registry};
use crate::write::WriteCtx;

/// The largest file read whole (a Trello board, a JSON list of issues, a
/// CSV file of a project, a note).
pub(crate) const MAX_BYTES: u64 = 64 << 20;
/// The most items one import takes from the person.
const MAX_ITEMS: usize = 20_000;
/// The most from an agent.
const MAX_ITEMS_AGENT: usize = 2_000;
/// The most comments one item keeps.
pub(crate) const MAX_COMMENTS: usize = 500;
/// The longest title kept, in characters; longer ones are cut.
const MAX_TITLE: usize = 500;
/// The deepest nesting of subtasks kept; deeper items go under the last
/// item that is allowed.
pub(crate) const MAX_DEPTH: u32 = 8;

/// The tools.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Trello,
    Todoist,
    Github,
    Markdown,
}

impl Kind {
    /// As machine text.
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Trello => "trello",
            Self::Todoist => "todoist",
            Self::Github => "github",
            Self::Markdown => "markdown",
        }
    }
}

/// A status of the file: a list, section, state or heading.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct SourceStatus {
    pub(crate) name: String,
    /// What the file says it means, if it says.
    pub(crate) category: Option<Category>,
    /// Matched to the project's first status of its category rather than
    /// by name (GitHub's open and closed).
    pub(crate) by_category: bool,
}

/// A label of the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SourceLabel {
    pub(crate) name: String,
    pub(crate) hue: Option<Hue>,
}

/// A version of the file (a GitHub milestone).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct SourceVersion {
    pub(crate) name: String,
    pub(crate) description: String,
    pub(crate) due: Option<Day>,
}

/// A comment of the file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct SourceComment {
    pub(crate) author: Option<String>,
    pub(crate) at: Option<i64>,
    pub(crate) body: String,
}

/// Why an item is left out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Skip {
    Archived,
    PullRequest,
    /// Its text starts with the key of a task here: a written-back item.
    AlreadyImported,
}

/// One item of the file: a card, task, issue or checklist item.
#[derive(Debug, Clone, Default)]
pub(crate) struct Item {
    /// Where it is in the file, for people.
    pub(crate) source: String,
    /// Its parent, by index among the project's items; always earlier.
    pub(crate) parent: Option<usize>,
    pub(crate) title: String,
    pub(crate) description: String,
    /// The file's status, by name among the project's statuses.
    pub(crate) status: Option<String>,
    /// Closed, when the file gives no status (a checked item).
    pub(crate) closed: bool,
    pub(crate) labels: Vec<String>,
    pub(crate) priority: Option<Priority>,
    pub(crate) start: Option<Day>,
    pub(crate) due: Option<Day>,
    pub(crate) version: Option<String>,
    /// GitHub's issue number.
    pub(crate) number: Option<i64>,
    pub(crate) created: Option<i64>,
    pub(crate) closed_at: Option<i64>,
    pub(crate) updated: Option<i64>,
    pub(crate) comments: Vec<SourceComment>,
    /// Its moves into the file's statuses, by name, oldest first.
    pub(crate) moves: Vec<(i64, String)>,
    /// A due date in words the reader couldn't read (`tomorrow`), for the
    /// engine's date parser.
    pub(crate) due_text: Option<String>,
    /// A repeat in words (`every monday`).
    pub(crate) recurrence: Option<String>,
    /// Trello's members, by name.
    pub(crate) members: Vec<String>,
    pub(crate) skip: Option<Skip>,
    /// Its checklist: done and in all, for the preview.
    pub(crate) checklist: Option<[u32; 2]>,
    /// Markdown: the file (by index of [`Source::files`]) and line (from 0)
    /// the item is on, for writing back.
    pub(crate) line: Option<(usize, usize)>,
    pub(crate) problems: Vec<CsvProblem>,
}

/// One project of the file.
#[derive(Debug, Clone, Default)]
pub(crate) struct SourceProject {
    pub(crate) name: String,
    pub(crate) statuses: Vec<SourceStatus>,
    pub(crate) labels: Vec<SourceLabel>,
    pub(crate) versions: Vec<SourceVersion>,
    pub(crate) items: Vec<Item>,
}

/// What a reader made of a file.
#[derive(Debug, Clone, Default)]
pub(crate) struct Source {
    pub(crate) projects: Vec<SourceProject>,
    pub(crate) problems: Vec<CsvProblem>,
    /// Markdown: the files read, for writing back.
    pub(crate) files: Vec<PathBuf>,
}

impl Source {
    fn items(&self) -> usize {
        self.projects.iter().map(|p| p.items.len()).sum()
    }
}

/// A problem with its message.
pub(crate) fn problem(
    severity: CsvSeverity,
    code: &str,
    id: &str,
    args: &[(&str, String)],
) -> CsvProblem {
    CsvProblem {
        severity,
        column: None,
        code: code.to_owned(),
        message: messages::text(id, args),
        message_id: Some(id.to_owned()),
        args: args
            .iter()
            .map(|(k, v)| ((*k).to_owned(), v.clone()))
            .collect(),
    }
}

/// A warning with its message.
pub(crate) fn warning(code: &str, id: &str, args: &[(&str, String)]) -> CsvProblem {
    problem(CsvSeverity::Warning, code, id, args)
}

/// A problem from an error of the operation that refused something.
fn refused(code: &str, e: &OpError) -> CsvProblem {
    CsvProblem {
        severity: CsvSeverity::Warning,
        column: None,
        code: code.to_owned(),
        message: e.message.clone(),
        message_id: e
            .details
            .get("message_id")
            .and_then(Value::as_str)
            .map(str::to_owned),
        args: BTreeMap::new(),
    }
}

/// A title as the program takes it: on one line, without control
/// characters, at most [`MAX_TITLE`] characters.
pub(crate) fn clean_title(text: &str) -> String {
    let one: String = text
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let joined = one.split_whitespace().collect::<Vec<_>>().join(" ");
    joined.chars().take(MAX_TITLE).collect()
}

/// Text for a description: without control characters other than line
/// breaks and tabs, with `\n` line breaks.
pub(crate) fn clean_text(text: &str) -> String {
    text.replace("\r\n", "\n")
        .chars()
        .filter(|c| !c.is_control() || matches!(c, '\n' | '\t'))
        .collect::<String>()
        .trim_end()
        .to_owned()
}

/// The nearest hue of the palette to a colour: a CSS name or `#rrggbb`.
pub(crate) fn nearest_hue(colour: &str) -> Option<Hue> {
    let c = colour.trim().trim_start_matches('#').to_ascii_lowercase();
    let named = match c.as_str() {
        "red" => Some(Hue::Red),
        "orange" => Some(Hue::Orange),
        "yellow" | "lime" => Some(Hue::Yellow),
        "green" => Some(Hue::Green),
        "sky" | "teal" => Some(Hue::Teal),
        "blue" => Some(Hue::Blue),
        "purple" => Some(Hue::Purple),
        "pink" => Some(Hue::Pink),
        "black" | "grey" | "gray" => Some(Hue::Grey),
        _ => None,
    };
    if named.is_some() {
        return named;
    }
    // Trello's shades: `green_dark`, `red_light`.
    if let Some((base, _)) = c.split_once('_') {
        return nearest_hue(base);
    }
    if c.len() != 6 || !c.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let channel = |i: usize| f64::from(u8::from_str_radix(&c[i..i + 2], 16).unwrap_or(0)) / 255.0;
    let (r, g, b) = (channel(0), channel(2), channel(4));
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    if delta < 0.12 {
        return Some(Hue::Grey);
    }
    let h = if (max - r).abs() < f64::EPSILON {
        60.0 * (((g - b) / delta).rem_euclid(6.0))
    } else if (max - g).abs() < f64::EPSILON {
        60.0 * ((b - r) / delta + 2.0)
    } else {
        60.0 * ((r - g) / delta + 4.0)
    };
    Some(match h {
        h if h < 15.0 => Hue::Red,
        h if h < 40.0 => Hue::Orange,
        h if h < 70.0 => Hue::Yellow,
        h if h < 160.0 => Hue::Green,
        h if h < 195.0 => Hue::Teal,
        h if h < 245.0 => Hue::Blue,
        h if h < 290.0 => Hue::Purple,
        h if h < 345.0 => Hue::Pink,
        _ => Hue::Red,
    })
}

/// Reads at most [`MAX_BYTES`] of a file, refusing what is no file or is
/// larger.
pub(crate) fn read_file(path: &Path) -> Result<Vec<u8>, OpError> {
    let unreadable = |e: std::io::Error| {
        messages::invalid_at("path", "import-unreadable", &[("detail", e.to_string())])
    };
    let meta = std::fs::symlink_metadata(path).map_err(unreadable)?;
    if !meta.is_file() {
        return Err(messages::invalid_at("path", "import-not-a-file", &[]));
    }
    let too_large = || {
        messages::invalid_at(
            "path",
            "import-too-large",
            &[("max", (MAX_BYTES >> 20).to_string())],
        )
    };
    if meta.len() > MAX_BYTES {
        return Err(too_large());
    }
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .map_err(unreadable)?
        .take(MAX_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(unreadable)?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err(too_large());
    }
    Ok(bytes)
}

/// `bytes` as UTF-8 text, without a byte order mark.
pub(crate) fn utf8(bytes: Vec<u8>) -> Result<String, OpError> {
    let text = String::from_utf8(bytes).map_err(|e| {
        messages::invalid_at(
            "path",
            "import-not-utf8",
            &[("offset", e.utf8_error().valid_up_to().to_string())],
        )
    })?;
    Ok(text
        .strip_prefix('\u{feff}')
        .map(str::to_owned)
        .unwrap_or(text))
}

/// A JSON file that isn't what the reader expects.
pub(crate) fn bad_json(e: &serde_json::Error) -> OpError {
    messages::invalid_at(
        "path",
        "import-bad-json",
        &[("line", e.line().to_string()), ("detail", e.to_string())],
    )
}

/// A moment written as RFC 3339 (`2026-10-05T09:00:00Z`).
pub(crate) fn rfc3339_ms(text: &str) -> Option<i64> {
    text.trim()
        .parse::<jiff::Timestamp>()
        .ok()
        .map(jiff::Timestamp::as_millisecond)
}

/// The day of an RFC 3339 moment or a plain date, in UTC.
pub(crate) fn day_of(text: &str) -> Option<Day> {
    let t = text.trim();
    t.get(..10).and_then(|d| d.parse::<Day>().ok())
}

/// The header line of an imported comment: who wrote it and when, as the
/// other tool says, in the person's language.
fn comment_header(c: &SourceComment, zone: &crate::time::Zone) -> Option<String> {
    let author = c
        .author
        .as_deref()
        .map(clean_title)
        .filter(|a| !a.is_empty());
    let when = c.at.map(|at| {
        let day = zone.day_of(at);
        messages::Arg::Date(day.to_string())
    });
    let text = match (author, when) {
        (Some(a), Some(d)) => messages::ENGINE.format(
            "import-comment-by-on",
            &[("author", messages::Arg::Text(a)), ("date", d)],
        ),
        (Some(a), None) => {
            messages::ENGINE.format("import-comment-by", &[("author", messages::Arg::Text(a))])
        }
        (None, Some(d)) => messages::ENGINE.format("import-comment-on", &[("date", d)]),
        (None, None) => return None,
    };
    Some(format!("> {text}"))
}

/// Where the tasks of one project of the file go.
#[derive(Debug, Clone)]
enum Into {
    /// An existing project, by key.
    Existing(String),
    /// A new project with this name and key, inside the project `parent`.
    New {
        name: String,
        key: String,
        parent: Option<String>,
    },
}

/// What a whole import needs besides the file.
#[derive(Debug, Clone)]
struct Plan {
    kind: Kind,
    targets: Vec<Into>,
    statuses: BTreeMap<String, String>,
    categories: BTreeMap<String, Category>,
    members: bool,
    keep_dates: bool,
}

/// What the command made, item by item.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
struct Written {
    projects: Vec<String>,
    new_projects: Vec<String>,
    counts: ToolCounts,
    statuses: Vec<ToolStatus>,
    items: Vec<ToolItem>,
    group: Option<String>,
    /// The keys of the tasks made, by project and item, for writing back.
    keys: Vec<Vec<Option<String>>>,
}

fn stops_all(f: &Failure) -> bool {
    match f {
        Failure::Op(e) => matches!(
            e.code,
            ErrorCode::Limit | ErrorCode::Forbidden | ErrorCode::Storage | ErrorCode::Busy
        ),
        Failure::Store(_) | Failure::SnapshotFirst { .. } => true,
    }
}

/// A failure that stops everything, or a problem of one item.
fn item_failure(f: Failure, code: &str) -> Result<CsvProblem, Failure> {
    if stops_all(&f) {
        return Err(f);
    }
    Ok(refused(code, &OpError::from(f)))
}

/// A key for a new project from its name: the first letters of its words,
/// or its first letters, made free with a number.
fn suggest_key(w: &WriteCtx<'_>, name: &str, taken: &[String]) -> Result<String, Failure> {
    let letters: Vec<char> = name
        .split(|c: char| !c.is_alphanumeric())
        .filter_map(|word| word.chars().find(char::is_ascii_alphabetic))
        .map(|c| c.to_ascii_uppercase())
        .collect();
    let mut base: String = if letters.len() >= 2 {
        letters.into_iter().take(4).collect()
    } else {
        name.chars()
            .filter(char::is_ascii_alphanumeric)
            .map(|c| c.to_ascii_uppercase())
            .skip_while(char::is_ascii_digit)
            .take(4)
            .collect()
    };
    if base.len() < 2 {
        base = "IM".to_owned();
    }
    let free = |w: &WriteCtx<'_>, key: &str| -> Result<bool, Failure> {
        if taken.iter().any(|t| t == key) {
            return Ok(false);
        }
        let used: Option<i64> = w
            .tx()
            .query_row(
                "SELECT 1 FROM projects WHERE key = ?1
                 UNION SELECT 1 FROM project_key_aliases WHERE key = ?1",
                [key],
                |r| r.get(0),
            )
            .ok();
        Ok(used.is_none())
    };
    if free(w, &base)? {
        return Ok(base);
    }
    for n in 2..1000 {
        let key = format!("{base}{n}");
        if free(w, &key)? {
            return Ok(key);
        }
    }
    Ok(base)
}

/// One status of the file, resolved in the project: its name there and
/// whether this made it.
#[derive(Debug, Clone)]
struct Resolved {
    name: String,
    category: Category,
    new: bool,
}

fn category_text(c: Category) -> &'static str {
    match c {
        Category::Todo => "todo",
        Category::InProgress => "in_progress",
        Category::Done => "done",
        Category::Cancelled => "cancelled",
    }
}

/// Whether tasks of a category count as closed.
fn is_closed(c: Category) -> bool {
    matches!(c, Category::Done | Category::Cancelled)
}

fn category_of(text: &str) -> Category {
    match text {
        "in_progress" => Category::InProgress,
        "done" => Category::Done,
        "cancelled" => Category::Cancelled,
        _ => Category::Todo,
    }
}

/// The project's status for each status of the file, made when missing.
fn resolve_statuses(
    w: &mut WriteCtx<'_>,
    p: &ProjectRow,
    src: &SourceProject,
    plan: &Plan,
) -> Result<HashMap<String, Resolved>, Failure> {
    let mut out = HashMap::new();
    let last = src.statuses.len().saturating_sub(1);
    for (i, s) in src.statuses.iter().enumerate() {
        let key = fold(&s.name);
        if out.contains_key(&key) {
            continue;
        }
        let existing = lookup::all(w.tx(), List::Statuses, p.id)?;
        let mapped = plan
            .statuses
            .iter()
            .find(|(k, _)| fold(k.trim()) == key)
            .map(|(_, v)| v.trim().to_owned());
        let category = plan
            .categories
            .iter()
            .find(|(k, _)| fold(k.trim()) == key)
            .map(|(_, c)| *c)
            .or(s.category)
            .unwrap_or_else(|| {
                let guess = guess_category(&s.name);
                // A board's last list is where finished cards go.
                if plan.kind == Kind::Trello && i == last && i > 0 && guess == Category::Todo {
                    Category::Done
                } else {
                    guess
                }
            });
        let wanted = mapped.clone().unwrap_or_else(|| clean_title(&s.name));
        let found = if s.by_category && mapped.is_none() {
            existing
                .iter()
                .find(|e| e.kind == category_text(category))
                .or_else(|| {
                    existing
                        .iter()
                        .find(|e| is_closed(category_of(&e.kind)) == is_closed(category))
                })
        } else {
            existing.iter().find(|e| fold(&e.name) == fold(&wanted))
        };
        let resolved = match found {
            Some(e) => Resolved {
                name: e.name.clone(),
                category: category_of(&e.kind),
                new: false,
            },
            None => {
                let hue = match category {
                    Category::Done => Hue::Green,
                    Category::InProgress => Hue::Blue,
                    Category::Todo | Category::Cancelled => Hue::Grey,
                };
                project::apply_status(
                    w,
                    p,
                    &StatusChange {
                        name: Some(wanted.clone()),
                        category: Some(category),
                        hue: Some(hue),
                        ..StatusChange::default()
                    },
                )?;
                Resolved {
                    name: wanted,
                    category,
                    new: true,
                }
            }
        };
        out.insert(key, resolved);
    }
    Ok(out)
}

/// The project's first status of a closed or an open category.
fn first_of(w: &WriteCtx<'_>, p: &ProjectRow, closed: bool) -> Result<Option<String>, Failure> {
    let all = lookup::all(w.tx(), List::Statuses, p.id)?;
    let wanted = if closed { "done" } else { "todo" };
    Ok(all
        .iter()
        .find(|s| s.kind == wanted)
        .or_else(|| {
            all.iter()
                .find(|s| is_closed(category_of(&s.kind)) == closed)
        })
        .map(|s| s.name.clone()))
}

/// Makes the labels of the file the project lacks; returns how many.
fn ensure_labels(
    w: &mut WriteCtx<'_>,
    p: &ProjectRow,
    src: &SourceProject,
) -> Result<u64, Failure> {
    let mut wanted: Vec<(String, Option<Hue>)> = src
        .labels
        .iter()
        .map(|l| (clean_title(&l.name), l.hue))
        .collect();
    for item in src.items.iter().filter(|i| i.skip.is_none()) {
        for l in &item.labels {
            wanted.push((clean_title(l), None));
        }
    }
    let mut made = 0;
    let mut seen: Vec<String> = Vec::new();
    for (name, hue) in wanted {
        let key = fold(&name);
        if name.is_empty() || seen.contains(&key) {
            continue;
        }
        seen.push(key.clone());
        let exists = lookup::all(w.tx(), List::Labels, p.id)?
            .iter()
            .any(|l| fold(&l.name) == key);
        if exists {
            continue;
        }
        project::apply_label(
            w,
            p,
            &LabelChange {
                name: Some(name),
                hue,
                ..LabelChange::default()
            },
        )?;
        made += 1;
    }
    Ok(made)
}

/// The name of the field that keeps GitHub's issue number.
pub(crate) const GITHUB_FIELD: &str = "GitHub #";
/// The name of the field that keeps Trello's members.
const MEMBERS_FIELD: &str = "Trello people";

/// Makes a field of the project when it has none of that name.
fn ensure_field(
    w: &mut WriteCtx<'_>,
    p: &ProjectRow,
    name: &str,
    kind: CustomFieldKind,
    options: Vec<String>,
) -> Result<(), Failure> {
    let fields = custom_field::rows(w.tx(), Some(p.id))?;
    if custom_field::named(&fields, name).is_some() {
        return Ok(());
    }
    custom_field::create(
        w,
        CustomFieldCreateInput {
            project: Some(p.id.to_string()),
            name: name.to_owned(),
            kind,
            options,
            ..CustomFieldCreateInput::default()
        },
    )?;
    Ok(())
}

/// The task of the project whose field "GitHub #" holds `number`.
fn task_with_number(
    w: &WriteCtx<'_>,
    p: &ProjectRow,
    number: i64,
) -> Result<Option<String>, Failure> {
    let fields = custom_field::rows(w.tx(), Some(p.id))?;
    let Some(field) = custom_field::named(&fields, GITHUB_FIELD) else {
        return Ok(None);
    };
    let found: Option<i64> = w
        .tx()
        .query_row(
            "SELECT t.number FROM custom_values v JOIN tasks t ON t.id = v.task_id
              WHERE v.field_id = ?1 AND t.project_id = ?2 AND t.deleted_at IS NULL
                AND CAST(v.value AS INTEGER) = ?3
              ORDER BY t.number LIMIT 1",
            gk_store::rusqlite::params![lookup::b(field.id), lookup::b(p.id), number],
            |r| r.get(0),
        )
        .ok();
    found.map(|n| lookup::task_key(w.tx(), p.id, n)).transpose()
}

/// The labels of a task, by name.
fn labels_of(w: &WriteCtx<'_>, task: Id) -> Result<Vec<String>, Failure> {
    let mut stmt = w.tx().prepare_cached(
        "SELECT l.name FROM task_labels x JOIN labels l ON l.id = x.label_id
          WHERE x.task_id = ?1 ORDER BY l.name",
    )?;
    let names = stmt
        .query_map([lookup::b(task)], |r| r.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(names)
}

/// Changes a task of an earlier GitHub import to match the file: title,
/// description, labels, version and whether it is closed. Returns whether
/// anything changed.
fn update_existing(
    w: &mut WriteCtx<'_>,
    key: &str,
    item: &Item,
    description: &str,
    status: Option<&str>,
    labels: &[String],
    version: Option<String>,
) -> Result<bool, Failure> {
    let row = lookup::task(w.tx(), "key", key)?;
    let (title, text, closed): (String, String, bool) = w.tx().query_row(
        "SELECT t.title, t.description, t.closed_at IS NOT NULL FROM tasks t WHERE t.id = ?1",
        [lookup::b(row.id)],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )?;
    let have = labels_of(w, row.id)?;
    let mut want: Vec<String> = labels.to_vec();
    want.sort();
    let mut have_sorted = have.clone();
    have_sorted.sort();
    let title_new = clean_title(&item.title);
    let mut input = TaskUpdateInput {
        key: key.to_owned(),
        ..TaskUpdateInput::default()
    };
    let mut changed = false;
    if title_new != title && !title_new.is_empty() {
        input.title = Some(title_new);
        changed = true;
    }
    if description != text {
        input.description = Some(description.to_owned());
        changed = true;
    }
    if fold(&want.join("\n")) != fold(&have_sorted.join("\n")) {
        input.labels = Some(want);
        changed = true;
    }
    if let Some(v) = version {
        input.fix_version = Some(v);
    }
    let before = w.changed_of(crate::ops::fields::TASK).len();
    if changed || input.fix_version.is_some() {
        task::update(w, input)?;
    }
    if closed != item.closed
        && let Some(s) = status
    {
        task::move_task(
            w,
            TaskMoveInput {
                key: key.to_owned(),
                status: Some(s.to_owned()),
                ..TaskMoveInput::default()
            },
        )?;
        changed = true;
    }
    Ok(changed || w.changed_of(crate::ops::fields::TASK).len() > before)
}

/// The command: every project of the file into its target.
#[allow(clippy::too_many_lines)]
fn write(w: &mut WriteCtx<'_>, src: &Source, plan: &Plan) -> Result<Written, Failure> {
    let mut out = Written::default();
    let mut new_keys: Vec<String> = Vec::new();
    for (pi, sp) in src.projects.iter().enumerate() {
        let target = plan.targets.get(pi).cloned().unwrap_or(Into::New {
            name: sp.name.clone(),
            key: String::new(),
            parent: None,
        });
        let p = match target {
            Into::Existing(key) => {
                let p = lookup::project(w.tx(), "project", &key)?;
                lookup::ensure_active(&p)?;
                p
            }
            Into::New { name, key, parent } => {
                let key = if key.is_empty() {
                    suggest_key(w, &name, &new_keys)?
                } else {
                    key
                };
                let name = clean_title(&name);
                let name = if name.is_empty() { key.clone() } else { name };
                project::create(
                    w,
                    ProjectCreateInput {
                        name,
                        key: key.clone(),
                        parent,
                        ..ProjectCreateInput::default()
                    },
                )
                .map_err(|f| match f {
                    Failure::Op(e) => Failure::Op(e.with_detail("field", "new_key")),
                    other => other,
                })?;
                new_keys.push(key.clone());
                out.new_projects.push(key.clone());
                lookup::project(w.tx(), "project", &key)?
            }
        };
        out.projects.push(p.key.clone());

        let statuses = resolve_statuses(w, &p, sp, plan)?;
        out.counts.statuses += statuses.values().filter(|s| s.new).count() as u64;
        out.counts.labels += ensure_labels(w, &p, sp)?;
        let mut versions: HashMap<String, String> = HashMap::new();
        for v in &sp.versions {
            let name = clean_title(&v.name);
            if name.is_empty() {
                continue;
            }
            match version::resolve_for_task(w.tx(), &p, "fix_version", &name) {
                Ok(id) => {
                    versions.insert(fold(&name), id.to_string());
                }
                Err(_) => {
                    let made = w.attempt(|w| {
                        version::create(
                            w,
                            VersionCreateInput {
                                project: p.id.to_string(),
                                name: name.clone(),
                                description: (!v.description.is_empty())
                                    .then(|| clean_text(&v.description)),
                                due_date: v.due.map(|d| d.to_string()),
                                ..VersionCreateInput::default()
                            },
                        )
                    });
                    match made {
                        Ok(change) => {
                            versions.insert(fold(&name), change.version.id.clone());
                            out.counts.versions += 1;
                        }
                        Err(f) => {
                            let prob = item_failure(f, "version_refused")?;
                            out.items.push(ToolItem {
                                source: name.clone(),
                                title: name,
                                depth: 0,
                                outcome: ToolOutcome::Skipped,
                                key: None,
                                project: Some(p.key.clone()),
                                status: None,
                                closed: false,
                                labels: Vec::new(),
                                due_date: None,
                                checklist: None,
                                problems: vec![prob],
                            });
                        }
                    }
                }
            }
        }
        if plan.kind == Kind::Github {
            ensure_field(w, &p, GITHUB_FIELD, CustomFieldKind::Integer, Vec::new())?;
        }
        if plan.members {
            let mut names: Vec<String> = sp
                .items
                .iter()
                .flat_map(|i| i.members.iter().map(|m| clean_title(m)))
                .filter(|m| !m.is_empty())
                .collect();
            names.sort();
            names.dedup();
            if !names.is_empty() {
                ensure_field(w, &p, MEMBERS_FIELD, CustomFieldKind::MultiSelect, names)?;
            }
        }
        let open_status = first_of(w, &p, false)?;
        let done_status = first_of(w, &p, true)?;
        let mut counted: HashMap<String, u64> = HashMap::new();

        let mut keys: Vec<Option<String>> = vec![None; sp.items.len()];
        let mut depths: Vec<u32> = vec![0; sp.items.len()];
        for (i, item) in sp.items.iter().enumerate() {
            let depth = item
                .parent
                .map_or(0, |pi| depths.get(pi).map_or(0, |d| d + 1));
            depths[i] = depth;
            let mut problems = item.problems.clone();
            let (status, closed_status) = match &item.status {
                Some(s) => match statuses.get(&fold(s)) {
                    Some(r) => (Some(r.name.clone()), is_closed(r.category)),
                    None => (None, false),
                },
                None if item.closed => (done_status.clone(), true),
                None => (None, false),
            };
            let closed = closed_status || item.closed;
            let status = if item.closed && !closed_status {
                done_status.clone()
            } else {
                status
            };
            let mut entry = ToolItem {
                source: item.source.clone(),
                title: clean_title(&item.title),
                depth,
                outcome: ToolOutcome::Skipped,
                key: None,
                project: Some(p.key.clone()),
                status: status.clone().or_else(|| open_status.clone()),
                closed,
                labels: item.labels.iter().map(|l| clean_title(l)).collect(),
                due_date: item.due.map(|d| d.to_string()),
                checklist: item.checklist,
                problems: Vec::new(),
            };
            if let Some(skip) = item.skip {
                let (code, id) = match skip {
                    Skip::Archived => ("archived", "import-item-archived"),
                    Skip::PullRequest => ("pull_request", "import-item-pull-request"),
                    Skip::AlreadyImported => ("already_imported", "import-item-already-imported"),
                };
                problems.push(warning(code, id, &[]));
                entry.problems = problems;
                out.counts.skipped += 1;
                out.items.push(entry);
                continue;
            }
            if entry.title.is_empty() {
                problems.push(problem(
                    CsvSeverity::Error,
                    "no_title",
                    "import-item-no-title",
                    &[],
                ));
                entry.problems = problems;
                out.counts.skipped += 1;
                out.items.push(entry);
                continue;
            }
            if let Some(s) = &entry.status {
                *counted.entry(fold(s)).or_default() += 1;
            }
            let parent_key = item.parent.and_then(|pi| keys.get(pi).cloned().flatten());
            let fix_version = item
                .version
                .as_ref()
                .and_then(|v| versions.get(&fold(&clean_title(v))).cloned());
            let labels: Vec<String> = item
                .labels
                .iter()
                .map(|l| clean_title(l))
                .filter(|l| !l.is_empty())
                .collect();
            let mut description = clean_text(&item.description);
            let mut due = item.due;
            if let Some(text) = &item.due_text {
                let parsed = task::parse_date(w.tx(), w.zone(), w.now(), "due_date", text);
                match parsed {
                    Ok(day) => due = Some(day),
                    Err(_) => {
                        problems.push(warning(
                            "unread_date",
                            "import-item-unread-date",
                            &[("value", text.clone())],
                        ));
                        let note = messages::ENGINE
                            .text("import-original-date", &[("value", clean_title(text))]);
                        description = if description.is_empty() {
                            note
                        } else {
                            format!("{description}\n\n{note}")
                        };
                    }
                }
            }
            entry.due_date = due.map(|d| d.to_string());
            let mut fields = BTreeMap::new();
            if let Some(n) = item.number {
                fields.insert(GITHUB_FIELD.to_owned(), Value::from(n));
            }
            if plan.members && !item.members.is_empty() {
                fields.insert(
                    MEMBERS_FIELD.to_owned(),
                    Value::Array(
                        item.members
                            .iter()
                            .map(|m| Value::String(clean_title(m)))
                            .collect(),
                    ),
                );
            }

            // An issue imported before is brought up to date instead.
            if let Some(n) = item.number
                && let Some(existing) = task_with_number(w, &p, n)?
            {
                let move_to = if item.closed {
                    done_status.clone()
                } else {
                    open_status.clone()
                };
                let changed = w.attempt(|w| {
                    update_existing(
                        w,
                        &existing,
                        item,
                        &description,
                        move_to.as_deref(),
                        &labels,
                        fix_version.clone(),
                    )
                });
                match changed {
                    Ok(true) => {
                        out.counts.updated += 1;
                        entry.outcome = ToolOutcome::Updated;
                    }
                    Ok(false) => {
                        out.counts.unchanged += 1;
                        entry.outcome = ToolOutcome::Unchanged;
                    }
                    Err(f) => {
                        problems.push(item_failure(f, "update_refused")?);
                        out.counts.skipped += 1;
                    }
                }
                keys[i] = Some(existing.clone());
                entry.key = Some(existing);
                entry.problems = problems;
                out.items.push(entry);
                continue;
            }

            let input = TaskCreateInput {
                project: p.id.to_string(),
                title: entry.title.clone(),
                description: (!description.is_empty()).then_some(description),
                status: status.clone(),
                priority: item.priority,
                labels,
                fix_version,
                parent: parent_key,
                start_date: item.start.map(|d| d.to_string()),
                due_date: due.map(|d| d.to_string()),
                fields,
                ..TaskCreateInput::default()
            };
            let made = w.attempt(|w| {
                let (id, key) = task::create_new(w, input)?;
                rules::enforce_created(w, id)?;
                Ok((id, key))
            });
            let (id, key) = match made {
                Ok(m) => m,
                Err(f) => {
                    let mut prob = item_failure(f, "refused")?;
                    prob.severity = CsvSeverity::Error;
                    problems.push(prob);
                    entry.problems = problems;
                    out.counts.skipped += 1;
                    out.items.push(entry);
                    continue;
                }
            };
            out.counts.created += 1;
            if depth > 0 {
                out.counts.subtasks += 1;
            }
            if closed {
                out.counts.closed += 1;
            }
            for c in item.comments.iter().take(MAX_COMMENTS) {
                let body = clean_text(&c.body);
                let body = match comment_header(c, w.zone()) {
                    Some(h) if body.is_empty() => h,
                    Some(h) => format!("{h}\n\n{body}"),
                    None => body,
                };
                if body.trim().is_empty() {
                    continue;
                }
                let input = CommentAddInput {
                    key: key.clone(),
                    body,
                    ..CommentAddInput::default()
                };
                match w.attempt(|w| comment::add_comment(w, &input, "body")) {
                    Ok(_) => out.counts.comments += 1,
                    Err(f) => problems.push(item_failure(f, "comment_refused")?),
                }
            }
            if let Some(rule) = &item.recurrence {
                let input = RecurrenceSetInput {
                    key: key.clone(),
                    text: Some(rule.clone()),
                    ..RecurrenceSetInput::default()
                };
                match w.attempt(|w| recurrence::set(w, input)) {
                    Ok(_) => out.counts.recurring += 1,
                    Err(f) => {
                        let mut prob = item_failure(f, "recurrence_refused")?;
                        prob.code = "recurrence_refused".to_owned();
                        problems.push(prob);
                    }
                }
            }
            if plan.keep_dates {
                let mut moves = Vec::new();
                for (at, name) in &item.moves {
                    if let Some(r) = statuses.get(&fold(name))
                        && let Ok(s) = lookup::named(w.tx(), List::Statuses, &p, "status", &r.name)
                    {
                        moves.push((*at, s.id));
                    }
                }
                let dates = SourceDates {
                    created: item.created,
                    closed: if closed { item.closed_at } else { None },
                    updated: item.updated,
                    moves,
                    ..SourceDates::default()
                };
                if !dates.is_empty() && dated::keep(w, id, plan.kind.as_str(), &dates)? {
                    out.counts.dated += 1;
                }
            }
            entry.outcome = ToolOutcome::Created;
            keys[i] = Some(key.clone());
            entry.key = Some(key);
            entry.problems = problems;
            out.items.push(entry);
        }
        for s in &sp.statuses {
            let Some(r) = statuses.get(&fold(&s.name)) else {
                continue;
            };
            if out
                .statuses
                .iter()
                .any(|t| fold(&t.source) == fold(&s.name))
            {
                continue;
            }
            out.statuses.push(ToolStatus {
                source: s.name.clone(),
                to: r.name.clone(),
                category: r.category,
                new: r.new,
                items: sp
                    .items
                    .iter()
                    .filter(|i| {
                        i.skip.is_none()
                            && i.status
                                .as_deref()
                                .is_some_and(|x| fold(x) == fold(&s.name))
                    })
                    .count() as u64,
            });
        }
        out.keys.push(keys);
    }
    out.counts.items = out.items.len() as u64;
    out.counts.problems = out.items.iter().filter(|i| !i.problems.is_empty()).count() as u64;
    Ok(out)
}

fn to_json<T: serde::Serialize>(v: &T) -> Result<Value, Failure> {
    serde_json::to_value(v).map_err(|e| {
        Failure::Op(messages::storage(
            "storage-json",
            &[("error", e.to_string())],
        ))
    })
}

pub(crate) fn register(r: &mut Registry) {
    r.engine_op::<TransferImportTrello, _>(
        crate::ops::desc::<TransferImportTrello>(),
        |engine, ctx, input| engine.import_tool(ctx, Kind::Trello, &input),
    );
    r.engine_op::<TransferImportTodoist, _>(
        crate::ops::desc::<TransferImportTodoist>(),
        |engine, ctx, input| engine.import_tool(ctx, Kind::Todoist, &input),
    );
    r.engine_op::<TransferImportGithub, _>(
        crate::ops::desc::<TransferImportGithub>(),
        |engine, ctx, input| engine.import_tool(ctx, Kind::Github, &input),
    );
    r.engine_op::<TransferImportMarkdown, _>(
        crate::ops::desc::<TransferImportMarkdown>(),
        |engine, ctx, input| engine.import_tool(ctx, Kind::Markdown, &input),
    );
}

fn op_id(kind: Kind) -> &'static str {
    match kind {
        Kind::Trello => TransferImportTrello::ID,
        Kind::Todoist => TransferImportTodoist::ID,
        Kind::Github => TransferImportGithub::ID,
        Kind::Markdown => TransferImportMarkdown::ID,
    }
}

/// What a reader is told besides the file.
pub(crate) struct ReadOptions<'a> {
    pub(crate) input: &'a ToolImportInput,
    pub(crate) zone: &'a crate::time::Zone,
    pub(crate) now: i64,
    pub(crate) max_items: usize,
    /// The keys of the target project's tasks, for items written back.
    pub(crate) known_keys: &'a dyn Fn(&str) -> bool,
}

impl Engine {
    /// Imports the file of another tool, or with `dry_run` only checks it.
    #[allow(clippy::too_many_lines)]
    pub(crate) fn import_tool(
        &self,
        ctx: &Context,
        kind: Kind,
        input: &ToolImportInput,
    ) -> Result<ToolImportResult, OpError> {
        let path = match (&input.path, &input.text, kind) {
            (Some(_), Some(_), _) => {
                return Err(messages::invalid_at("text", "import-path-and-text", &[]));
            }
            (None, Some(_), Kind::Markdown) => None,
            (None, Some(_), _) => {
                return Err(messages::invalid_at(
                    "text",
                    "import-text-markdown-only",
                    &[],
                ));
            }
            (Some(p), None, _) => Some(resolve(
                self,
                ctx,
                p,
                "path",
                crate::agent_files::Access::Read,
            )?),
            (None, None, _) => return Err(messages::invalid_at("path", "import-no-file", &[])),
        };
        if input.write_back && (kind != Kind::Markdown || path.is_none()) {
            return Err(messages::invalid_at(
                "write_back",
                "import-write-back-files",
                &[],
            ));
        }
        if input.project.is_some() && input.new_key.is_some() {
            return Err(messages::invalid_at(
                "new_key",
                "import-project-and-new-key",
                &[],
            ));
        }
        let zone = self.env.zone.clone();
        let max_items = if ctx.is_agent() {
            MAX_ITEMS_AGENT
        } else {
            MAX_ITEMS
        };
        let target_project = match &input.project {
            Some(p) => Some(
                self.store()
                    .read(|tx| {
                        let _scope = crate::scope::enter(tx, ctx)?;
                        let row = lookup::project(tx, "project", p)?;
                        lookup::ensure_active(&row)?;
                        Ok::<_, Failure>(row)
                    })
                    .map_err(OpError::from)?,
            ),
            None => None,
        };
        let known: Vec<String> = match &target_project {
            Some(p) if kind == Kind::Markdown => self
                .store()
                .read(|tx| {
                    let mut stmt = tx.prepare("SELECT number FROM tasks WHERE project_id = ?1")?;
                    let n = stmt
                        .query_map([lookup::b(p.id)], |r| r.get::<_, i64>(0))?
                        .collect::<Result<Vec<_>, _>>()?;
                    Ok::<_, Failure>(n.into_iter().map(|n| format!("{}-{n}", p.key)).collect())
                })
                .map_err(OpError::from)?,
            _ => Vec::new(),
        };
        let known_keys = |k: &str| known.iter().any(|x| x == k);
        let options = ReadOptions {
            input,
            zone: &zone,
            now: self.now_ms(),
            max_items,
            known_keys: &known_keys,
        };
        let source = match kind {
            Kind::Trello => trello::read(
                &read_file(path.as_deref().unwrap_or(Path::new("")))?,
                &options,
            )?,
            Kind::Todoist => todoist::read(path.as_deref().unwrap_or(Path::new("")), &options)?,
            Kind::Github => github::read(
                &read_file(path.as_deref().unwrap_or(Path::new("")))?,
                &options,
            )?,
            Kind::Markdown => match (&path, &input.text) {
                (Some(p), _) => markdown::read_path(p, &options)?,
                (None, Some(text)) => markdown::read_text(text, "text", &options),
                (None, None) => Source::default(),
            },
        };
        if source.items() > max_items {
            return Err(messages::with(
                "import-too-many-items",
                &[("max", max_items.to_string())],
                |m| OpError::limit(m, max_items as u64),
            ));
        }

        // Where each project of the file goes.
        let targets: Vec<Into> = match &target_project {
            Some(p) if kind == Kind::Todoist && source.projects.len() > 1 => source
                .projects
                .iter()
                .map(|sp| Into::New {
                    name: sp.name.clone(),
                    key: String::new(),
                    parent: Some(p.key.clone()),
                })
                .collect(),
            Some(p) => source
                .projects
                .iter()
                .map(|_| Into::Existing(p.key.clone()))
                .collect(),
            None => source
                .projects
                .iter()
                .enumerate()
                .map(|(i, sp)| Into::New {
                    name: sp.name.clone(),
                    key: if i == 0 {
                        input.new_key.clone().unwrap_or_default()
                    } else {
                        String::new()
                    },
                    parent: None,
                })
                .collect(),
        };
        let plan = Plan {
            kind,
            targets,
            statuses: input.statuses.clone(),
            categories: input.categories.clone(),
            members: input.members && kind == Kind::Trello,
            keep_dates: input.keep_dates.unwrap_or(true),
        };

        let op = descriptor(op_id(kind))
            .ok_or_else(|| OpError::storage("an import operation is not in the catalog"))?;
        let value = serde_json::to_value(input)
            .map_err(|e| messages::storage("storage-json", &[("error", e.to_string())]))?;
        let shared = Arc::new((source, plan));
        let command = Arc::clone(&shared);
        let dry_run = input.dry_run;
        let f: CommandFn = Arc::new(move |w, _| {
            let (source, plan) = &*command;
            let written = if dry_run {
                w.preview(|w| write(w, source, plan))?
            } else {
                let mut done = write(w, source, plan)?;
                done.group = w.group_if_changed();
                done
            };
            to_json(&written)
        });
        let output = self.execute_command(ctx, op, f, value)?;
        let written: Written = serde_json::from_value(output)
            .map_err(|e| messages::storage("storage-json", &[("error", e.to_string())]))?;
        let (source, _) = &*shared;

        let backup = if input.write_back && !dry_run {
            markdown::write_back(source, &written.keys)?
        } else {
            None
        };
        Ok(ToolImportResult {
            dry_run,
            source: kind.as_str().to_owned(),
            projects: written.projects,
            new_projects: written.new_projects,
            counts: written.counts,
            statuses: written.statuses,
            items: written.items,
            problems: source.problems.clone(),
            group: written.group,
            backup: backup.map(|p| p.to_string_lossy().into_owned()),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_become_the_nearest_hue() {
        assert_eq!(nearest_hue("green"), Some(Hue::Green));
        assert_eq!(nearest_hue("green_dark"), Some(Hue::Green));
        assert_eq!(nearest_hue("sky"), Some(Hue::Teal));
        assert_eq!(nearest_hue("d73a4a"), Some(Hue::Red));
        assert_eq!(nearest_hue("#0075ca"), Some(Hue::Blue));
        assert_eq!(nearest_hue("a2eeef"), Some(Hue::Teal));
        assert_eq!(nearest_hue("7057ff"), Some(Hue::Purple));
        assert_eq!(nearest_hue("cfd3d7"), Some(Hue::Grey));
        assert_eq!(nearest_hue("fbca04"), Some(Hue::Yellow));
        assert_eq!(nearest_hue("zzz"), None);
        assert_eq!(nearest_hue(""), None);
    }

    #[test]
    fn titles_are_cleaned() {
        assert_eq!(clean_title("  a\tb\n c "), "a b c");
        assert_eq!(clean_title(&"x".repeat(600)).chars().count(), MAX_TITLE);
        assert_eq!(clean_text("a\r\nb\u{7}c\n\n"), "a\nbc");
    }
}
