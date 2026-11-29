// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Branch names for tasks, from a template.
//!
//! A template is text with placeholders: `{key}` (`TM-41`), `{type}` (the
//! task type's name as a slug, `feature`), `{slug}` (the title as a short
//! ASCII slug, `login-form`), `{project}` (`TM`) and `{number}` (`41`).
//! The default is [`DEFAULT_TEMPLATE`], which gives
//! `feature/TM-41-login-form`. The result is kept within git's rules for
//! ref names (see `git check-ref-format`), whatever the template and the
//! title hold.
//!
//! The desktop app builds the same names in TypeScript; both are tested
//! against the cases in `ui/src/data/branchNames.cases.json`.

use icu_normalizer::DecomposingNormalizerBorrowed;

/// The template used when none is set.
pub const DEFAULT_TEMPLATE: &str = "{type}/{key}-{slug}";

/// The longest slug of a title, in characters.
pub const SLUG_MAX: usize = 40;

/// The longest template, in characters.
pub const TEMPLATE_MAX: usize = 200;

/// The placeholders a template may use.
pub const PLACEHOLDERS: &[&str] = &["key", "type", "slug", "project", "number"];

/// What a branch name is made from.
#[derive(Debug, Clone, Copy)]
pub struct BranchParts<'a> {
    /// The task key, `TM-41`.
    pub key: &'a str,
    /// The task type's name, `Feature`.
    pub type_name: &'a str,
    /// The task's title.
    pub title: &'a str,
}

/// Why a template can't be used.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TemplateError {
    /// It doesn't name the task key, so the branch would not find its task.
    #[error("a branch template must contain {{key}}")]
    NoKey,
    /// A placeholder it uses doesn't exist.
    #[error("unknown placeholder {{{0}}}")]
    Unknown(String),
    /// A `{` without its `}`.
    #[error("a placeholder is not closed")]
    Unclosed,
    /// Longer than [`TEMPLATE_MAX`] characters.
    #[error("a branch template is at most 200 characters")]
    TooLong,
}

/// Checks a template: known placeholders only, closed, and `{key}` among
/// them.
///
/// # Errors
/// What is wrong with it.
pub fn check_template(template: &str) -> Result<(), TemplateError> {
    if template.chars().count() > TEMPLATE_MAX {
        return Err(TemplateError::TooLong);
    }
    let mut has_key = false;
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        let after = &rest[open + 1..];
        let close = after.find('}').ok_or(TemplateError::Unclosed)?;
        let name = &after[..close];
        if !PLACEHOLDERS.contains(&name) {
            return Err(TemplateError::Unknown(name.to_owned()));
        }
        has_key |= name == "key";
        rest = &after[close + 1..];
    }
    if has_key {
        Ok(())
    } else {
        Err(TemplateError::NoKey)
    }
}

/// The branch name `template` gives for a task. A template that doesn't
/// pass [`check_template`] is replaced by the default one.
#[must_use]
pub fn branch_name(template: &str, parts: BranchParts<'_>) -> String {
    let template = if check_template(template).is_ok() {
        template
    } else {
        DEFAULT_TEMPLATE
    };
    let (project, number) = parts.key.rsplit_once('-').unwrap_or((parts.key, ""));
    let mut out = String::new();
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else {
            break;
        };
        match &after[..close] {
            "key" => out.push_str(parts.key),
            "type" => out.push_str(&slug(parts.type_name, SLUG_MAX)),
            "slug" => out.push_str(&slug(parts.title, SLUG_MAX)),
            "project" => out.push_str(project),
            "number" => out.push_str(number),
            _ => {}
        }
        rest = &after[close + 1..];
    }
    out.push_str(rest);
    let clean = sanitize_ref(&out);
    if clean.is_empty() {
        sanitize_ref(parts.key)
    } else {
        clean
    }
}

/// Letters that don't decompose into ASCII but have a usual spelling in it.
const SPELLED: &[(char, &str)] = &[
    ('ß', "ss"),
    ('æ', "ae"),
    ('œ', "oe"),
    ('ø', "o"),
    ('đ', "d"),
    ('ð', "d"),
    ('ł', "l"),
    ('þ', "th"),
    ('ı', "i"),
];

/// `text` as a lower-case ASCII slug of at most `max` characters: letters
/// lose their accents, everything else that isn't a letter or digit
/// becomes one hyphen, and a long slug is cut at a hyphen where it can be.
#[must_use]
pub fn slug(text: &str, max: usize) -> String {
    let lower = text.to_lowercase();
    let decomposed = DecomposingNormalizerBorrowed::new_nfkd().normalize(&lower);
    let mut ascii = String::with_capacity(decomposed.len());
    for c in decomposed.chars() {
        if c.is_ascii() {
            ascii.push(c);
        } else if let Some((_, spelled)) = SPELLED.iter().find(|(l, _)| *l == c) {
            ascii.push_str(spelled);
        } else if !is_combining_mark(c) {
            // A letter of another script or a symbol: a word boundary,
            // like a space. Accents (combining marks) are dropped.
            ascii.push(' ');
        }
    }
    let mut out = String::new();
    let mut gap = false;
    for c in ascii.chars() {
        if c.is_ascii_alphanumeric() {
            if gap && !out.is_empty() {
                out.push('-');
            }
            gap = false;
            out.push(c.to_ascii_lowercase());
        } else {
            gap = true;
        }
    }
    if out.len() > max {
        let cut = &out[..max];
        let cut = match cut.rfind('-') {
            Some(at) if at >= max / 2 => &cut[..at],
            _ => cut,
        };
        return cut.trim_end_matches('-').to_owned();
    }
    out
}

