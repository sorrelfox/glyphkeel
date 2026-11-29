// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Local git repositories and task keys.
//!
//! Everything here works offline. The repositories are read by running the
//! `git` program the person has ([`repo::Git`]), with prompts switched off;
//! nothing is fetched or pushed, and no remote is ever contacted. Web links
//! to a forge are only built as URLs from a base the person configured
//! ([`host`]); nothing here opens them.
//!
//! - [`keys`]: task keys in branch names and commit messages, for the
//!   workspace's project keys (current and old ones), ignoring case;
//! - [`branch`]: branch names from a template such as
//!   `{type}/{key}-{slug}`, kept within git's rules for ref names;
//! - [`message`]: adding a task key to a commit message, as a prefix or a
//!   trailer, for the `prepare-commit-msg` hook;
//! - [`hooks`]: installing and removing that hook beside any hook the
//!   person already has;
//! - [`remote`] and [`host`]: a repository's web home suggested from its
//!   `origin` remote, and the links to commits, branches, comparisons and
//!   pull requests there;
//! - [`repo`]: the git commands themselves.

pub mod branch;
pub mod hooks;
pub mod host;
pub mod keys;
pub mod message;
pub mod remote;
pub mod repo;
pub mod scratch;

pub use branch::{BranchParts, DEFAULT_TEMPLATE, TemplateError, branch_name, check_template};
pub use host::{HostKind, WebHost, pull_refs};
pub use keys::{Mention, find_keys, keyword_mentions};
pub use remote::web_base_from_remote;
pub use repo::{Git, GitError};
