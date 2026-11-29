// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! A repository's web address, suggested from its remote's URL.
//!
//! The remote's URL is read from the repository's own configuration; the
//! suggestion is only text the person can accept or change.

/// The `https://` address of the repository that remote URL `url` points
/// at, or `None` for a local path or a URL that names no host:
///
/// - `git@host:owner/repo.git` and `ssh://git@host:2222/owner/repo.git`
///   give `https://host/owner/repo` (an SSH port is not the web's);
/// - `https://host/owner/repo.git` and `http://…` keep their scheme and
///   port, without user names or passwords;
/// - `git://host/owner/repo` gives `https://host/owner/repo`.
#[must_use]
pub fn web_base_from_remote(url: &str) -> Option<String> {
    let url = url.trim();
    let (scheme, rest) = if let Some(rest) = url.strip_prefix("https://") {
        ("https", rest)
    } else if let Some(rest) = url.strip_prefix("http://") {
        ("http", rest)
    } else if let Some(rest) = url
        .strip_prefix("ssh://")
        .or_else(|| url.strip_prefix("git+ssh://"))
        .or_else(|| url.strip_prefix("ssh+git://"))
    {
        let (host, path) = rest.split_once('/')?;
        let host = without_user(host);
        let host = host.split(':').next().unwrap_or(host);
        return finish("https", host, path);
    } else if let Some(rest) = url.strip_prefix("git://") {
        let (host, path) = rest.split_once('/')?;
        let host = host.split(':').next().unwrap_or(host);
        return finish("https", host, path);
    } else if url.contains("://") {
        return None;
    } else {
        // The scp-like form, `user@host:path`. A colon after a slash is a
        // local path (`./a:b`), as git reads it.
        let colon = url.find(':')?;
        if url[..colon].contains('/') || url[..colon].contains('\\') {
            return None;
        }
        let host = without_user(&url[..colon]);
        // `C:\repo` on Windows is a drive, not a host.
        if host.len() == 1 {
            return None;
        }
        return finish("https", host, url[colon + 1..].trim_start_matches('/'));
    };
    let (host, path) = rest.split_once('/')?;
    finish(scheme, without_user(host), path)
}

fn without_user(host: &str) -> &str {
    host.rsplit_once('@').map_or(host, |(_, h)| h)
}

fn finish(scheme: &str, host: &str, path: &str) -> Option<String> {
    if host.is_empty()
        || host
            .chars()
            .any(|c| c.is_whitespace() || matches!(c, '/' | '?' | '#'))
    {
        return None;
    }
    let path = path.split(['?', '#']).next().unwrap_or_default();
    let path = path.trim_matches('/');
    let path = path
        .strip_suffix(".git")
        .unwrap_or(path)
        .trim_end_matches('/');
    if path.is_empty() || path.chars().any(char::is_whitespace) {
        return None;
    }
    Some(format!("{scheme}://{host}/{path}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remotes_give_their_web_address() {
        let cases = [
            ("git@host:owner/repo.git", "https://host/owner/repo"),
            (
                "ssh://git@host:2222/owner/repo.git",
                "https://host/owner/repo",
            ),
            ("https://host/owner/repo.git", "https://host/owner/repo"),
            ("https://host/owner/repo", "https://host/owner/repo"),
            (
                "https://user:secret@host:8443/owner/repo.git/",
                "https://host:8443/owner/repo",
            ),
            ("http://git.local:3000/o/r.git", "http://git.local:3000/o/r"),
            (
                "git@codeberg.org:owner/repo.git",
                "https://codeberg.org/owner/repo",
            ),
            (
                "https://codeberg.org/owner/repo.git",
                "https://codeberg.org/owner/repo",
            ),
            ("git://host/owner/repo", "https://host/owner/repo"),
            ("ssh://host/group/sub/repo", "https://host/group/sub/repo"),
        ];
        for (remote, base) in cases {
            assert_eq!(
                web_base_from_remote(remote).as_deref(),
                Some(base),
                "{remote}"
            );
        }
    }

    #[test]
    fn local_remotes_have_none() {
        for remote in [
            "/srv/git/repo.git",
            "../repo",
            "file:///srv/git/repo.git",
            "C:\\repos\\x",
            "C:/repos/x",
            "",
            "host:",
        ] {
            assert_eq!(web_base_from_remote(remote), None, "{remote}");
        }
    }
}
