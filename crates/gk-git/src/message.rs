// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Adding a task key to a commit message, as the `prepare-commit-msg` hook
//! does.
//!
//! The message file git hands the hook holds the message (maybe empty),
//! then comment lines git adds for the editor, and with `--verbose` a
//! scissors line followed by the diff. The key goes into the message part
//! only, and only when the message doesn't mention it yet.

use crate::keys::find_keys;

/// How the key is added.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Style {
    /// A trailer line at the end, `Task: TM-41` (the name is configurable).
    Trailer(String),
    /// Before the subject: `TM-41 Fix the login form`.
    Prefix,
}

impl Style {
    /// The trailer name used when none is configured.
    pub const DEFAULT_TRAILER: &'static str = "Task";

    /// The style that `git config glyphkeel.keyStyle` and
    /// `glyphkeel.trailer` name: `prefix`, or a trailer (the default).
    #[must_use]
    pub fn from_config(style: Option<&str>, trailer: Option<&str>) -> Self {
        match style.map(str::trim) {
            Some(s) if s.eq_ignore_ascii_case("prefix") => Self::Prefix,
            _ => {
                let name = trailer
                    .map(str::trim)
                    .filter(|t| is_trailer_token(t))
                    .unwrap_or(Self::DEFAULT_TRAILER);
                Self::Trailer(name.to_owned())
            }
        }
    }
}

/// Why git is asking for the message: the hook's second argument.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// The editor opens on an empty message.
    None,
    /// `-m` or `-F`.
    Message,
    /// `-t` or `commit.template`.
    Template,
    /// A merge, or `.git/MERGE_MSG` exists.
    Merge,
    /// A squash, or `.git/SQUASH_MSG` exists.
    Squash,
    /// `-c`, `-C` or `--amend`: an existing commit's message.
    Commit,
}

impl Source {
    /// The source git names.
    #[must_use]
    pub fn parse(text: Option<&str>) -> Self {
        match text.unwrap_or_default() {
            "message" => Self::Message,
            "template" => Self::Template,
            "merge" => Self::Merge,
            "squash" => Self::Squash,
            "commit" => Self::Commit,
            _ => Self::None,
        }
    }

    /// Whether a key is added for this source. A merge's message names
    /// what was merged, so it is left as git wrote it.
    #[must_use]
    pub const fn adds_key(self) -> bool {
        !matches!(self, Self::Merge)
    }
}

/// The scissors line of `git commit --verbose`: everything below it is
/// left out of the message.
const SCISSORS: &str = "------------------------ >8 ------------------------";

/// `file` with `key` added in `style`, or `None` when it stays as it is
/// (the message already mentions the key). `comment` is git's comment
/// character (`core.commentChar`, `#` by default).
#[must_use]
pub fn add_key(file: &str, key: &str, style: &Style, comment: char) -> Option<String> {
    let project = key.rsplit_once('-').map_or(key, |(p, _)| p);
    let lines: Vec<&str> = file.split_inclusive('\n').collect();
    // The diff below the scissors line, and the comments right above it.
    let scissors = lines
        .iter()
        .position(|l| is_comment(l, comment) && l.contains(SCISSORS))
        .unwrap_or(lines.len());
    let mut body_end = scissors;
    while body_end > 0 {
        let l = lines[body_end - 1];
        if is_comment(l, comment) || l.trim().is_empty() {
            body_end -= 1;
        } else {
            break;
        }
    }
    let body: Vec<&str> = lines[..body_end].to_vec();
    let tail: String = lines[body_end..].concat();
    let message: String = body
        .iter()
        .filter(|l| !is_comment(l, comment))
        .copied()
        .collect();
    // Nothing but comments and white space: git aborts such a commit as
    // empty, and must still do so.
    if message.trim().is_empty() {
        return None;
    }
    let wanted = key.to_ascii_uppercase();
    if find_keys(&message, &[project])
        .iter()
        .any(|m| m.key() == wanted)
    {
        return None;
    }
    let mut text: String = body.concat();
    let trimmed_len = text.trim_end_matches(['\n', '\r']).len();
    text.truncate(trimmed_len);
    let new_body = match style {
        Style::Prefix => {
            let start = text.len() - text.trim_start().len();
            format!("{}{wanted} {}", &text[..start], &text[start..])
        }
        Style::Trailer(name) => {
            let line = format!("{name}: {wanted}");
            if ends_with_trailers(&text, comment) {
                format!("{text}\n{line}")
            } else {
                format!("{text}\n\n{line}")
            }
        }
    };
    let mut out = new_body;
    out.push('\n');
    if !tail.is_empty() {
        if !tail.starts_with('\n') && !tail.starts_with("\r\n") {
            out.push('\n');
        }
        out.push_str(&tail);
    }
    Some(out)
}

