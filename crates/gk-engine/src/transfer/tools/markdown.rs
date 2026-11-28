// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Markdown notes as tasks: a `.md` file, a folder of them, or pasted text.
//!
//! - `- [ ] text` is an open task and `- [x] text` a closed one; in a note
//!   without checkboxes every list item is a task (an outline);
//! - an item inside another is its subtask;
//! - a heading becomes a label (or a status, or nothing) of the items
//!   under it;
//! - `#tag` words are labels;
//! - `due 2026-12-01` (or `due: tomorrow`, read by the engine's date
//!   parser) is the due date, as are the emoji of Obsidian's Tasks plugin:
//!   📅 due, 🛫 start, ⏳ scheduled, ✅ done, ➕ created, 🔁 repeat, and its
//!   priorities 🔺 ⏫ 🔼 🔽 ⏬;
//! - `!!!`, `!!`, `!` or `(A)` to `(D)` are priorities when the person
//!   chooses that convention;
//! - lines under an item that are no items of their own are its
//!   description.
//!
//! Code blocks are left alone. An item whose text starts with the key of
//! a task of the project was written back by an earlier import and is
//! skipped.

use std::path::{Path, PathBuf};

use gk_api::OpError;
use gk_api::ops::common::{Category, Priority};
use gk_api::ops::tool_import::{HeadingsAs, PriorityMarks};
use gk_core::{Day, fold};

use super::{
    Item, MAX_DEPTH, ReadOptions, Skip, Source, SourceProject, SourceStatus, clean_title,
    read_file, utf8,
};
use crate::messages;

/// The most files a folder may hold.
const MAX_FILES: usize = 1000;
/// The deepest folder read.
const MAX_FOLDER_DEPTH: usize = 8;

/// One list item of a line: its indent, its checkbox (`Some(true)`:
/// checked) and its text.
fn list_item(line: &str) -> Option<(usize, Option<bool>, &str)> {
    let indent: usize = line
        .chars()
        .take_while(|c| matches!(c, ' ' | '\t'))
        .map(|c| if c == '\t' { 4 } else { 1 })
        .sum();
    let rest = line.trim_start_matches([' ', '\t']);
    let after = if let Some(r) = rest
        .strip_prefix("- ")
        .or_else(|| rest.strip_prefix("* "))
        .or_else(|| rest.strip_prefix("+ "))
    {
        r
    } else {
        let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
        if digits == 0 || digits > 9 {
            return None;
        }
        let r = &rest[digits..];
        r.strip_prefix(". ").or_else(|| r.strip_prefix(") "))?
    };
    let after = after.trim_start();
    for (mark, checked) in [
        ("[ ]", false),
        ("[x]", true),
        ("[X]", true),
        ("[-]", true),
        ("[/]", false),
    ] {
        if let Some(t) = after.strip_prefix(mark)
            && (t.is_empty() || t.starts_with([' ', '\t']))
        {
            return Some((indent, Some(checked), t.trim()));
        }
    }
    Some((indent, None, after.trim()))
}

/// A heading's text.
fn heading(line: &str) -> Option<&str> {
    let t = line.trim_start();
    let hashes = t.bytes().take_while(|b| *b == b'#').count();
    if !(1..=6).contains(&hashes) {
        return None;
    }
    let rest = &t[hashes..];
    if !(rest.is_empty() || rest.starts_with([' ', '\t'])) {
        return None;
    }
    Some(rest.trim().trim_end_matches('#').trim())
}

/// What an item's text holds besides its title.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Parsed {
    pub(crate) title: String,
    pub(crate) labels: Vec<String>,
    pub(crate) due: Option<Day>,
    pub(crate) due_text: Option<String>,
    pub(crate) start: Option<Day>,
    pub(crate) done: Option<Day>,
    pub(crate) created: Option<Day>,
    pub(crate) priority: Option<Priority>,
    pub(crate) recurrence: Option<String>,
}

const EMOJI: [&str; 11] = [
    "📅", "🛫", "⏳", "✅", "➕", "🔁", "🔺", "⏫", "🔼", "🔽", "⏬",
];

