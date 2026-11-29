// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Links to a repository's web pages on a forge.
//!
//! The person names the kind of host and the repository's base URL
//! (`https://codeberg.org/owner/repo`); the links are built from that alone.
//! Nothing here contacts the host: the URLs are only text, which the app
//! hands to the system to open.
//!
//! The URL patterns of each kind of host are one row of [`PATTERNS`], so
//! another kind needs a row and nothing else. Gitea and Forgejo share
//! theirs.

/// A kind of forge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HostKind {
    /// Gitea.
    Gitea,
    /// Forgejo (Codeberg runs it).
    Forgejo,
    /// GitHub.
    GitHub,
    /// GitLab.
    GitLab,
}

impl HostKind {
    /// Every kind, in the order choices show them.
    pub const ALL: [Self; 4] = [Self::Forgejo, Self::Gitea, Self::GitLab, Self::GitHub];

    /// The name as stored and in JSON.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Gitea => "gitea",
            Self::Forgejo => "forgejo",
            Self::GitHub => "github",
            Self::GitLab => "gitlab",
        }
    }

    /// The kind stored as `name`.
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.as_str() == name)
    }

    fn patterns(self) -> &'static Patterns {
        let i = match self {
            Self::Gitea | Self::Forgejo => 0,
            Self::GitHub => 1,
            Self::GitLab => 2,
        };
        &PATTERNS[i]
    }
}

/// The paths below a repository's base URL for one kind of host.
/// `{hash}`, `{branch}`, `{default}` and `{number}` are filled in.
#[derive(Debug)]
struct Patterns {
    commit: &'static str,
    branch: &'static str,
    compare: &'static str,
    pull: &'static str,
}

/// The URL patterns, checked against each host's documentation and URL
/// scheme: Gitea and Forgejo (`/commit/`, `/src/branch/`, `/compare/a...b`,
/// `/pulls/`), GitHub (`/commit/`, `/tree/`, `/compare/a...b`, `/pull/`)
/// and GitLab (`/-/commit/`, `/-/tree/`, `/-/compare/a...b`,
/// `/-/merge_requests/`).
const PATTERNS: [Patterns; 3] = [
    Patterns {
        commit: "/commit/{hash}",
        branch: "/src/branch/{branch}",
        compare: "/compare/{default}...{branch}",
        pull: "/pulls/{number}",
    },
    Patterns {
        commit: "/commit/{hash}",
        branch: "/tree/{branch}",
        compare: "/compare/{default}...{branch}",
        pull: "/pull/{number}",
    },
    Patterns {
        commit: "/-/commit/{hash}",
        branch: "/-/tree/{branch}",
        compare: "/-/compare/{default}...{branch}",
        pull: "/-/merge_requests/{number}",
    },
];

/// A repository's web home: the kind of host and its base URL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebHost {
    /// The kind of host.
    pub kind: HostKind,
    /// The repository's URL, without a trailing slash.
    pub base: String,
}

/// Why a base URL can't be used.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum BaseError {
    /// Not `http://` or `https://`.
    #[error("the address must start with https:// or http://")]
    Scheme,
    /// No host name, or spaces, a query or a fragment.
    #[error("the address must be a repository's web address, without spaces, ? or #")]
    Shape,
}

/// `text` as a repository base URL: `https://` or `http://`, a host, a
/// path, no query, fragment or spaces; the trailing slash and `.git` are
/// removed.
///
/// # Errors
/// What is wrong with it.
pub fn check_base(text: &str) -> Result<String, BaseError> {
    let text = text.trim();
    let rest = text
        .strip_prefix("https://")
        .or_else(|| text.strip_prefix("http://"))
        .ok_or(BaseError::Scheme)?;
    if rest.is_empty()
        || rest.starts_with('/')
        || rest.chars().any(|c| {
            c.is_whitespace() || c.is_control() || matches!(c, '?' | '#' | '"' | '<' | '>')
        })
    {
        return Err(BaseError::Shape);
    }
    let mut base = text.trim_end_matches('/').to_owned();
    if let Some(stripped) = base.strip_suffix(".git") {
        base = stripped.trim_end_matches('/').to_owned();
    }
    Ok(base)
}

impl WebHost {
    /// The page of commit `hash`.
    #[must_use]
    pub fn commit_url(&self, hash: &str) -> String {
        self.fill(self.kind.patterns().commit, &[("hash", &encode(hash))])
    }

    /// The page of branch `branch`.
    #[must_use]
    pub fn branch_url(&self, branch: &str) -> String {
        self.fill(self.kind.patterns().branch, &[("branch", &encode(branch))])
    }

    /// The comparison of `branch` with `default`.
    #[must_use]
    pub fn compare_url(&self, default: &str, branch: &str) -> String {
        self.fill(
            self.kind.patterns().compare,
            &[("default", &encode(default)), ("branch", &encode(branch))],
        )
    }

