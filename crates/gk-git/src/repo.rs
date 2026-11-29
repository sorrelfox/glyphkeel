// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! The git commands Glyphkeel runs, through the `git` program the person
//! has.
//!
//! Only local commands are run: reading history, branches and the
//! configuration, and creating or switching branches when the person asks
//! (`glyphkeel start`). Nothing fetches, pushes or contacts a remote.
//! Prompts are switched off, and git's file system monitor is never
//! started.

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;

/// What went wrong running git.
#[derive(Debug, thiserror::Error)]
pub enum GitError {
    /// The `git` program could not be started.
    #[error("git could not be started: {0}")]
    Missing(String),
    /// The folder is not inside a git repository.
    #[error("{0} is not a git repository")]
    NotARepository(String),
    /// Git refused or failed; its message.
    #[error("{0}")]
    Failed(String),
}

/// The environment variables that point git at another repository. They
/// are set while a hook runs; a command for a given folder clears them.
const REPOSITORY_VARS: &[&str] = &[
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_PREFIX",
    "GIT_COMMON_DIR",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_NAMESPACE",
];

/// Variables added to every git command, set once by [`Git::set_environment`].
static EXTRA_ENV: OnceLock<Vec<(String, String)>> = OnceLock::new();

/// One commit read from the history.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogCommit {
    /// Its full hash.
    pub hash: String,
    /// The author's name.
    pub author: String,
    /// When it was committed, in milliseconds since 1970 UTC.
    pub committed_at: i64,
    /// Its whole message.
    pub message: String,
}

impl LogCommit {
    /// The message's first line.
    #[must_use]
    pub fn subject(&self) -> &str {
        self.message.lines().next().unwrap_or_default().trim()
    }
}

/// A repository on this computer, worked on through the `git` program.
#[derive(Debug, Clone)]
pub struct Git {
    dir: PathBuf,
    /// Keep the repository variables of a hook (the commit-message hook
    /// works on the repository git is committing to).
    inherit: bool,
}

impl Git {
    /// The repository at or above `dir`, ignoring any repository variables
    /// a hook set.
    #[must_use]
    pub fn at(dir: impl Into<PathBuf>) -> Self {
        Self {
            dir: dir.into(),
            inherit: false,
        }
    }

    /// The repository git is working on in this process: the one its
    /// variables name, else the one at or above `dir`. For hooks.
    #[must_use]
    pub fn current(dir: impl Into<PathBuf>) -> Self {
        Self {
            dir: dir.into(),
            inherit: true,
        }
    }

    /// Adds `vars` to the environment of every git command this process
    /// runs from now on. Tests use it to keep git away from the person's
    /// own configuration (`GIT_CONFIG_GLOBAL`, `GIT_CONFIG_NOSYSTEM`). Only
    /// the first call counts; returns whether it was this one.
    pub fn set_environment(vars: Vec<(String, String)>) -> bool {
        EXTRA_ENV.set(vars).is_ok()
    }

    /// The folder commands run in.
    #[must_use]
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub(crate) fn command(&self) -> Command {
        let mut cmd = Command::new("git");
        if !self.inherit {
            for var in REPOSITORY_VARS {
                cmd.env_remove(var);
            }
        }
        if let Some(vars) = EXTRA_ENV.get() {
            cmd.envs(vars.iter().map(|(k, v)| (k.as_str(), v.as_str())));
        }
        cmd.current_dir(&self.dir)
            .env("GIT_TERMINAL_PROMPT", "0")
            // Reading must not take the index lock or refresh it.
            .env("GIT_OPTIONAL_LOCKS", "0")
            .env("LC_ALL", "C")
            .args(["-c", "core.fsmonitor=false", "-c", "i18n.logOutputEncoding=UTF-8"])
            .stdin(Stdio::null());
        cmd
    }

    pub(crate) fn run<I, S>(&self, args: I) -> Result<String, GitError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        let out = self
            .command()
            .args(args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .map_err(|e| GitError::Missing(e.to_string()))?;
        if out.status.success() {
            Ok(String::from_utf8_lossy(&out.stdout).into_owned())
        } else {
            let message = String::from_utf8_lossy(&out.stderr).trim().to_owned();
            if message.contains("not a git repository") {
                Err(GitError::NotARepository(self.dir.display().to_string()))
            } else {
                Err(GitError::Failed(message))
            }
        }
    }

