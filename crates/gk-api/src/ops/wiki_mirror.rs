// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Mirroring a project's wiki into a folder of Markdown files ("docs as
//! code"), for example the `docs` folder of a repository.
//!
//! Every page is a `<slug>.md` file with front matter (`title`, `id`,
//! `parent`, `updated`), the pages inside it in a folder of the same name,
//! and the files attached to the pages in `files/`. Wiki links become
//! relative links between the files. Each page change writes the files
//! again; only files the mirror wrote itself are ever replaced or removed.
//!
//! Two-way, edits to the files are read back as new revisions of their
//! pages, merged with edits made in the app meanwhile; when both changed
//! the same lines, the file's text is kept as a conflict copy of the page.
//! A file deleted outside moves its page to the trash only when the person
//! confirms it. New Markdown files become new pages.
//!
//! The folder is a place on one computer: it is the person's own setting
//! there, not the workspace's, so another computer opening the same
//! workspace, or a copy of it, writes nowhere until its person chooses a
//! folder. The program never runs version control: committing the files is
//! the person's business. Only the person chooses the folder, so these
//! operations are not offered to agents.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::catalog::{Exposure, Meta, OpDescriptor, OpKind, Safety};
use crate::ops::wiki::WikiPageRef;

/// Why agents can't reach the mirror's operations.
const REASON: &str = "The folder is on the person's computer, outside the workspace and outside the folders agents may use: only the person chooses it and starts writing or reading it.";

/// A project's mirror: where it is and how it stands.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WikiMirror {
    /// The project's key.
    pub project: String,
    /// The folder the wiki is mirrored to; left out when it isn't.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder: Option<String>,
    /// Whether edits to the files are read back into the wiki.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub two_way: bool,
    /// When the folder was last brought in step (RFC 3339, UTC).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub synced_at: Option<String>,
    /// Why the last attempt failed, if it did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// How many files the mirror keeps.
    pub files: u64,
    /// Pages whose file was edited outside while the page changed too:
    /// they hold a conflict copy to resolve, and their file is left alone
    /// until it is resolved.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub conflicts: Vec<WikiPageRef>,
    /// Pages whose file was deleted outside: confirm with `wiki.sync` and
    /// `delete_missing` to move them to the trash, or `restore_missing` to
    /// write the files again.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub missing: Vec<WikiPageRef>,
}

/// A project whose mirror to read or stop.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WikiMirrorRef {
    /// The project: its key or ID.
    pub project: String,
}

/// Mirroring a project's wiki to a folder, or changing how.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WikiMirrorInput {
    /// The project: its key or ID.
    pub project: String,
    /// The folder: a path outside the workspace's own folder, created if it
    /// doesn't exist. Left out: the folder the mirror has already.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
    /// Also read edits to the files back into the wiki; left out, the
    /// folder is a copy that every page change writes again.
    #[serde(default)]
    pub two_way: bool,
    /// The workspace is encrypted and the files will not be: confirms that
    /// the pages may be written as plain text. Needed for an encrypted
    /// workspace.
    #[serde(default)]
    pub plain_files: bool,
}

/// Bringing a mirrored folder in step now.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WikiSyncInput {
    /// The project: its key or ID.
    pub project: String,
    /// Move the pages whose file was deleted outside to the trash.
    #[serde(default)]
    pub delete_missing: bool,
    /// Write the files deleted outside again, keeping their pages.
    #[serde(default)]
    pub restore_missing: bool,
}

/// What bringing a folder in step did.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct WikiSyncResult {
    /// The mirror afterwards.
    pub mirror: WikiMirror,
    /// Files written: new or changed pages and attachments.
    pub written: u64,
    /// Files removed because their page or attachment went or moved.
    pub removed: u64,
    /// Pages that got a new revision from their edited file.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub imported: Vec<WikiPageRef>,
    /// Pages made from new Markdown files.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub created: Vec<WikiPageRef>,
    /// Pages moved to the trash because their file was deleted outside.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub trashed: Vec<WikiPageRef>,
    /// Files in the folder the mirror didn't write that are where it would
    /// write: they are left alone, and their pages aren't written (paths
    /// in the folder).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blocked: Vec<String>,
}

op!(
    /// A project's mirror.
    WikiMirrorGet,
    "wiki.mirror.get",
    WikiMirrorRef,
    WikiMirror
);
op!(
    /// Mirror a wiki to a folder.
    WikiMirrorUpdate,
    "wiki.mirror.update",
    WikiMirrorInput,
    WikiSyncResult
);
op!(
    /// Stop mirroring a wiki.
    WikiMirrorRemove,
    "wiki.mirror.remove",
    WikiMirrorRef,
    WikiMirror
);
op!(
    /// Bring a mirrored folder in step.
    WikiSync,
    "wiki.sync",
    WikiSyncInput,
    WikiSyncResult
);

pub(crate) const WIKI_MIRROR_GET: OpDescriptor = OpDescriptor::of::<WikiMirrorGet>(Meta {
    summary: "Where a project's wiki is mirrored as Markdown files and how it stands: two-way or not, the last time it was in step, conflicts and files deleted outside.",
    kind: OpKind::Query,
    safety: Safety::Read,
    exposure: Exposure::App { reason: REASON },
    cli: Some("wiki mirror-status <project>"),
    input_name: "WikiMirrorRef",
    output_name: "WikiMirror",
});

pub(crate) const WIKI_MIRROR_UPDATE: OpDescriptor = OpDescriptor::of::<WikiMirrorUpdate>(Meta {
    summary: "Mirror a project's wiki to a folder of Markdown files, one per page with front matter, the tree as sub-folders and links as relative links; two-way, edits to the files come back as page revisions. Writes the folder at once.",
    kind: OpKind::Command,
    safety: Safety::App,
    exposure: Exposure::App { reason: REASON },
    cli: Some("wiki mirror <project>"),
    input_name: "WikiMirrorInput",
    output_name: "WikiSyncResult",
});

pub(crate) const WIKI_MIRROR_REMOVE: OpDescriptor = OpDescriptor::of::<WikiMirrorRemove>(Meta {
    summary: "Stop mirroring a project's wiki; the files written so far stay in the folder.",
    kind: OpKind::Command,
    safety: Safety::App,
    exposure: Exposure::App { reason: REASON },
    cli: Some("wiki unmirror <project>"),
    input_name: "WikiMirrorRef",
    output_name: "WikiMirror",
});

pub(crate) const WIKI_SYNC: OpDescriptor = OpDescriptor::of::<WikiSync>(Meta {
    summary: "Bring a project's mirrored folder in step now: two-way, read the edited, new and deleted files first; then write the pages that changed. For scripts and hooks; the app does it on its own.",
    kind: OpKind::Command,
    safety: Safety::App,
    exposure: Exposure::App { reason: REASON },
    cli: Some("wiki sync <project>"),
    input_name: "WikiSyncInput",
    output_name: "WikiSyncResult",
});
