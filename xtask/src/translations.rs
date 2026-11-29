// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! The translations against English, as part of `cargo xtask check-text`.
//! Every folder of message files (`ui/src/i18n/en/`, `crates/*/i18n/en/`)
//! may have translations beside it, one folder per language (`ru/`).
//!
//! These fail the check, because they are mistakes in a translation:
//!
//! - a message ID English doesn't have, a message twice, or a file English
//!   doesn't have;
//! - other placeables (`{ $name }`) or message references than English's;
//! - other words in backquotes (commands, options, query syntax);
//! - a selection without exactly one default variant (`*[…]`);
//! - a line that isn't Fluent, or braces that don't close.
//!
//! A message English has and a translation lacks is a warning: the program
//! shows the English message in its place, and new English text arrives
//! before its translations. `--strict-translations` makes it a failure too,
//! for a translator's own run. `ops.ftl` is generated in English from the
//! operation catalog; its translations are kept by hand, by message ID, and
//! these warnings are what tells when the catalog has moved on.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

/// The folders that hold English message files, under the root.
fn english_dirs(root: &Path) -> Result<Vec<PathBuf>> {
    let mut dirs = vec![root.join("ui/src/i18n/en")];
    let crates = root.join("crates");
    let mut names: Vec<PathBuf> = fs::read_dir(&crates)
        .with_context(|| format!("cannot read {}", crates.display()))?
        .filter_map(|e| e.ok().map(|e| e.path().join("i18n/en")))
        .filter(|p| p.is_dir())
        .collect();
    names.sort();
    dirs.extend(names);
    Ok(dirs)
}

/// The `.ftl` files in `dir`, by file name.
fn ftl_files(dir: &Path) -> Result<BTreeMap<String, PathBuf>> {
    let mut out = BTreeMap::new();
    for entry in fs::read_dir(dir).with_context(|| format!("cannot read {}", dir.display()))? {
        let path = entry?.path();
        if path.extension().is_some_and(|e| e == "ftl") {
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default()
                .to_owned();
            out.insert(name, path);
        }
    }
    Ok(out)
}

/// Whether `line` goes on with the message before it: an indented line,
/// or one that starts with the `}` closing a placeable (Fluent allows it
/// at the start of a line).
fn continues(line: &str) -> bool {
    line.starts_with(' ') || line.starts_with('}')
}

/// The ID of the message `line` starts, if it starts one.
fn entry_id(line: &str) -> Option<&str> {
    if line.starts_with(['#', '\t']) || continues(line) {
        return None;
    }
    let (id, _) = line.split_once('=')?;
    let id = id.trim();
    let is_id = !id.is_empty()
        && id
            .trim_start_matches('-')
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    is_id.then_some(id)
}

/// The messages of a file in order: ID and the text of its pattern (its
/// first line and the lines that continue it). A blank line inside a
/// message doesn't end it; a comment does.
pub(crate) fn messages(source: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut open = false;
    for line in source.lines() {
        if let Some(id) = entry_id(line) {
            let value = line.split_once('=').map(|(_, v)| v).unwrap_or_default();
            out.push((id.to_owned(), value.to_owned()));
            open = true;
            continue;
        }
        if line.trim().is_empty() {
            continue;
        }
        match out.last_mut() {
            Some((_, text)) if open && continues(line) => {
                text.push('\n');
                text.push_str(line);
            }
            _ => open = false,
        }
    }
    out
}

/// The variables a pattern names (`$count`).
fn placeables(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut rest = text;
    while let Some(i) = rest.find('$') {
        let name: String = rest[i + 1..]
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
            .collect();
        if !name.is_empty() {
            out.insert(name);
        }
        rest = &rest[i + 1..];
    }
    out
}

/// The other messages and terms a pattern names (`{ board-hidden }`).
fn references(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut rest = text;
    while let Some(i) = rest.find('{') {
        rest = &rest[i + 1..];
        let inner = rest.split('}').next().unwrap_or_default().trim();
        let is_ref = inner.starts_with(|c: char| c.is_ascii_lowercase() || c == '-')
            && inner
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if is_ref {
            out.insert(inner.to_owned());
        }
    }
    out
}

/// The words in backquotes, in order.
fn backquoted(text: &str) -> Vec<String> {
    let mut words: Vec<String> = text
        .split('`')
        .skip(1)
        .step_by(2)
        .map(str::to_owned)
        .collect();
    // An unpaired backquote leaves the last piece open: not a word.
    if text.matches('`').count() % 2 == 1 {
        words.pop();
    }
    words.sort();
    words
}

/// What a translation of a file has against English.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Differences {
    /// Mistakes: they fail the check.
    pub(crate) wrong: Vec<String>,
    /// English messages the translation lacks: warnings, unless strict.
    pub(crate) missing: Vec<String>,
}

