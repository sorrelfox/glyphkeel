// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Todoist's backup: a `.zip` of one CSV file per project (Settings,
//! Backups), or one project's CSV file.
//!
//! The columns are Todoist's template: `TYPE` (`section`, `task` or
//! `note`), `CONTENT`, `DESCRIPTION`, `PRIORITY`, `INDENT`, `AUTHOR`,
//! `RESPONSIBLE`, `DATE`, `DATE_LANG`, `TIMEZONE` and more, matched by
//! name. A section starts a status (or a label); a task with a larger
//! `INDENT` than the one before is its subtask; a note is a comment of the
//! task before it. `PRIORITY` counts the other way round from the app's
//! names: 1 is the highest (the app's p1), 4 none. `@label` words of the
//! content are labels. A date that repeats (`every monday`) becomes a
//! repeat when the words are ones this program reads; other dates are
//! read as dates, and what can't be read stays in the description and is
//! reported.

use std::io::Read;
use std::path::Path;

use gk_api::OpError;
use gk_api::ops::common::{Category, Priority};
use gk_api::ops::csv_import::CsvEncoding;
use gk_api::ops::tool_import::SectionsAs;
use gk_core::{Day, fold};

use super::super::csv::{decode, decode_error, parse, parse_error};
use super::{
    Item, MAX_BYTES, MAX_DEPTH, ReadOptions, Source, SourceComment, SourceProject, SourceStatus,
    clean_title, read_file, warning,
};
use crate::messages;

/// The most files a backup may hold.
const MAX_FILES: usize = 1000;
/// The most all its files may hold, uncompressed.
const MAX_TOTAL: u64 = 256 << 20;
/// The most a file may expand when unpacked.
const MAX_RATIO: u64 = 200;

/// The name of the status added after the sections.
const DONE: &str = "Done";

/// Reads a backup or one project's file.
pub(crate) fn read(path: &Path, o: &ReadOptions<'_>) -> Result<Source, OpError> {
    let bytes = read_file(path)?;
    let mut source = Source::default();
    if bytes.starts_with(b"PK\x03\x04") || bytes.starts_with(b"PK\x05\x06") {
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|e| {
            messages::invalid_at("path", "import-bad-zip", &[("detail", e.to_string())])
        })?;
        if zip.len() > MAX_FILES {
            return Err(messages::invalid_at(
                "path",
                "import-zip-too-many",
                &[("max", MAX_FILES.to_string())],
            ));
        }
        let mut names: Vec<(usize, String)> = Vec::new();
        let mut total = 0u64;
        for i in 0..zip.len() {
            let entry = zip.by_index_raw(i).map_err(|e| {
                messages::invalid_at("path", "import-bad-zip", &[("detail", e.to_string())])
            })?;
            let name = entry.name().map(|n| n.into_owned()).unwrap_or_default();
            if entry.is_dir() || !name.to_ascii_lowercase().ends_with(".csv") {
                continue;
            }
            let size = entry.size();
            let packed = entry.compressed_size().max(1);
            total = total.saturating_add(size);
            if size > MAX_BYTES
                || total > MAX_TOTAL
                || (size > 1 << 20 && size / packed > MAX_RATIO)
            {
                return Err(messages::invalid_at(
                    "path",
                    "import-zip-too-large",
                    &[("max", (MAX_TOTAL >> 20).to_string())],
                ));
            }
            names.push((i, name));
        }
        names.sort_by(|a, b| a.1.cmp(&b.1));
        if names.is_empty() {
            return Err(messages::invalid_at(
                "path",
                "import-todoist-no-projects",
                &[],
            ));
        }
        for (i, name) in names {
            let mut entry = zip.by_index(i).map_err(|e| {
                messages::invalid_at("path", "import-bad-zip", &[("detail", e.to_string())])
            })?;
            let mut data = Vec::new();
            entry
                .by_ref()
                .take(MAX_BYTES + 1)
                .read_to_end(&mut data)
                .map_err(|e| {
                    messages::invalid_at("path", "import-bad-zip", &[("detail", e.to_string())])
                })?;
            if data.len() as u64 > MAX_BYTES {
                return Err(messages::invalid_at(
                    "path",
                    "import-zip-too-large",
                    &[("max", (MAX_TOTAL >> 20).to_string())],
                ));
            }
            let base = name.rsplit('/').next().unwrap_or(&name).to_owned();
            read_project(&data, &project_name(&base), o, &mut source)?;
        }
    } else {
        let base = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        read_project(&bytes, &project_name(&base), o, &mut source)?;
    }
    Ok(source)
}