/// Reads an item's text.
pub(crate) fn parse_text(text: &str, marks: PriorityMarks) -> Parsed {
    let mut p = Parsed::default();
    // Split on spaces, keeping the Tasks plugin's emoji as words of their own.
    let mut spaced = text.to_owned();
    for e in EMOJI {
        spaced = spaced.replace(e, &format!(" {e} "));
    }
    let words: Vec<&str> = spaced.split_whitespace().collect();
    let mut kept: Vec<&str> = Vec::new();
    let mut i = 0;
    let day = |w: Option<&&str>| w.and_then(|w| w.parse::<Day>().ok());
    if marks == PriorityMarks::Letters
        && let Some(first) = words.first()
        && let Some(prio) = match *first {
            "(A)" => Some(Priority::Urgent),
            "(B)" => Some(Priority::High),
            "(C)" => Some(Priority::Normal),
            "(D)" | "(E)" | "(F)" => Some(Priority::Low),
            _ => None,
        }
    {
        p.priority = Some(prio);
        i = 1;
    }
    while i < words.len() {
        let w = words[i];
        let next = words.get(i + 1);
        match w {
            "📅" | "🛫" | "⏳" | "✅" | "➕" if day(next).is_some() => {
                let d = day(next);
                match w {
                    "📅" => p.due = d,
                    "🛫" => p.start = d,
                    "⏳" => p.start = p.start.or(d),
                    "✅" => p.done = d,
                    _ => p.created = d,
                }
                i += 2;
                continue;
            }
            "🔁" => {
                let mut rule = Vec::new();
                i += 1;
                while i < words.len() && !EMOJI.contains(&words[i]) {
                    rule.push(words[i]);
                    i += 1;
                }
                if !rule.is_empty() {
                    p.recurrence = Some(rule.join(" "));
                }
                continue;
            }
            "🔺" => p.priority = Some(Priority::Urgent),
            "⏫" => p.priority = Some(Priority::High),
            "🔼" => p.priority = Some(Priority::Normal),
            "🔽" | "⏬" => p.priority = Some(Priority::Low),
            "!!!" | "!!" | "!" if marks == PriorityMarks::Bangs => {
                p.priority = Some(match w {
                    "!!!" => Priority::Urgent,
                    "!!" => Priority::High,
                    _ => Priority::Normal,
                });
            }
            _ if fold(w) == "due" || fold(w) == "due:" || fold(w).starts_with("due:") => {
                let inline = w.split_once(':').map(|(_, v)| v).filter(|v| !v.is_empty());
                let value = inline.or_else(|| next.copied());
                if let Some(v) = value {
                    match v.parse::<Day>() {
                        Ok(d) => p.due = Some(d),
                        Err(_) => p.due_text = Some(v.to_owned()),
                    }
                    i += if inline.is_some() { 1 } else { 2 };
                    continue;
                }
                kept.push(w);
            }
            _ if w.len() > 1
                && w.starts_with('#')
                && w[1..].starts_with(char::is_alphabetic)
                && w[1..]
                    .chars()
                    .all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '/')) =>
            {
                let l = &w[1..];
                if !p.labels.iter().any(|x| fold(x) == fold(l)) {
                    p.labels.push(l.to_owned());
                }
            }
            _ if EMOJI.contains(&w) => {}
            _ => kept.push(w),
        }
        i += 1;
    }
    p.title = clean_title(&kept.join(" "));
    p
}

/// The moment of the start of a day, in UTC; the dates the plugin writes
/// have no time.
fn noon(d: Day) -> i64 {
    d.days_since_epoch() * 86_400_000 + 12 * 3_600_000
}

