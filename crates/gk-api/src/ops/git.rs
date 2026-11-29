// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Local git repositories linked to a project, and the commits that
//! mention its tasks.
//!
//! The person links one or more repositories on this computer to a
//! project; agents can read the setting but never change it. The workspace
//! keeps each linked repository's name and web home, and the commits read
//! from it; the repository's folder is this computer's own setting, kept
//! in the person's settings file, so another computer or an imported
//! workspace never reads it: there, the person chooses the folder again. A scan reads
//! the history of every local branch with the `git` program and keeps the
//! commits whose messages mention task keys (current or old ones): their
//! hash, subject, message, author, date and branches, never code. Nothing
//! is fetched or pushed, and no forge is contacted: a repository may name
//! its web home (Forgejo, Gitea, GitLab or GitHub, with its base URL), and
//! links to its pages are then only built as URLs.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::catalog::{Exposure, Meta, OpDescriptor, OpKind, Safety};
use crate::ops::common::Actor;

/// The longest path of a repository, in characters.
pub const REPOSITORY_PATH_MAX: usize = 4096;
/// The most repositories a project links.
pub const REPOSITORIES_MAX: usize = 20;

/// The kind of a repository's web home. Gitea and Forgejo share their URL
/// scheme.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum WebKind {
    /// Forgejo, which Codeberg runs.
    Forgejo,
    /// Gitea.
    Gitea,
    /// GitLab.
    Gitlab,
    /// GitHub.
    Github,
}

impl WebKind {
    /// The name as stored.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Forgejo => "forgejo",
            Self::Gitea => "gitea",
            Self::Gitlab => "gitlab",
            Self::Github => "github",
        }
    }

    /// The kind stored as `name`.
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        [Self::Forgejo, Self::Gitea, Self::Gitlab, Self::Github]
            .into_iter()
            .find(|k| k.as_str() == name)
    }
}

/// A repository's web home.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WebHome {
    /// The kind of host.
    pub kind: WebKind,
    /// The repository's address there, `https://codeberg.org/owner/repo`.
    pub base: String,
}

/// A repository linked to a project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Repository {
    /// The link's ID.
    pub id: String,
    /// The project's key.
    pub project: String,
    /// Its name, from its folder's name when it was linked.
    pub name: String,
    /// Its folder on this computer; left out when it has none here (it was
    /// linked on another computer, or the workspace came from an archive).
    /// Scans read only repositories with a folder here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Its web home, when one is set; links to commits, branches and pull
    /// requests are built from it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub web: Option<WebHome>,
    /// The web address its `origin` remote suggests, read from the
    /// repository's configuration at the last scan; left out when there
    /// is none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_web_base: Option<String>,
    /// The branch work starts from, as of the last scan.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_branch: Option<String>,
    /// When it was last scanned (RFC 3339); left out before the first
    /// scan.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scanned_at: Option<String>,
    /// Why the last scan failed; left out when it worked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scan_error: Option<String>,
    /// How many of its commits mention tasks.
    pub commits: u64,
    /// Who linked it.
    pub created_by: Actor,
    /// When it was linked (RFC 3339).
    pub created_at: String,
    /// When its setting last changed (RFC 3339).
    pub updated_at: String,
}

/// Which project's git setting.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GitGetInput {
    /// The project (key or ID).
    pub project: String,
}

/// A project's git setting: its repositories and its branch names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GitSettings {
    /// The project's key.
    pub project: String,
    /// The project's own branch name template; left out when it uses the
    /// default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branch_template: Option<String>,
    /// The template in effect: the project's, else `{type}/{key}-{slug}`.
    /// `glyphkeel start` uses the repository's `glyphkeel.branchTemplate`
    /// git setting before it.
    pub template: String,
    /// The repositories, in the order they were linked.
    pub repositories: Vec<Repository>,
}

/// A repository to link to a project.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RepositoryAddInput {
    /// The project (key or ID).
    pub project: String,
    /// A folder inside the repository's working tree; its top folder is
    /// kept, as this computer's setting.
    pub path: String,
    /// The kind of its web home; with `web_base`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub web_kind: Option<WebKind>,
    /// Its address there (`https://…`); with `web_kind`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub web_base: Option<String>,
}

/// A repository setting that can be cleared.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RepositoryField {
    /// The web home: no more links.
    Web,
}