/// A project's name from its file's: `Home [2203306141].csv` is "Home".
fn project_name(file: &str) -> String {
    let stem = file
        .strip_suffix(".csv")
        .or_else(|| file.strip_suffix(".CSV"))
        .unwrap_or(file);
    let stem = match stem.rfind(" [") {
        Some(i) if stem.ends_with(']') => &stem[..i],
        _ => stem,
    };
    let name = clean_title(stem);
    if name.is_empty() {
        "Todoist".to_owned()
    } else {
        name
    }
}

/// A priority of the file: 1 is the highest.
pub(crate) fn priority(text: &str) -> Option<Priority> {
    match text.trim() {
        "1" => Some(Priority::Urgent),
        "2" => Some(Priority::High),
        "3" => Some(Priority::Normal),
        "4" => Some(Priority::None),
        _ => None,
    }
}

/// The `@labels` of a task's content, and the content without them.
pub(crate) fn split_labels(content: &str) -> (String, Vec<String>) {
    let mut labels = Vec::new();
    let mut words = Vec::new();
    for word in content.split_whitespace() {
        match word.strip_prefix('@') {
            Some(l)
                if !l.is_empty()
                    && l.chars()
                        .all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '/')) =>
            {
                if !labels.iter().any(|x: &String| fold(x) == fold(l)) {
                    labels.push(l.to_owned());
                }
            }
            _ => words.push(word),
        }
    }
    (words.join(" "), labels)
}

/// A date of the file as a day, when it is one in numbers.
fn plain_day(text: &str) -> Option<Day> {
    let t = text.trim();
    t.get(..10)
        .and_then(|d| d.parse::<Day>().ok())
        .filter(|_| t.len() == 10 || t[10..].starts_with(['T', ' ']))
}