/// Reads one note into `project`.
fn read_note(
    text: &str,
    file: usize,
    name: &str,
    o: &ReadOptions<'_>,
    project: &mut SourceProject,
) {
    let marks = o.input.priorities.unwrap_or_default();
    let headings_as = o.input.headings_as.unwrap_or_default();
    let lines: Vec<&str> = text.lines().collect();
    let mut fence: Option<&str> = None;
    let has_boxes = lines
        .iter()
        .any(|l| matches!(list_item(l), Some((_, Some(_), _))));
    let mut current_heading: Option<String> = None;
    // The open items: their indent and index.
    let mut stack: Vec<(usize, usize)> = Vec::new();
    for (n, line) in lines.iter().enumerate() {
        let trimmed = line.trim_start();
        if let Some(f) = fence {
            if trimmed.starts_with(f) {
                fence = None;
            }
            if let Some((_, idx)) = stack.last() {
                add_line(&mut project.items[*idx], line, stack_indent(&stack));
            }
            continue;
        }
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fence = Some(if trimmed.starts_with("```") {
                "```"
            } else {
                "~~~"
            });
            if let Some((_, idx)) = stack.last() {
                add_line(&mut project.items[*idx], line, stack_indent(&stack));
            }
            continue;
        }
        if let Some(h) = heading(line) {
            let h = clean_title(h);
            current_heading = (!h.is_empty()).then_some(h.clone());
            if headings_as == HeadingsAs::Statuses
                && !h.is_empty()
                && !project.statuses.iter().any(|s| fold(&s.name) == fold(&h))
            {
                project.statuses.push(SourceStatus {
                    name: h,
                    category: None,
                    by_category: false,
                });
            }
            stack.clear();
            continue;
        }
        let item = list_item(line);
        let is_task = match item {
            Some((_, Some(_), _)) => true,
            Some((_, None, _)) => !has_boxes,
            None => false,
        };
        if let (true, Some((indent, checked, body))) = (is_task, item) {
            while stack.last().is_some_and(|(i, _)| *i >= indent) {
                stack.pop();
            }
            let parsed = parse_text(body, marks);
            let mut it = Item {
                source: messages::ENGINE.text(
                    "import-source-line",
                    &[("file", name.to_owned()), ("line", (n + 1).to_string())],
                ),
                title: parsed.title.clone(),
                labels: parsed.labels,
                due: parsed.due,
                due_text: parsed.due_text,
                start: parsed.start,
                priority: parsed.priority,
                recurrence: parsed.recurrence,
                closed: checked == Some(true) || parsed.done.is_some(),
                closed_at: parsed.done.map(noon),
                created: parsed.created.map(noon),
                line: Some((file, n)),
                ..Item::default()
            };
            if let (Some(s), Some(d)) = (it.start, it.due)
                && s > d
            {
                it.start = None;
            }
            if let Some(key) = parsed.title.split_whitespace().next()
                && (o.known_keys)(key.trim_end_matches(':'))
            {
                it.skip = Some(Skip::AlreadyImported);
            }
            if let Some(h) = &current_heading {
                match headings_as {
                    HeadingsAs::Labels => {
                        if !it.labels.iter().any(|l| fold(l) == fold(h)) {
                            it.labels.push(h.clone());
                        }
                    }
                    HeadingsAs::Statuses => it.status = Some(h.clone()),
                    HeadingsAs::Nothing => {}
                }
            }
            if it.closed && it.status.is_some() {
                // A checked item is done, whatever its heading's status.
                it.status = None;
            }
            let depth = stack.len() as u32;
            if depth > MAX_DEPTH {
                while stack.len() as u32 > MAX_DEPTH {
                    stack.pop();
                }
            }
            it.parent = stack.last().map(|(_, i)| *i);
            stack.push((indent, project.items.len()));
            project.items.push(it);
            continue;
        }
        // Other lines indented under an item are its description.
        let indent: usize = line
            .chars()
            .take_while(|c| matches!(c, ' ' | '\t'))
            .map(|c| if c == '\t' { 4 } else { 1 })
            .sum();
        if line.trim().is_empty() {
            if let Some((_, idx)) = stack.last() {
                let d = &mut project.items[*idx].description;
                if !d.is_empty() {
                    d.push('\n');
                }
            }
            continue;
        }
        while stack.last().is_some_and(|(i, _)| *i >= indent) {
            stack.pop();
        }
        if let Some((_, idx)) = stack.last() {
            add_line(&mut project.items[*idx], line, stack_indent(&stack));
        }
    }
    if headings_as == HeadingsAs::Statuses
        && !project.statuses.is_empty()
        && !project
            .statuses
            .iter()
            .any(|s| s.category == Some(Category::Done))
    {
        project.statuses.push(SourceStatus {
            name: "Done".to_owned(),
            category: Some(Category::Done),
            by_category: true,
        });
    }
}

/// The indent of the innermost open item, plus the width of its marker.
fn stack_indent(stack: &[(usize, usize)]) -> usize {
    stack.last().map_or(0, |(i, _)| i + 2)
}

/// Adds a line of the note to an item's description, without the indent
/// the item's nesting gave it.
fn add_line(item: &mut Item, line: &str, indent: usize) {
    let mut cut = 0;
    let mut width = 0;
    for (i, c) in line.char_indices() {
        if width >= indent || !matches!(c, ' ' | '\t') {
            cut = i;
            break;
        }
        width += if c == '\t' { 4 } else { 1 };
        cut = i + c.len_utf8();
    }
    let text = &line[cut..];
    if !item.description.is_empty() && !item.description.ends_with('\n') {
        item.description.push('\n');
    }
    item.description.push_str(text);
}