/// Whether a pattern's braces close, outside string literals (`{ "{" }`).
fn braces_close(text: &str) -> bool {
    let mut depth = 0i32;
    let mut quoted = false;
    let mut escaped = false;
    for c in text.chars() {
        if quoted {
            match c {
                _ if escaped => escaped = false,
                '\\' => escaped = true,
                '"' => quoted = false,
                _ => {}
            }
            continue;
        }
        match c {
            '"' if depth > 0 => quoted = true,
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth < 0 {
                    return false;
                }
            }
            _ => {}
        }
    }
    depth == 0 && !quoted
}

/// The lines of `source` that are no part of a message, a comment or a
/// blank line: Fluent would drop them, and the message with them.
fn stray_lines(source: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    let mut open = false;
    for (i, line) in source.lines().enumerate() {
        if entry_id(line).is_some() {
            open = true;
        } else if line.starts_with('#') {
            open = false;
        } else if !line.trim().is_empty() && !(open && continues(line)) {
            out.push((i + 1, line.trim().to_owned()));
        }
    }
    out
}

/// How translation `translated` of English file `english` differs from it.
pub(crate) fn compare(english: &str, translated: &str) -> Differences {
    let mut found = Differences::default();
    let wrong = &mut found.wrong;
    let source: BTreeMap<String, String> = messages(english).into_iter().collect();
    for (line, text) in stray_lines(translated) {
        wrong.push(format!("line {line}: not Fluent: {text}"));
    }
    let mut seen = BTreeSet::new();
    for (id, text) in &messages(translated) {
        if !seen.insert(id.clone()) {
            wrong.push(format!("{id}: twice"));
        }
        let Some(en) = source.get(id) else {
            wrong.push(format!("{id}: not in English"));
            continue;
        };
        if !braces_close(text) {
            wrong.push(format!("{id}: braces that don't close"));
        }
        if placeables(en) != placeables(text) {
            wrong.push(format!(
                "{id}: placeables {:?}, English has {:?}",
                placeables(text),
                placeables(en)
            ));
        }
        if references(en) != references(text) {
            wrong.push(format!("{id}: names other messages than English"));
        }
        if backquoted(en) != backquoted(text) {
            wrong.push(format!("{id}: words in backquotes differ from English"));
        }
        if text.matches("->").count() != text.matches("*[").count() {
            wrong.push(format!(
                "{id}: a selection without exactly one default variant"
            ));
        }
    }
    found.missing = source
        .keys()
        .filter(|id| !seen.contains(*id))
        .cloned()
        .collect();
    found
}