fn is_comment(line: &str, comment: char) -> bool {
    line.starts_with(comment)
}

/// Whether the last paragraph of `text` is a block of trailers (and not
/// the subject alone).
fn ends_with_trailers(text: &str, comment: char) -> bool {
    let paragraphs: Vec<&str> = text.split("\n\n").collect();
    if paragraphs.len() < 2 {
        return false;
    }
    let last = paragraphs.last().copied().unwrap_or_default();
    let lines: Vec<&str> = last
        .lines()
        .filter(|l| !is_comment(l, comment) && !l.trim().is_empty())
        .collect();
    !lines.is_empty()
        && lines.iter().all(|l| {
            l.split_once(':')
                .is_some_and(|(token, value)| is_trailer_token(token) && !value.trim().is_empty())
        })
}

/// A trailer's name: letters, digits and hyphens.
fn is_trailer_token(token: &str) -> bool {
    !token.is_empty() && token.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trailer() -> Style {
        Style::Trailer("Task".to_owned())
    }

    #[test]
    fn a_trailer_goes_after_the_message_and_before_the_comments() {
        let file = "Fix the login form\n\n# Please enter the commit message\n# On branch x\n";
        assert_eq!(
            add_key(file, "TM-41", &trailer(), '#').unwrap(),
            "Fix the login form\n\nTask: TM-41\n\n# Please enter the commit message\n# On branch x\n"
        );
        assert_eq!(
            add_key("Fix it\n", "TM-41", &trailer(), '#').unwrap(),
            "Fix it\n\nTask: TM-41\n"
        );
    }

    #[test]
    fn a_trailer_joins_the_trailers_there() {
        let file = "Fix it\n\nLonger text.\n\nSigned-off-by: A <a@example.org>\n";
        assert_eq!(
            add_key(file, "TM-41", &trailer(), '#').unwrap(),
            "Fix it\n\nLonger text.\n\nSigned-off-by: A <a@example.org>\nTask: TM-41\n"
        );
    }

    #[test]
    fn an_empty_message_stays_empty_so_git_still_aborts() {
        for file in [
            "",
            "\n",
            "  \n\t\n",
            "\n# Please enter the commit message\n# On branch feature/TM-41-x\n",
            "\n# ------------------------ >8 ------------------------\n+Fix TM-41\n",
        ] {
            for style in [trailer(), Style::Prefix] {
                assert_eq!(add_key(file, "TM-41", &style, '#'), None, "{file:?}");
            }
        }
        assert_eq!(add_key("\n; comment\n", "TM-41", &trailer(), ';'), None);
    }

    #[test]
    fn a_prefix_goes_before_the_subject() {
        assert_eq!(
            add_key("Fix it\n\nBody\n", "TM-41", &Style::Prefix, '#').unwrap(),
            "TM-41 Fix it\n\nBody\n"
        );
    }

    #[test]
    fn a_key_already_there_is_not_added_again() {
        assert_eq!(add_key("tm-41: fix it\n", "TM-41", &trailer(), '#'), None);
        assert_eq!(
            add_key("Fix\n\nTask: TM-41\n", "TM-41", &Style::Prefix, '#'),
            None
        );
        // A key only in the comments doesn't count.
        assert!(add_key("Fix\n# On branch TM-41-x\n", "TM-41", &trailer(), '#').is_some());
        // TM-4 is not TM-41.
        assert!(add_key("Fix TM-4\n", "TM-41", &trailer(), '#').is_some());
    }

    #[test]
    fn the_diff_below_the_scissors_is_left_alone() {
        let file = "Fix\n# ------------------------ >8 ------------------------\n# Do not modify\ndiff --git a/x b/x\n+TM-41\n";
        let out = add_key(file, "TM-41", &trailer(), '#').unwrap();
        assert!(out.starts_with("Fix\n\nTask: TM-41\n\n# ----"), "{out}");
        assert!(out.ends_with("+TM-41\n"));
    }

    #[test]
    fn another_comment_character_is_respected() {
        let file = "Fix\n; comment\n";
        assert_eq!(
            add_key(file, "TM-41", &trailer(), ';').unwrap(),
            "Fix\n\nTask: TM-41\n\n; comment\n"
        );
    }

    #[test]
    fn the_style_comes_from_the_configuration() {
        assert_eq!(Style::from_config(Some("prefix"), None), Style::Prefix);
        assert_eq!(Style::from_config(None, None), trailer());
        assert_eq!(
            Style::from_config(Some("trailer"), Some("Refs")),
            Style::Trailer("Refs".to_owned())
        );
        assert_eq!(Style::from_config(None, Some("bad name")), trailer());
        assert!(!Source::parse(Some("merge")).adds_key());
        assert!(Source::parse(Some("squash")).adds_key());
        assert!(Source::parse(None).adds_key());
    }
}