/// Changes to a linked repository; fields left out keep their value.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RepositoryUpdateInput {
    /// The project (key or ID).
    pub project: String,
    /// The repository: its ID, its name or its folder here.
    pub repository: String,
    /// Its folder on this computer (for one linked elsewhere, or moved);
    /// when it had another one here, its index of commits starts again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// The kind of its web home.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub web_kind: Option<WebKind>,
    /// Its address there (`https://…`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub web_base: Option<String>,
    /// Settings to clear.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub clear: Vec<RepositoryField>,
}

/// One linked repository.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RepositoryRef {
    /// The project (key or ID).
    pub project: String,
    /// The repository: its ID, its name or its folder here.
    pub repository: String,
}

/// A linked repository after a change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RepositoryChange {
    /// The repository after the change (before it, when removed).
    pub repository: Repository,
    /// Whether the link was removed; its commits went with it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub removed: bool,
    /// The history group, for revert and Undo; left out when nothing
    /// changed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
}

/// A project's branch name template.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BranchTemplateInput {
    /// The project (key or ID).
    pub project: String,
    /// The template: `{key}` (`TM-41`) and any of `{type}` (`feature`),
    /// `{slug}` (the title, `login-form`), `{project}` (`TM`) and
    /// `{number}` (`41`). Empty or left out: the default,
    /// `{type}/{key}-{slug}`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template: Option<String>,
}

/// A project's git setting after a change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GitSettingsChange {
    /// The setting after the change.
    pub settings: GitSettings,
    /// The history group, for revert and Undo; left out when nothing
    /// changed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
}

/// Which repositories to scan.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GitScanInput {
    /// Only this project's repositories (key or ID); left out: every
    /// project's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    /// Only the repository whose folder here is this one (or holds it), or
    /// with this ID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repository: Option<String>,
    /// Read the whole history again, not only what is new: for commits
    /// that mention a project made after they were first read.
    #[serde(default)]
    pub full: bool,
}

/// What scanning one repository found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ScannedRepository {
    /// The repository's ID.
    pub id: String,
    /// Its project's key.
    pub project: String,
    /// Its name.
    pub name: String,
    /// Its folder here; left out when it has none on this computer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// The commits mentioning tasks this scan added.
    pub new_commits: u64,
    /// The commits mentioning tasks it holds now.
    pub commits: u64,
    /// Why it could not be read (no folder on this computer, for one);
    /// left out when it was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// What a scan did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GitScan {
    /// The repositories scanned.
    pub items: Vec<ScannedRepository>,
    /// How many commits mentioning tasks were added in all.
    pub new_commits: u64,
    /// The `git` program could not be started on this computer: no
    /// repository was read, and each one's `error` says so. Left out when
    /// git ran.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub git_missing: bool,
}

/// Which task's commits.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct GitCommitsInput {
    /// The task: its key or ID.
    pub task: String,
    /// The most commits to return, newest first; default 50, at most 200.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

/// A pull request (merge request on GitLab) that a commit message or a
/// branch name mentions as `#123` or `!123`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PullRef {
    /// Its number.
    pub number: u32,
    /// Its page, when the repository has a web home.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// A commit that mentions a task.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Commit {
    /// Its full hash.
    pub hash: String,
    /// Its first 10 characters.
    pub short_hash: String,
    /// The message's first line.
    pub subject: String,
    /// The author's name.
    pub author: String,
    /// When it was committed (RFC 3339).
    pub committed_at: String,
    /// The local branches it is on, as of the last scan.
    pub branches: Vec<String>,
    /// The repository's ID.
    pub repository: String,
    /// The repository's name.
    pub repository_name: String,
    /// Its page, when the repository has a web home.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// The pull requests its message mentions.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pulls: Vec<PullRef>,
}

/// A branch of a task in one repository.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TaskBranch {
    /// The repository's ID.
    pub repository: String,
    /// The repository's name.
    pub repository_name: String,
    /// The branch's name.
    pub name: String,
    /// Whether the repository had it at the last scan; `false` for the
    /// name the template gives that isn't there yet.
    pub exists: bool,
    /// Its page, when the repository has a web home.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Its comparison with the default branch, when the repository has a
    /// web home and the default branch is known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compare_url: Option<String>,
    /// The pull requests its name mentions.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pulls: Vec<PullRef>,
}

/// The commits and branches of a task, from the repositories linked to any
/// project, as of their last scan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TaskCommits {
    /// The task's key.
    pub task: String,
    /// The branch name its project's template gives.
    pub branch: String,
    /// The commits mentioning it (current or old key), newest first.
    pub commits: Vec<Commit>,
    /// How many there are, also beyond `limit`.
    pub total: u64,
    /// Its branches in the repositories of its project: those whose name
    /// mentions its key, and the template's name in each.
    pub branches: Vec<TaskBranch>,
}

