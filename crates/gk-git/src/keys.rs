// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Task keys in free text: branch names and commit messages.
//!
//! Only the keys of known projects count, so `UTF-8` or `ISO-9001` in a
//! message is not taken for a task. A key is found ignoring case
//! (`feat/tm-41-login` names `TM-41`), when it starts a word (nothing
//! alphanumeric before it) and its number ends there (no letter or digit
//! after it).

/// One task key found in a text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mention {
    /// The project key, as the known key is written (upper case).
    pub project: String,
    /// The task's number.
    pub number: u32,
    /// Where the key starts in the text, in bytes.
    pub start: usize,
    /// Where it ends, in bytes.
    pub end: usize,
}

impl Mention {
    /// The task key, `TM-41`.
    #[must_use]
    pub fn key(&self) -> String {
        format!("{}-{}", self.project, self.number)
    }
}

/// The task keys in `text` of the projects whose keys are `known`, in the
/// order they appear, each once (the first time it appears).
#[must_use]
pub fn find_keys<S: AsRef<str>>(text: &str, known: &[S]) -> Vec<Mention> {
    let mut known: Vec<String> = known
        .iter()
        .map(|k| k.as_ref().trim().to_ascii_uppercase())
        .filter(|k| !k.is_empty())
        .collect();
    // The longest first, so `TMX-1` is not read as a key of `TM`.
    known.sort_by_key(|k| std::cmp::Reverse(k.len()));
    known.dedup();
    let bytes = text.as_bytes();
    let mut out: Vec<Mention> = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let starts_word = i == 0 || !is_word_byte(bytes[i - 1]);
        if starts_word
            && bytes[i].is_ascii_alphabetic()
            && let Some(m) = key_at(bytes, i, &known)
        {
            i = m.end;
            if !out
                .iter()
                .any(|o| o.project == m.project && o.number == m.number)
            {
                out.push(m);
            }
            continue;
        }
        i += 1;
    }
    out
}

/// The key starting at byte `i`, if one of `known` is there.
fn key_at(bytes: &[u8], i: usize, known: &[String]) -> Option<Mention> {
    for project in known {
        let p = project.as_bytes();
        let Some(end_of_project) = i.checked_add(p.len()) else {
            continue;
        };
        if end_of_project >= bytes.len()
            || !bytes[i..end_of_project].eq_ignore_ascii_case(p)
            || bytes[end_of_project] != b'-'
        {
            continue;
        }
        let digits_start = end_of_project + 1;
        let mut j = digits_start;
        while j < bytes.len() && bytes[j].is_ascii_digit() {
            j += 1;
        }
        if j == digits_start || j - digits_start > 9 {
            continue;
        }
        if j < bytes.len() && is_word_byte(bytes[j]) {
            continue;
        }
        // Digits are ASCII, so this slice is valid text.
        let digits = std::str::from_utf8(&bytes[digits_start..j]).ok()?;
        let number: u32 = digits.parse().ok()?;
        if number == 0 {
            continue;
        }
        return Some(Mention {
            project: project.clone(),
            number,
            start: i,
            end: j,
        });
    }
    None
}

/// Letters, digits and anything not ASCII (part of a word in another
/// script) join a key to the text around it.
fn is_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b >= 0x80
}

/// The keys in `text` that follow one of `keywords` (`fixes TM-41`,
/// `Closes: tm-41`), ignoring case. With no keywords, every key counts.
#[must_use]
pub fn keyword_mentions<S: AsRef<str>, K: AsRef<str>>(
    text: &str,
    known: &[S],
    keywords: &[K],
) -> Vec<Mention> {
    let all = find_all(text, known);
    if keywords.is_empty() {
        return dedup(all);
    }
    let lower = text.to_ascii_lowercase();
    let found = all
        .into_iter()
        .filter(|m| {
            let before = lower[..m.start].trim_end_matches(|c: char| c == ':' || c.is_whitespace());
            keywords.iter().any(|k| {
                let k = k.as_ref().trim().to_ascii_lowercase();
                !k.is_empty()
                    && before.ends_with(&k)
                    && before[..before.len() - k.len()]
                        .bytes()
                        .last()
                        .is_none_or(|b| !is_word_byte(b))
            })
        })
        .collect();
    dedup(found)
}

/// Every key in `text`, repeats included.
fn find_all<S: AsRef<str>>(text: &str, known: &[S]) -> Vec<Mention> {
    let mut out = Vec::new();
    let mut from = 0;
    while from < text.len() {
        let rest = &text[from..];
        let found = find_keys(rest, known);
        let Some(first) = found.into_iter().min_by_key(|m| m.start) else {
            break;
        };
        let m = Mention {
            start: first.start + from,
            end: first.end + from,
            ..first
        };
        from = m.end;
        out.push(m);
    }
    out
}

fn dedup(list: Vec<Mention>) -> Vec<Mention> {
    let mut out: Vec<Mention> = Vec::new();
    for m in list {
        if !out
            .iter()
            .any(|o| o.project == m.project && o.number == m.number)
        {
            out.push(m);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(text: &str, known: &[&str]) -> Vec<String> {
        find_keys(text, known).iter().map(Mention::key).collect()
    }

    #[test]
    fn keys_of_known_projects_are_found_ignoring_case() {
        assert_eq!(keys("feature/APP-12-login", &["APP"]), ["APP-12"]);
        assert_eq!(keys("feat/tm-41-x", &["TM"]), ["TM-41"]);
        assert_eq!(keys("TM-41", &["TM"]), ["TM-41"]);
        assert_eq!(
            keys("Fix TM-41 and tm-41, see ACM-7.", &["TM", "ACM"]),
            ["TM-41", "ACM-7"]
        );
    }

    #[test]
    fn only_whole_keys_of_known_projects_count() {
        assert!(keys("UTF-8 and ISO-9001", &["TM"]).is_empty());
        assert!(keys("XTM-41", &["TM"]).is_empty(), "inside a word");
        assert!(keys("TM-41a", &["TM"]).is_empty(), "followed by a letter");
        assert!(keys("TM-0", &["TM"]).is_empty(), "no task 0");
        assert!(keys("TM-", &["TM"]).is_empty());
        assert!(keys("TM-1234567890", &["TM"]).is_empty(), "too long");
        assert!(keys("éTM-4", &["TM"]).is_empty(), "inside a word");
        assert_eq!(keys("TMX-4 TM-5", &["TM", "TMX"]), ["TMX-4", "TM-5"]);
    }

    #[test]
    fn keywords_pick_the_keys_they_come_before() {
        let found = |text: &str, words: &[&str]| -> Vec<String> {
            keyword_mentions(text, &["TM"], words)
                .iter()
                .map(Mention::key)
                .collect()
        };
        assert_eq!(found("fixes TM-41", &["fixes"]), ["TM-41"]);
        assert_eq!(found("Fixes: tm-41", &["fixes"]), ["TM-41"]);
        assert_eq!(
            found("Refs TM-1, closes TM-2", &["fixes", "closes"]),
            ["TM-2"]
        );
        assert!(found("prefixes TM-1", &["fixes"]).is_empty());
        assert_eq!(found("TM-1 then TM-2", &[]), ["TM-1", "TM-2"]);
    }
}