fn read_project(
    bytes: &[u8],
    name: &str,
    o: &ReadOptions<'_>,
    source: &mut Source,
) -> Result<(), OpError> {
    let decoded = decode::decode(bytes, Some(CsvEncoding::Utf8)).map_err(|e| decode_error(&e))?;
    let quote = parse::detect_quote(&decoded.text);
    let separator = parse::detect_separator(&decoded.text, quote);
    let records = parse::records(&decoded.text, separator, quote, o.max_items + 1)
        .map_err(|e| parse_error(&e))?;
    let headers: Vec<String> = records[0]
        .fields
        .iter()
        .map(|h| h.trim().to_ascii_uppercase())
        .collect();
    let col = |n: &str| headers.iter().position(|h| h == n);
    let (Some(kind), Some(content)) = (col("TYPE"), col("CONTENT")) else {
        return Err(messages::invalid_at("path", "import-todoist-columns", &[]));
    };
    let description = col("DESCRIPTION");
    let prio = col("PRIORITY");
    let indent = col("INDENT");
    let author = col("AUTHOR");
    let date = col("DATE");
    let sections_as = o.input.sections_as.unwrap_or_default();

    let mut project = SourceProject {
        name: name.to_owned(),
        ..SourceProject::default()
    };
    let mut section: Option<String> = None;
    // The last task at each depth, for nesting.
    let mut stack: Vec<(u32, usize)> = Vec::new();
    for r in &records[1..] {
        let get = |i: Option<usize>| i.and_then(|i| r.fields.get(i)).map_or("", |s| s.trim());
        let line = r.line.to_string();
        match get(Some(kind)).to_ascii_lowercase().as_str() {
            "section" => {
                let n = clean_title(get(Some(content)));
                if n.is_empty() {
                    continue;
                }
                if sections_as == SectionsAs::Statuses
                    && !project.statuses.iter().any(|s| fold(&s.name) == fold(&n))
                {
                    project.statuses.push(SourceStatus {
                        name: n.clone(),
                        category: Some(gk_api::ops::common::Category::Todo),
                        by_category: false,
                    });
                }
                section = Some(n);
                stack.clear();
            }
            "task" => {
                let (title, labels) = split_labels(get(Some(content)));
                let mut item = Item {
                    source: messages::ENGINE.text(
                        "import-source-line",
                        &[("file", name.to_owned()), ("line", line.clone())],
                    ),
                    title,
                    description: get(description).to_owned(),
                    labels,
                    priority: priority(get(prio)),
                    ..Item::default()
                };
                match (&section, sections_as) {
                    (Some(s), SectionsAs::Statuses) => item.status = Some(s.clone()),
                    (Some(s), SectionsAs::Labels) => {
                        if !item.labels.iter().any(|l| fold(l) == fold(s)) {
                            item.labels.push(s.clone());
                        }
                    }
                    (None, _) => {}
                }
                let d = get(date);
                if !d.is_empty() {
                    let lower = d.to_ascii_lowercase();
                    if lower.starts_with("every")
                        || lower.starts_with("daily")
                        || lower.starts_with("weekly")
                        || lower.starts_with("monthly")
                        || lower.starts_with("yearly")
                    {
                        // The words before a time of day (`every day at 9am`).
                        let rule = lower
                            .split(" at ")
                            .next()
                            .unwrap_or(&lower)
                            .trim()
                            .to_owned();
                        let today = o.zone.day_of(o.now);
                        if gk_core::recurrence::parse(&rule, today).is_ok() {
                            item.recurrence = Some(rule);
                        } else {
                            item.problems.push(warning(
                                "unread_recurrence",
                                "import-item-unread-recurrence",
                                &[("value", d.to_owned())],
                            ));
                            let note = messages::ENGINE
                                .text("import-original-repeat", &[("value", clean_title(d))]);
                            item.description = if item.description.is_empty() {
                                note
                            } else {
                                format!("{}\n\n{note}", item.description)
                            };
                        }
                    } else if let Some(day) = plain_day(d) {
                        item.due = Some(day);
                    } else {
                        item.due_text = Some(d.to_owned());
                    }
                }
                let depth: u32 = get(indent)
                    .parse::<u32>()
                    .unwrap_or(1)
                    .clamp(1, MAX_DEPTH + 1);
                while stack.last().is_some_and(|(d, _)| *d >= depth) {
                    stack.pop();
                }
                item.parent = stack.last().map(|(_, i)| *i);
                stack.push((depth, project.items.len()));
                project.items.push(item);
            }
            "note" => {
                let body = get(Some(content)).to_owned();
                match stack.last().map(|(_, i)| *i) {
                    Some(i) => {
                        if let Some(item) = project.items.get_mut(i)
                            && item.comments.len() < super::MAX_COMMENTS
                        {
                            let who = get(author);
                            // `Name (12345)`: the name without the account's number.
                            let who = who.split(" (").next().unwrap_or(who).trim();
                            item.comments.push(SourceComment {
                                author: (!who.is_empty()).then(|| who.to_owned()),
                                at: None,
                                body,
                            });
                        }
                    }
                    None => source.problems.push(warning(
                        "note_without_task",
                        "import-todoist-note-without-task",
                        &[("file", name.to_owned()), ("line", line)],
                    )),
                }
            }
            _ => {}
        }
    }
    if sections_as == SectionsAs::Statuses {
        project.statuses.push(SourceStatus {
            name: DONE.to_owned(),
            category: Some(Category::Done),
            by_category: true,
        });
    }
    source.projects.push(project);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn priorities_count_down_from_the_highest() {
        assert_eq!(priority("1"), Some(Priority::Urgent));
        assert_eq!(priority("2"), Some(Priority::High));
        assert_eq!(priority("3"), Some(Priority::Normal));
        assert_eq!(priority("4"), Some(Priority::None));
        assert_eq!(priority("5"), None);
        assert_eq!(priority(""), None);
    }

    #[test]
    fn labels_are_taken_out_of_the_content() {
        let (title, labels) = split_labels("Call the plumber @home @calls today");
        assert_eq!(title, "Call the plumber today");
        assert_eq!(labels, ["home", "calls"]);
        let (title, labels) = split_labels("Email a@b.example");
        assert_eq!(title, "Email a@b.example");
        assert!(labels.is_empty());
    }

    #[test]
    fn project_names_lose_their_number() {
        assert_eq!(project_name("Home [2203306141].csv"), "Home");
        assert_eq!(project_name("Work.csv"), "Work");
        assert_eq!(project_name(".csv"), "Todoist");
    }
}
