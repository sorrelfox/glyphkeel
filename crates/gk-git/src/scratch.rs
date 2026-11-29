// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Throwaway repositories for tests: made in a temporary folder, with
//! their own author, and git kept away from the person's configuration.

use std::path::{Path, PathBuf};

use crate::repo::{Git, GitError};

/// Keeps every git command of this process away from the person's own
/// configuration: no global or system configuration is read.
pub fn isolate() {
    let null = if cfg!(windows) { "NUL" } else { "/dev/null" };
    let _ = Git::set_environment(vec![
        ("GIT_CONFIG_GLOBAL".to_owned(), null.to_owned()),
        ("GIT_CONFIG_NOSYSTEM".to_owned(), "1".to_owned()),
    ]);
}

/// A repository made for a test.
#[derive(Debug)]
pub struct ScratchRepo {
    path: PathBuf,
    git: Git,
}

impl ScratchRepo {
    /// A new repository at `path` (created when missing) with branch
    /// `main` and a test author. Calls [`isolate`] first.
    ///
    /// # Errors
    /// When git fails.
    pub fn new(path: &Path) -> Result<Self, GitError> {
        isolate();
        std::fs::create_dir_all(path).map_err(|e| GitError::Failed(e.to_string()))?;
        let git = Git::at(path);
        git.run(["init", "--quiet", "--initial-branch=main"])?;
        git.run(["config", "user.name", "Ada Tester"])?;
        git.run(["config", "user.email", "ada@example.org"])?;
        git.run(["config", "commit.gpgsign", "false"])?;
        Ok(Self {
            path: path.to_owned(),
            git,
        })
    }

    /// The repository's folder.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The repository as [`Git`] sees it.
    #[must_use]
    pub fn git(&self) -> &Git {
        &self.git
    }

    /// Commits a change to `file` with `message`; returns the hash.
    ///
    /// # Errors
    /// When git fails.
    pub fn commit(&self, file: &str, message: &str) -> Result<String, GitError> {
        let target = self.path.join(file);
        let mut text = std::fs::read_to_string(&target).unwrap_or_default();
        text.push_str(message);
        text.push('\n');
        std::fs::write(&target, text).map_err(|e| GitError::Failed(e.to_string()))?;
        self.git.run(["add", "--", file])?;
        self.git
            .run(["commit", "--quiet", "--no-verify", "-m", message])?;
        Ok(self.git.run(["rev-parse", "HEAD"])?.trim().to_owned())
    }

    /// Runs git with `args` here and returns what it printed.
    ///
    /// # Errors
    /// When git fails.
    pub fn run(&self, args: &[&str]) -> Result<String, GitError> {
        self.git.run(args)
    }
}