    /// Pull request (or merge request) `number`.
    #[must_use]
    pub fn pull_url(&self, number: u32) -> String {
        self.fill(
            self.kind.patterns().pull,
            &[("number", &number.to_string())],
        )
    }

    fn fill(&self, pattern: &str, values: &[(&str, &str)]) -> String {
        let mut path = pattern.to_owned();
        for (name, value) in values {
            path = path.replace(&format!("{{{name}}}"), value);
        }
        format!("{}{path}", self.base)
    }
}

/// `text` percent-encoded for a URL path, keeping `/` between the parts of
/// a branch name: everything but ASCII letters, digits and `-._~/` is
/// encoded as UTF-8 bytes.
#[must_use]
pub fn encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for b in text.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~' | b'/') {
            out.push(char::from(b));
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// The pull request numbers `text` mentions: `#123` or `!123`, starting a
/// word and ending at the number, in order, each once.
#[must_use]
pub fn pull_refs(text: &str) -> Vec<u32> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    for (i, &b) in bytes.iter().enumerate() {
        if b != b'#' && b != b'!' {
            continue;
        }
        if i > 0 {
            let before = bytes[i - 1];
            if before.is_ascii_alphanumeric()
                || before >= 0x80
                || matches!(before, b'&' | b'#' | b'!')
            {
                continue;
            }
        }
        let start = i + 1;
        let mut j = start;
        while j < bytes.len() && bytes[j].is_ascii_digit() {
            j += 1;
        }
        if j == start
            || j - start > 9
            || (j < bytes.len() && (bytes[j].is_ascii_alphanumeric() || bytes[j] >= 0x80))
        {
            continue;
        }
        let Ok(n) = text[start..j].parse::<u32>() else {
            continue;
        };
        if n > 0 && !out.contains(&n) {
            out.push(n);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn host(kind: HostKind, base: &str) -> WebHost {
        WebHost {
            kind,
            base: base.to_owned(),
        }
    }

    #[test]
    fn gitea_and_forgejo_links_follow_their_url_scheme() {
        for kind in [HostKind::Gitea, HostKind::Forgejo] {
            let h = host(kind, "https://codeberg.org/owner/repo");
            assert_eq!(
                h.commit_url("0123abc"),
                "https://codeberg.org/owner/repo/commit/0123abc"
            );
            assert_eq!(
                h.branch_url("feature/TM-41-login"),
                "https://codeberg.org/owner/repo/src/branch/feature/TM-41-login"
            );
            assert_eq!(
                h.compare_url("main", "feature/TM-41-login"),
                "https://codeberg.org/owner/repo/compare/main...feature/TM-41-login"
            );
            assert_eq!(h.pull_url(123), "https://codeberg.org/owner/repo/pulls/123");
        }
    }

    #[test]
    fn github_and_gitlab_have_rows_of_their_own() {
        let gh = host(HostKind::GitHub, "https://github.example/o/r");
        assert_eq!(gh.branch_url("x"), "https://github.example/o/r/tree/x");
        assert_eq!(gh.pull_url(5), "https://github.example/o/r/pull/5");
        let gl = host(HostKind::GitLab, "https://gitlab.example/g/r");
        assert_eq!(
            gl.commit_url("ab"),
            "https://gitlab.example/g/r/-/commit/ab"
        );
        assert_eq!(
            gl.pull_url(5),
            "https://gitlab.example/g/r/-/merge_requests/5"
        );
    }

    #[test]
    fn branch_names_are_encoded() {
        let h = host(HostKind::Forgejo, "https://git.example.com/o/r");
        assert_eq!(
            h.branch_url("feature/größe #1"),
            "https://git.example.com/o/r/src/branch/feature/gr%C3%B6%C3%9Fe%20%231"
        );
        assert_eq!(encode("a+b%c"), "a%2Bb%25c");
    }

    #[test]
    fn base_urls_are_checked_and_tidied() {
        assert_eq!(
            check_base(" https://codeberg.org/o/r.git/ "),
            Ok("https://codeberg.org/o/r".to_owned())
        );
        assert_eq!(check_base("http://h/o/r/"), Ok("http://h/o/r".to_owned()));
        assert_eq!(check_base("ftp://h/o/r"), Err(BaseError::Scheme));
        assert_eq!(check_base("javascript:alert(1)"), Err(BaseError::Scheme));
        assert_eq!(check_base("https://h/o r"), Err(BaseError::Shape));
        assert_eq!(check_base("https://h/o?x"), Err(BaseError::Shape));
        assert_eq!(check_base("https://"), Err(BaseError::Shape));
    }

    #[test]
    fn pull_request_references_are_found() {
        assert_eq!(pull_refs("Fix (#12), see !7 and #12"), [12, 7]);
        assert!(pull_refs("C#7 a#1 &#38; #x #0").is_empty());
        assert_eq!(pull_refs("#3"), [3]);
    }
}