/// Reads pasted text.
pub(crate) fn read_text(text: &str, name: &str, o: &ReadOptions<'_>) -> Source {
    let mut project = SourceProject {
        name: text
            .lines()
            .find_map(heading)
            .map(clean_title)
            .filter(|h| !h.is_empty())
            .unwrap_or_else(|| messages::ENGINE.text("import-markdown-project", &[])),
        ..SourceProject::default()
    };
    read_note(text, 0, name, o, &mut project);
    Source {
        projects: vec![project],
        problems: Vec::new(),
        files: Vec::new(),
    }
}

/// The `.md` files of a folder and its folders, in order; links are not
/// followed.
fn markdown_files(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) -> Result<(), OpError> {
    if depth > MAX_FOLDER_DEPTH {
        return Ok(());
    }
    let unreadable = |e: std::io::Error| {
        messages::invalid_at("path", "import-unreadable", &[("detail", e.to_string())])
    };
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .map_err(unreadable)?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .collect();
    entries.sort();
    for p in entries {
        let Ok(meta) = std::fs::symlink_metadata(&p) else {
            continue;
        };
        let hidden = p
            .file_name()
            .is_some_and(|n| n.to_string_lossy().starts_with('.'));
        if hidden || meta.file_type().is_symlink() {
            continue;
        }
        if meta.is_dir() {
            markdown_files(&p, depth + 1, out)?;
        } else if meta.is_file()
            && p.extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("md") || e.eq_ignore_ascii_case("markdown"))
        {
            out.push(p);
            if out.len() > MAX_FILES {
                return Err(messages::invalid_at(
                    "path",
                    "import-markdown-too-many-files",
                    &[("max", MAX_FILES.to_string())],
                ));
            }
        }
    }
    Ok(())
}

/// Reads a file or a folder of notes.
pub(crate) fn read_path(path: &Path, o: &ReadOptions<'_>) -> Result<Source, OpError> {
    let meta = std::fs::symlink_metadata(path).map_err(|e| {
        messages::invalid_at("path", "import-unreadable", &[("detail", e.to_string())])
    })?;
    let files = if meta.is_dir() {
        let mut files = Vec::new();
        markdown_files(path, 0, &mut files)?;
        files
    } else {
        vec![path.to_path_buf()]
    };
    let name_of = |p: &Path| {
        p.file_stem()
            .map(|s| clean_title(&s.to_string_lossy()))
            .unwrap_or_default()
    };
    let mut project = SourceProject {
        name: name_of(path),
        ..SourceProject::default()
    };
    let mut total = 0u64;
    for (i, f) in files.iter().enumerate() {
        let text = utf8(read_file(f)?)?;
        total += text.len() as u64;
        if total > super::MAX_BYTES {
            return Err(messages::invalid_at(
                "path",
                "import-too-large",
                &[("max", (super::MAX_BYTES >> 20).to_string())],
            ));
        }
        let shown = f
            .strip_prefix(path)
            .ok()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new(f.file_name().unwrap_or_default()))
            .to_string_lossy()
            .into_owned();
        read_note(&text, i, &shown, o, &mut project);
    }
    Ok(Source {
        projects: vec![project],
        problems: Vec::new(),
        files,
    })
}

/// Puts each new task's key at the start of its item in the files it came
/// from, keeping a copy of each changed file as it was (`<name>.bak`).
/// Returns the first copy.
pub(crate) fn write_back(
    source: &Source,
    keys: &[Vec<Option<String>>],
) -> Result<Option<PathBuf>, OpError> {
    let failed = |e: std::io::Error| {
        messages::storage("import-write-back-failed", &[("detail", e.to_string())])
    };
    let mut first = None;
    for (fi, file) in source.files.iter().enumerate() {
        let mut changes: Vec<(usize, &str)> = Vec::new();
        for (project, project_keys) in source.projects.iter().zip(keys) {
            for (item, key) in project.items.iter().zip(project_keys) {
                if let (Some((f, line)), Some(key), None) = (item.line, key, item.skip)
                    && f == fi
                {
                    changes.push((line, key.as_str()));
                }
            }
        }
        if changes.is_empty() {
            continue;
        }
        let text = utf8(read_file(file)?)?;
        let ending = if text.contains("\r\n") { "\r\n" } else { "\n" };
        let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
        for (n, key) in changes {
            let Some(line) = lines.get_mut(n) else {
                continue;
            };
            if let Some(at) = text_start(line) {
                line.insert_str(at, &format!("{key} "));
            }
        }
        let mut backup = file.with_extension(format!(
            "{}.bak",
            file.extension()
                .map(|e| e.to_string_lossy().into_owned())
                .unwrap_or_default()
        ));
        let mut n = 2;
        while backup.exists() {
            backup = file.with_extension(format!("bak{n}"));
            n += 1;
        }
        std::fs::copy(file, &backup).map_err(failed)?;
        let mut out = lines.join(ending);
        if text.ends_with('\n') {
            out.push_str(ending);
        }
        let tmp = file.with_extension("glyphkeel-tmp");
        std::fs::write(&tmp, out).map_err(failed)?;
        std::fs::rename(&tmp, file).map_err(failed)?;
        first.get_or_insert(backup);
    }
    Ok(first)
}