/// The blocks of combining marks that decomposed accents are made of.
fn is_combining_mark(c: char) -> bool {
    matches!(
        u32::from(c),
        0x0300..=0x036F | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x20D0..=0x20FF | 0xFE20..=0xFE2F
    )
}

/// `name` within git's rules for branch names: no spaces, control
/// characters or any of `~^:?*[\`, no `..` or `@{`, no empty component,
/// no component starting or ending with a dot or ending in `.lock`, no
/// name starting with a hyphen. Runs of hyphens become one.
#[must_use]
pub fn sanitize_ref(name: &str) -> String {
    let mut text = String::with_capacity(name.len());
    for c in name.chars() {
        let bad = c.is_control()
            || c.is_whitespace()
            || matches!(c, '~' | '^' | ':' | '?' | '*' | '[' | '\\' | '\u{7f}');
        text.push(if bad { '-' } else { c });
    }
    while text.contains("..") {
        text = text.replace("..", ".");
    }
    let text = text.replace("@{", "-");
    let mut parts: Vec<String> = Vec::new();
    for part in text.split('/') {
        let mut p = collapse_hyphens(part);
        loop {
            let before = p.len();
            p = p.trim_matches(|c| c == '.' || c == '-').to_owned();
            while let Some(stripped) = p.strip_suffix(".lock") {
                p = stripped.to_owned();
            }
            if p.len() == before {
                break;
            }
        }
        if !p.is_empty() {
            parts.push(p);
        }
    }
    let joined = parts.join("/");
    if joined == "@" { String::new() } else { joined }
}

fn collapse_hyphens(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if c == '-' && out.ends_with('-') {
            continue;
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(template: &str, key: &str, type_name: &str, title: &str) -> String {
        branch_name(
            template,
            BranchParts {
                key,
                type_name,
                title,
            },
        )
    }

    #[test]
    fn the_default_template_gives_type_key_and_slug() {
        assert_eq!(
            name(DEFAULT_TEMPLATE, "APP-12", "Feature", "Login form"),
            "feature/APP-12-login-form"
        );
        assert_eq!(name("{key}", "APP-12", "Feature", "Login form"), "APP-12");
        assert_eq!(
            name(
                "tasks/{project}/{number}-{slug}-{key}",
                "TM-4",
                "Bug",
                "Crash!"
            ),
            "tasks/TM/4-crash-TM-4"
        );
    }

    #[test]
    fn slugs_are_short_ascii() {
        assert_eq!(slug("Über Straße: café", 40), "uber-strasse-cafe");
        assert_eq!(slug("  --  ", 40), "");
        assert_eq!(slug("Ünïcödé — ½ price", 40), "unicode-1-2-price");
        assert_eq!(slug("Добавить вход", 40), "");
        let long = slug("a very long title that goes on and on beyond forty", 40);
        assert_eq!(long, "a-very-long-title-that-goes-on-and-on");
        assert!(long.len() <= 40);
    }

    #[test]
    fn templates_are_checked() {
        assert_eq!(check_template("{type}/{key}-{slug}"), Ok(()));
        assert_eq!(check_template("{type}/{slug}"), Err(TemplateError::NoKey));
        assert_eq!(
            check_template("{key}-{nope}"),
            Err(TemplateError::Unknown("nope".to_owned()))
        );
        assert_eq!(check_template("{key"), Err(TemplateError::Unclosed));
        assert_eq!(
            name("{type}/{slug}", "TM-1", "Bug", "Crash"),
            "bug/TM-1-crash",
            "a bad template falls back to the default"
        );
    }

    #[test]
    fn names_follow_the_rules_for_refs() {
        assert_eq!(sanitize_ref("a b~c^d:e?f*g[h\\i"), "a-b-c-d-e-f-g-h-i");
        assert_eq!(sanitize_ref("x..y"), "x.y");
        assert_eq!(sanitize_ref("x@{y"), "x-y");
        assert_eq!(sanitize_ref("/a//b/"), "a/b");
        assert_eq!(sanitize_ref(".hidden/x.lock"), "hidden/x");
        assert_eq!(sanitize_ref("-x--y-"), "x-y");
        assert_eq!(sanitize_ref("@"), "");
        assert_eq!(name("{type}/{key}-{slug}", "TM-1", "", ""), "TM-1");
    }
}