op!(
    /// A project's git setting.
    GitGet,
    "git.get",
    GitGetInput,
    GitSettings
);
op!(
    /// Links a repository to a project.
    RepositoryAdd,
    "git.repo_add",
    RepositoryAddInput,
    RepositoryChange
);
op!(
    /// Changes a linked repository.
    RepositoryUpdate,
    "git.repo_update",
    RepositoryUpdateInput,
    RepositoryChange
);
op!(
    /// Removes a linked repository.
    RepositoryRemove,
    "git.repo_remove",
    RepositoryRef,
    RepositoryChange
);
op!(
    /// Sets a project's branch name template.
    BranchTemplateSet,
    "git.branch_template",
    BranchTemplateInput,
    GitSettingsChange
);
op!(
    /// Scans linked repositories for commits mentioning tasks.
    GitScanOp,
    "git.scan",
    GitScanInput,
    GitScan
);
op!(
    /// A task's commits and branches.
    GitCommits,
    "git.commits",
    GitCommitsInput,
    TaskCommits
);

const PERSON_ONLY: &str = "Which folders of this computer are read is the person's choice: agents work in checkouts of their own and must not point the app at others.";

pub(crate) const GIT_GET: OpDescriptor = OpDescriptor::of::<GitGet>(Meta {
    summary: "A project's git setting: the local repositories linked to it, with their web home and last scan, and its branch name template.",
    kind: OpKind::Query,
    safety: Safety::Read,
    exposure: Exposure::Data,
    cli: Some("git show <project>"),
    input_name: "GitGetInput",
    output_name: "GitSettings",
});

pub(crate) const REPOSITORY_ADD: OpDescriptor = OpDescriptor::of::<RepositoryAdd>(Meta {
    summary: "Link a git repository on this computer to a project, so its commits that mention tasks are shown with them.",
    kind: OpKind::Command,
    safety: Safety::Write,
    exposure: Exposure::App {
        reason: PERSON_ONLY,
    },
    cli: Some("git repo add <project>"),
    input_name: "RepositoryAddInput",
    output_name: "RepositoryChange",
});

pub(crate) const REPOSITORY_UPDATE: OpDescriptor = OpDescriptor::of::<RepositoryUpdate>(Meta {
    summary: "Change a linked repository's folder or its web home (Forgejo, Gitea, GitLab or GitHub, and its address).",
    kind: OpKind::Command,
    safety: Safety::Write,
    exposure: Exposure::App {
        reason: PERSON_ONLY,
    },
    cli: Some("git repo update <project>"),
    input_name: "RepositoryUpdateInput",
    output_name: "RepositoryChange",
});

pub(crate) const REPOSITORY_REMOVE: OpDescriptor = OpDescriptor::of::<RepositoryRemove>(Meta {
    summary: "Unlink a repository from a project; the commits read from it are forgotten. The repository itself is not touched.",
    kind: OpKind::Command,
    safety: Safety::Write,
    exposure: Exposure::App {
        reason: PERSON_ONLY,
    },
    cli: Some("git repo remove <project>"),
    input_name: "RepositoryRef",
    output_name: "RepositoryChange",
});

pub(crate) const BRANCH_TEMPLATE: OpDescriptor = OpDescriptor::of::<BranchTemplateSet>(Meta {
    summary: "Set the template of a project's branch names, such as {type}/{key}-{slug}; without one, the default.",
    kind: OpKind::Command,
    safety: Safety::Write,
    exposure: Exposure::App {
        reason: PERSON_ONLY,
    },
    cli: Some("git branch-template <project>"),
    input_name: "BranchTemplateInput",
    output_name: "GitSettingsChange",
});

pub(crate) const GIT_SCAN: OpDescriptor = OpDescriptor::of::<GitScanOp>(Meta {
    summary: "Read the linked repositories' new commits on every local branch and keep those that mention tasks. Runs git locally; nothing is fetched.",
    kind: OpKind::Command,
    safety: Safety::Write,
    exposure: Exposure::Data,
    cli: Some("git scan"),
    input_name: "GitScanInput",
    output_name: "GitScan",
});

pub(crate) const GIT_COMMITS: OpDescriptor = OpDescriptor::of::<GitCommits>(Meta {
    summary: "A task's commits from the linked repositories, newest first, and its branches, with links when a repository has a web home.",
    kind: OpKind::Query,
    safety: Safety::Read,
    exposure: Exposure::Data,
    cli: Some("git commits <task>"),
    input_name: "GitCommitsInput",
    output_name: "TaskCommits",
});