    /// Whether the command succeeds, for questions git answers by its exit
    /// status.
    fn succeeds<I, S>(&self, args: I) -> Result<bool, GitError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        let status = self
            .command()
            .args(args)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map_err(|e| GitError::Missing(e.to_string()))?;
        Ok(status.success())
    }

    /// The top folder of the working tree.
    ///
    /// # Errors
    /// When the folder is not in a repository with a working tree.
    pub fn toplevel(&self) -> Result<PathBuf, GitError> {
        let out = self.run(["rev-parse", "--show-toplevel"])?;
        let path = out.trim();
        if path.is_empty() {
            return Err(GitError::NotARepository(self.dir.display().to_string()));
        }
        Ok(PathBuf::from(path))
    }

    /// The folder of the hooks git runs (`core.hooksPath`, else the
    /// repository's `hooks`), shared by all worktrees.
    ///
    /// # Errors
    /// When git fails.
    pub fn hooks_dir(&self) -> Result<PathBuf, GitError> {
        let out = self.run(["rev-parse", "--git-path", "hooks"])?;
        let path = PathBuf::from(out.trim());
        Ok(if path.is_absolute() {
            path
        } else {
            self.dir.join(path)
        })
    }

    /// The branch checked out, or `None` with a detached `HEAD` (during a
    /// rebase, for example).
    ///
    /// # Errors
    /// When git fails.
    pub fn current_branch(&self) -> Result<Option<String>, GitError> {
        match self.run(["symbolic-ref", "--quiet", "--short", "HEAD"]) {
            Ok(out) => Ok(Some(out.trim().to_owned()).filter(|b| !b.is_empty())),
            Err(GitError::Failed(_)) => Ok(None),
            Err(e) => Err(e),
        }
    }

    /// Whether a local branch `name` exists.
    ///
    /// # Errors
    /// When git can't be started.
    pub fn branch_exists(&self, name: &str) -> Result<bool, GitError> {
        self.succeeds([
            "show-ref",
            "--verify",
            "--quiet",
            &format!("refs/heads/{name}"),
        ])
    }

    /// Whether `name` is a valid branch name for git.
    ///
    /// # Errors
    /// When git can't be started.
    pub fn valid_branch_name(&self, name: &str) -> Result<bool, GitError> {
        self.succeeds(["check-ref-format", "--branch", name])
    }

    /// Whether tracked files have changes that are not committed. Files git
    /// doesn't track don't count: switching branches keeps them.
    ///
    /// # Errors
    /// When git fails.
    pub fn has_uncommitted_changes(&self) -> Result<bool, GitError> {
        let out = self.run(["status", "--porcelain", "--untracked-files=no"])?;
        Ok(!out.trim().is_empty())
    }

    /// Switches to branch `name`, creating it from `HEAD` first when
    /// `create`.
    ///
    /// # Errors
    /// Git's message when it refuses.
    pub fn switch(&self, name: &str, create: bool) -> Result<(), GitError> {
        if create {
            self.run(["switch", "--quiet", "-c", name])?;
        } else {
            self.run(["switch", "--quiet", name])?;
        }
        Ok(())
    }

    /// Puts uncommitted changes to tracked files aside on git's stash,
    /// with `message`.
    ///
    /// # Errors
    /// Git's message when it refuses.
    pub fn stash_push(&self, message: &str) -> Result<(), GitError> {
        self.run(["stash", "push", "--quiet", "--message", message])?;
        Ok(())
    }

    /// A value of the repository's configuration (including the person's
    /// and the system's), or `None`.
    ///
    /// # Errors
    /// When git can't be started.
    pub fn config(&self, key: &str) -> Result<Option<String>, GitError> {
        match self.run(["config", "--get", key]) {
            Ok(out) => Ok(Some(out.trim_end_matches(['\n', '\r']).to_owned())),
            Err(GitError::Failed(_)) => Ok(None),
            Err(e) => Err(e),
        }
    }

    /// Sets a value in the repository's own configuration (`--local`).
    ///
    /// # Errors
    /// Git's message when it refuses.
    pub fn set_config(&self, key: &str, value: &str) -> Result<(), GitError> {
        self.run(["config", "--local", key, value])?;
        Ok(())
    }

    /// The URL of remote `name`, from the configuration; nothing contacts
    /// it.
    ///
    /// # Errors
    /// When git can't be started.
    pub fn remote_url(&self, name: &str) -> Result<Option<String>, GitError> {
        self.config(&format!("remote.{name}.url"))
    }

    /// The branch work starts from: the one `origin/HEAD` names, else
    /// `init.defaultBranch` when it exists, else `main` or `master`, else
    /// the branch checked out.
    ///
    /// # Errors
    /// When git fails.
    pub fn default_branch(&self) -> Result<Option<String>, GitError> {
        if let Ok(out) = self.run([
            "symbolic-ref",
            "--quiet",
            "--short",
            "refs/remotes/origin/HEAD",
        ]) {
            let name = out.trim();
            if let Some(branch) = name.strip_prefix("origin/") {
                return Ok(Some(branch.to_owned()));
            }
        }
        let mut candidates = Vec::new();
        if let Some(configured) = self.config("init.defaultBranch")? {
            candidates.push(configured);
        }
        candidates.push("main".to_owned());
        candidates.push("master".to_owned());
        for c in candidates {
            if self.branch_exists(&c)? {
                return Ok(Some(c));
            }
        }
        self.current_branch()
    }

    /// The local branches with the commit each points at.
    ///
    /// # Errors
    /// When git fails.
    pub fn branches(&self) -> Result<BTreeMap<String, String>, GitError> {
        let out = self.run([
            "for-each-ref",
            "--format=%(refname:short)%00%(objectname)",
            "refs/heads",
        ])?;
        Ok(out
            .lines()
            .filter_map(|l| {
                let (name, hash) = l.split_once('\0')?;
                Some((name.to_owned(), hash.to_owned()))
            })
            .collect())
    }

    /// The commits on local branches that are not reachable from `known`
    /// (commits seen before; ones that no longer exist are ignored),
    /// newest first, without merge commits.
    ///
    /// # Errors
    /// When git fails.
    pub fn new_commits(&self, known: &[String]) -> Result<Vec<LogCommit>, GitError> {
        let mut child = self
            .command()
            .args([
                "log",
                "--branches",
                "--no-merges",
                "--ignore-missing",
                "--stdin",
                "-z",
                "--format=%H%x1f%an%x1f%ct%x1f%B",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| GitError::Missing(e.to_string()))?;
        if let Some(mut stdin) = child.stdin.take() {
            let mut list = String::new();
            for hash in known {
                if hash.bytes().all(|b| b.is_ascii_hexdigit()) && !hash.is_empty() {
                    list.push('^');
                    list.push_str(hash);
                    list.push('\n');
                }
            }
            // A closed pipe means git stopped early; its status says why.
            let _ = stdin.write_all(list.as_bytes());
        }
        let out = child
            .wait_with_output()
            .map_err(|e| GitError::Missing(e.to_string()))?;
        if !out.status.success() {
            let message = String::from_utf8_lossy(&out.stderr).trim().to_owned();
            // A repository without any commit yet has nothing to read.
            if message.contains("does not have any commits") || message.is_empty() {
                return Ok(Vec::new());
            }
            return Err(GitError::Failed(message));
        }
        let text = String::from_utf8_lossy(&out.stdout);
        Ok(text
            .split('\0')
            .filter_map(|record| {
                let record = record.trim_start_matches('\n');
                let mut parts = record.splitn(4, '\u{1f}');
                let hash = parts.next()?.trim().to_owned();
                let author = parts.next()?.to_owned();
                let seconds: i64 = parts.next()?.trim().parse().ok()?;
                let message = parts.next().unwrap_or_default().trim_end().to_owned();
                (!hash.is_empty()).then(|| LogCommit {
                    hash,
                    author,
                    committed_at: seconds.saturating_mul(1000),
                    message,
                })
            })
            .collect())
    }

    /// Every commit reachable from `tip`, as hashes.
    ///
    /// # Errors
    /// When git fails.
    pub fn reachable(&self, tip: &str) -> Result<Vec<String>, GitError> {
        let out = self.run(["rev-list", tip])?;
        Ok(out.lines().map(str::to_owned).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_outside_any_repository_is_reported() {
        let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
        let git = Git::at(dir.path());
        match git.toplevel() {
            Err(GitError::NotARepository(_) | GitError::Failed(_)) => {}
            other => panic!("{other:?}"),
        }
    }
}