/// The check; `true` when no translation has a mistake, and with `strict`
/// none lacks a message either.
pub(crate) fn run(root: &Path, strict: bool) -> Result<bool> {
    let mut wrong = Vec::new();
    let mut missing = Vec::new();
    let mut checked = 0usize;
    let shown = |p: &Path| {
        p.strip_prefix(root)
            .unwrap_or(p)
            .to_string_lossy()
            .replace('\\', "/")
    };
    for en_dir in english_dirs(root)? {
        let Some(parent) = en_dir.parent() else {
            continue;
        };
        let english = ftl_files(&en_dir)?;
        let mut languages: Vec<PathBuf> = fs::read_dir(parent)?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.is_dir() && p != &en_dir)
            .collect();
        languages.sort();
        for lang_dir in languages {
            let theirs = ftl_files(&lang_dir)?;
            for name in theirs.keys() {
                if !english.contains_key(name) {
                    wrong.push(format!(
                        "{}: no English file of that name",
                        shown(&lang_dir.join(name))
                    ));
                }
            }
            for (name, en_path) in &english {
                let en = fs::read_to_string(en_path)?;
                let Some(path) = theirs.get(name) else {
                    let path = shown(&lang_dir.join(name));
                    missing.extend(
                        messages(&en)
                            .into_iter()
                            .map(|(id, _)| format!("{path}: {id}")),
                    );
                    continue;
                };
                let text = fs::read_to_string(path)?;
                checked += 1;
                let found = compare(&en, &text);
                wrong.extend(found.wrong.iter().map(|w| format!("{}: {w}", shown(path))));
                missing.extend(
                    found
                        .missing
                        .iter()
                        .map(|id| format!("{}: {id}", shown(path))),
                );
            }
        }
    }
    for line in &missing {
        eprintln!("{line}: missing");
    }
    for line in &wrong {
        eprintln!("{line}");
    }
    if !missing.is_empty() {
        eprintln!(
            "check-text: {} English message(s) not translated yet ({}); the program shows them in English",
            missing.len(),
            if strict {
                "an error with --strict-translations"
            } else {
                "a warning"
            }
        );
    }
    if wrong.is_empty() {
        eprintln!("check-text: {checked} translated message file(s) agree with English");
    } else {
        eprintln!(
            "check-text: {} mistake(s) in translations; see docs/translating.md",
            wrong.len()
        );
    }
    Ok(wrong.is_empty() && !(strict && !missing.is_empty()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EN: &str = "# A comment\n\
hello = Hello, { $name }!\n\
tasks =\n    { $count ->\n        [one] { $count } task\n       *[other] { $count } tasks\n    }\n\
help = Use `--json` for { board-hidden }.\n";

    const RU: &str = "hello = Привет, { $name }!\n\
tasks =\n    { $count ->\n        [one] { $count } задача\n        [few] { $count } задачи\n        [many] { $count } задач\n       *[other] { $count } задачи\n    }\n\
help = Добавьте `--json` для { board-hidden }.\n";

    #[test]
    fn a_matching_translation_passes() {
        assert_eq!(compare(EN, RU), Differences::default());
    }

    #[test]
    fn a_missing_message_is_not_a_mistake() {
        let found = compare(EN, "hello = Привет, { $name }!\n");
        assert_eq!(found.wrong, Vec::<String>::new());
        assert_eq!(found.missing, ["help", "tasks"]);
    }

    #[test]
    fn extras_changed_placeables_and_defaults_are_mistakes() {
        let ru = "hello = Привет, { $who }!\n\
tasks = { $count ->\n    [one] { $count } задача\n    [many] { $count } задач\n}\n\
help = Добавьте `--json` для { board-hidden }.\n\
extra = Лишнее\n";
        let found = compare(EN, ru);
        assert!(
            found
                .wrong
                .iter()
                .any(|p| p.starts_with("hello: placeables")),
            "{found:?}"
        );
        assert!(
            found
                .wrong
                .contains(&"tasks: a selection without exactly one default variant".to_owned())
        );
        assert!(found.wrong.contains(&"extra: not in English".to_owned()));
        assert!(found.missing.is_empty());
    }

    #[test]
    fn backquoted_words_and_references_must_stay() {
        let ru = "hello = Привет, { $name }!\n\
tasks = { $count ->\n   *[other] { $count } задачи\n}\n\
help = Добавьте `--джейсон`.\n";
        let found = compare(EN, ru);
        assert!(
            found
                .wrong
                .contains(&"help: words in backquotes differ from English".to_owned())
        );
        assert!(
            found
                .wrong
                .contains(&"help: names other messages than English".to_owned())
        );
    }

    #[test]
    fn syntax_errors_are_mistakes() {
        let ru = "hello = Привет, { $name !\n\
tasks = { $count ->\n   *[other] { $count } задачи\n}\n\
help Добавьте `--json` для { board-hidden }.\n";
        let found = compare(EN, ru);
        assert!(
            found
                .wrong
                .contains(&"hello: braces that don't close".to_owned()),
            "{found:?}"
        );
        assert!(
            found
                .wrong
                .iter()
                .any(|w| w.starts_with("line 5: not Fluent")),
            "{found:?}"
        );
        // A literal brace is no syntax error.
        assert!(braces_close(" Use { \"{\" } here"));
    }

    #[test]
    fn continuation_lines_belong_to_their_message() {
        let m = messages("a = one\n    two\n\nb = three\n# note\n");
        assert_eq!(m.len(), 2);
        assert_eq!(m[0].1, " one\n    two");
        assert!(stray_lines("a = one\n    two\n\nb = three\n# note\n").is_empty());
    }

    #[test]
    fn every_english_file_reads_as_fluent_to_this_check() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let mut files = 0;
        for dir in english_dirs(&root).unwrap() {
            for path in ftl_files(&dir).unwrap().values() {
                let text = fs::read_to_string(path).unwrap();
                let found = compare(&text, &text);
                assert_eq!(found, Differences::default(), "{}", path.display());
                files += 1;
            }
        }
        assert!(files > 30);
    }

    /// A tree with an English file and its Russian translation `ru`.
    fn tree(ru: &str) -> PathBuf {
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!("gk-translations-{}-{n}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        for dir in ["ui/src/i18n/en", "ui/src/i18n/ru", "crates"] {
            fs::create_dir_all(root.join(dir)).unwrap();
        }
        fs::write(root.join("ui/src/i18n/en/a.ftl"), EN).unwrap();
        fs::write(root.join("ui/src/i18n/ru/a.ftl"), ru).unwrap();
        root
    }

    #[test]
    fn missing_messages_fail_only_when_strict() {
        let root = tree("hello = Привет, { $name }!\n");
        assert!(run(&root, false).unwrap());
        assert!(!run(&root, true).unwrap());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn mistakes_fail_in_both_modes_and_a_whole_translation_passes_strict() {
        let root = tree("hello = Привет, { $who }!\n");
        assert!(!run(&root, false).unwrap());
        assert!(!run(&root, true).unwrap());
        let _ = fs::remove_dir_all(&root);
        let root = tree(RU);
        assert!(run(&root, true).unwrap());
        let _ = fs::remove_dir_all(&root);
    }
}