/// Where an item's text starts on its line: after the marker and the
/// checkbox.
fn text_start(line: &str) -> Option<usize> {
    let (_, _, body) = list_item(line)?;
    let offset = body.as_ptr() as usize - line.as_ptr() as usize;
    Some(offset)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_items_and_checkboxes() {
        assert_eq!(
            list_item("- [ ] Buy milk"),
            Some((0, Some(false), "Buy milk"))
        );
        assert_eq!(list_item("  * [x] Done"), Some((2, Some(true), "Done")));
        assert_eq!(list_item("\t1. First"), Some((4, None, "First")));
        assert_eq!(list_item("- [link](x)"), Some((0, None, "[link](x)")));
        assert_eq!(list_item("Plain text"), None);
        assert_eq!(list_item("-not a list"), None);
        assert_eq!(heading("## Errands ##"), Some("Errands"));
        assert_eq!(heading("#tag"), None);
    }

    /// Text, marks, then the title, labels, due date and priority read.
    type Case<'a> = (
        &'a str,
        PriorityMarks,
        &'a str,
        &'a [&'a str],
        Option<&'a str>,
        Option<Priority>,
    );

    #[test]
    fn item_text_cases() {
        let cases: &[Case<'_>] = &[
            (
                "Call the bank #money",
                PriorityMarks::None,
                "Call the bank",
                &["money"],
                None,
                None,
            ),
            (
                "Pay rent due 2026-12-01",
                PriorityMarks::None,
                "Pay rent",
                &[],
                Some("2026-12-01"),
                None,
            ),
            (
                "Pay rent due:2026-12-01",
                PriorityMarks::None,
                "Pay rent",
                &[],
                Some("2026-12-01"),
                None,
            ),
            (
                "Renew passport 📅 2027-01-15 ⏫",
                PriorityMarks::None,
                "Renew passport",
                &[],
                Some("2027-01-15"),
                Some(Priority::High),
            ),
            (
                "Fix the tap !! #home",
                PriorityMarks::Bangs,
                "Fix the tap",
                &["home"],
                None,
                Some(Priority::High),
            ),
            (
                "Fix the tap !!",
                PriorityMarks::None,
                "Fix the tap !!",
                &[],
                None,
                None,
            ),
            (
                "(A) Send the invoice",
                PriorityMarks::Letters,
                "Send the invoice",
                &[],
                None,
                Some(Priority::Urgent),
            ),
            (
                "Issue #12 is open",
                PriorityMarks::None,
                "Issue #12 is open",
                &[],
                None,
                None,
            ),
        ];
        for (text, marks, title, labels, due, prio) in cases {
            let p = parse_text(text, *marks);
            assert_eq!(p.title, *title, "{text}");
            assert_eq!(p.labels, *labels, "{text}");
            assert_eq!(p.due.map(|d| d.to_string()).as_deref(), *due, "{text}");
            assert_eq!(p.priority, *prio, "{text}");
        }
        let p = parse_text(
            "Water the plants 🔁 every week 🛫 2026-11-01 ✅ 2026-11-20",
            PriorityMarks::None,
        );
        assert_eq!(p.title, "Water the plants");
        assert_eq!(p.recurrence.as_deref(), Some("every week"));
        assert_eq!(
            p.start.map(|d| d.to_string()).as_deref(),
            Some("2026-11-01")
        );
        assert_eq!(p.done.map(|d| d.to_string()).as_deref(), Some("2026-11-20"));
        let p = parse_text("Book tickets due tomorrow", PriorityMarks::None);
        assert_eq!(p.title, "Book tickets");
        assert_eq!(p.due_text.as_deref(), Some("tomorrow"));
    }

    #[test]
    fn the_key_goes_after_the_checkbox() {
        let line = "  - [ ] Buy milk";
        let at = text_start(line).unwrap();
        assert_eq!(&line[at..], "Buy milk");
    }
}
