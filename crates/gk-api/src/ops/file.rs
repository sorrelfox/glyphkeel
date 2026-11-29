// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Attached files.
//!
//! A file is attached to a task, a comment or a wiki page, and named by the
//! attachment's ID. The same content attached twice is stored once. Its type
//! is read from its bytes, never taken from its name.
//!
//! A file has versions, numbered from 1. Uploading a new version keeps the
//! earlier ones; the current version is what the file shows, a card's cover
//! uses and search finds. Restoring an earlier version adds it again as a
//! new current version, so no version is ever lost by it. The workspace
//! keeps at most `file_versions_max` versions of each file: older ones go
//! to the trash.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::catalog::{Exposure, Meta, OpDescriptor, OpKind, Safety};
use crate::ops::common::Actor;

/// What a file holds, which decides how it is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FileKind {
    /// A picture shown inline.
    Image,
    /// Text in UTF-8.
    Text,
    /// A program or script: only ever saved, never opened or shown.
    Executable,
    /// Anything else.
    Other,
}

/// One attached file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Attachment {
    /// The attachment's ID.
    pub id: String,
    /// The file name.
    pub name: String,
    /// The media type, read from the content.
    pub mime: String,
    /// What it holds.
    pub kind: FileKind,
    /// The size in bytes.
    pub size: u64,
    /// The content's SHA-256.
    pub sha256: String,
    /// An image's width in pixels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    /// An image's height in pixels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    /// The task's key; empty for a file on a wiki page.
    pub task: String,
    /// The comment's ID, for a file attached to a comment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    /// The wiki page's ID, for a file attached to a page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
    /// The project's key, for a file attached to a wiki page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    /// Who attached it.
    pub added_by: Actor,
    /// When it was attached (RFC 3339, UTC).
    pub created_at: String,
    /// Whether it is chosen as its task's cover on the board.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub cover: bool,
    /// The number of the current version; left out for the first.
    #[serde(default = "first", skip_serializing_if = "is_first")]
    pub version: u32,
    /// How many versions it has outside the trash; left out when it has
    /// one.
    #[serde(default = "first", skip_serializing_if = "is_first")]
    pub versions: u32,
    /// When the current version was uploaded (RFC 3339, UTC); left out for
    /// the first version, which is `created_at`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version_at: Option<String>,
}

const fn first() -> u32 {
    1
}

#[allow(clippy::trivially_copy_pass_by_ref)]
const fn is_first(n: &u32) -> bool {
    *n <= 1
}

/// One version of an attached file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FileVersion {
    /// The version's ID; it names the version in the trash.
    pub id: String,
    /// Its number, from 1.
    pub number: u32,
    /// Whether it is the current version.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub current: bool,
    /// The media type, read from the content.
    pub mime: String,
    /// What it holds.
    pub kind: FileKind,
    /// The size in bytes.
    pub size: u64,
    /// The content's SHA-256.
    pub sha256: String,
    /// An image's width in pixels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    /// An image's height in pixels.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
    /// Who uploaded it.
    pub added_by: Actor,
    /// When it was uploaded (RFC 3339, UTC).
    pub created_at: String,
}

/// An attached file's versions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FileVersions {
    /// The file, as its current version.
    pub file: Attachment,
    /// Its versions outside the trash, newest first.
    pub versions: Vec<FileVersion>,
    /// The most versions the workspace keeps of a file.
    pub keep: u32,
}

/// A new version of an attached file: from a local path, or as Base64
/// data.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FileUploadVersionInput {
    /// The attachment's ID.
    pub attachment: String,
    /// The path of a local file to read. For agents, a plain name is a file
    /// in the workspace's `exports` folder; other paths must be inside a
    /// folder agents may use.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// The content as Base64, instead of `path`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data_base64: Option<String>,
    /// Your own ID for this request; repeating it within 24 hours returns
    /// the first answer instead of uploading again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_request_id: Option<String>,
}

/// Names one version of an attached file.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FileVersionRef {
    /// The attachment's ID.
    pub attachment: String,
    /// The version's number.
    pub version: u32,
}

/// What a change to a file's versions did, with the history group.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FileVersionChange {
    /// The file, as its current version now.
    pub file: Attachment,
    /// The version made, or the one deleted; left out when nothing
    /// changed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<FileVersion>,
    /// Whether the content was the same as the current version's, so no
    /// version was made.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub unchanged: bool,
    /// The oldest versions moved to the trash to keep at most
    /// `file_versions_max` of them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pruned: Vec<FileVersion>,
    /// The history group, for revert and Undo; left out when nothing
    /// changed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
}

/// A file to attach: from a local path, or as Base64 data with a name.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FileAttachInput {
    /// The task to attach it to: its key or ID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub task: Option<String>,
    /// The comment to attach it to: its ID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    /// The wiki page to attach it to: its title (any case), slug or ID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
    /// The page's project (key or ID); needed unless `page` is an ID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    /// The path of a local file to read. For agents, a plain name is a file
    /// in the workspace's `exports` folder; other paths must be inside a
    /// folder agents may use.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// The file name; default: the path's last part.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The content as Base64, instead of `path`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data_base64: Option<String>,
    /// When a file of the same name is attached to the same task, comment
    /// or page already, upload this as its new version instead of
    /// attaching a second file. Content the same as its current version
    /// changes nothing.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub as_version: bool,
    /// Your own ID for this request; repeating it within 24 hours returns
    /// the first answer instead of attaching the file again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_request_id: Option<String>,
}

/// Names one attached file.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FileRef {
    /// The attachment's ID.
    pub attachment: String,
}

/// Names an attached file, and one of its versions.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FileReadInput {
    /// The attachment's ID.
    pub attachment: String,
    /// The number of the version to read; left out: the current one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<u32>,
}

/// An attached file's content.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FileContent {
    /// The file, as the version read: its `version`, size, type and hash
    /// are that version's.
    pub file: Attachment,
    /// The file's versions outside the trash, newest first; left out when
    /// it has only one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub versions: Vec<FileVersion>,
    /// The text, for a text file (at most 256 KB).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// The content as Base64, for an image (at most 5 MB).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data_base64: Option<String>,
    /// Whether the text was cut at the limit.
    #[serde(default)]
    pub truncated: bool,
    /// Why no content is given, for other files and large images.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// A thumbnail of an attached image.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Thumbnail {
    /// The attachment's ID.
    pub attachment: String,
    /// The thumbnail's file in the workspace's cache.
    pub path: String,
    /// Its media type: `image/png`.
    pub mime: String,
    /// Its width in pixels.
    pub width: u32,
    /// Its height in pixels.
    pub height: u32,
}

/// A file attached or deleted, with the history group of the change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FileChange {
    /// The file.
    pub file: Attachment,
    /// Whether it is in the trash now.
    #[serde(default)]
    pub deleted: bool,
    /// Whether it was uploaded as a new version of a file attached already
    /// (`as_version`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub new_version: bool,
    /// Whether, as a new version, its content was the same as the current
    /// version's, so nothing changed.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub unchanged: bool,
    /// The history group, for revert and Undo; left out when nothing
    /// changed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
}

/// Which image a task's board card shows as its cover.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FileCoverInput {
    /// The task: its key or ID.
    pub task: String,
    /// The image attached to the task itself to show, by its ID; left out
    /// to choose none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attachment: Option<String>,
}

/// A task's cover after a change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FileCoverChange {
    /// The task's key.
    pub task: String,
    /// The chosen cover; left out when none is chosen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cover: Option<Attachment>,
    /// The history group, for revert and Undo; left out when nothing
    /// changed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
}

op!(
    /// An attached file's details.
    FileGet,
    "file.get",
    FileRef,
    Attachment
);
op!(
    /// An attached file's content.
    FileRead,
    "file.read",
    FileReadInput,
    FileContent
);
op!(
    /// Attaches a file.
    FileAttach,
    "file.attach",
    FileAttachInput,
    FileChange
);
op!(
    /// An attached file to the trash.
    FileDelete,
    "file.delete",
    FileRef,
    FileChange
);
op!(
    /// Chooses the image a task's board card shows as its cover.
    FileCover,
    "file.cover",
    FileCoverInput,
    FileCoverChange
);
op!(
    /// An attached file's versions.
    FileVersionList,
    "file.versions",
    FileRef,
    FileVersions
);
op!(
    /// Uploads a new version of an attached file.
    FileUploadVersion,
    "file.upload_version",
    FileUploadVersionInput,
    FileVersionChange
);
op!(
    /// Makes an earlier version of an attached file current again.
    FileRestoreVersion,
    "file.restore_version",
    FileVersionRef,
    FileVersionChange
);
op!(
    /// Deletes one earlier version of an attached file for good.
    FileDeleteVersion,
    "file.delete_version",
    FileVersionRef,
    FileVersionChange
);
op!(
    /// A thumbnail of an attached image.
    FileThumbnail,
    "file.thumbnail",
    FileRef,
    Thumbnail
);

/// No input.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FileIndexInput {}

/// How far reading the text inside attached files has come, for search.
/// Counted by file content: the same file attached twice counts once.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FileIndexStatus {
    /// The files in use.
    pub files: u64,
    /// The files read so far, with or without text.
    pub read: u64,
    /// The files waiting to be read; the program holding the background
    /// jobs reads them a few at a time.
    pub waiting: u64,
    /// The files whose text search finds.
    pub with_text: u64,
    /// The files of a kind that is read (text, PDF, Office) that gave no
    /// text: scanned, encrypted, damaged, too large or refused as unsafe.
    pub skipped: u64,
}

op!(
    /// How far reading the text inside attached files has come.
    FileIndexGet,
    "file.index_status",
    FileIndexInput,
    FileIndexStatus
);
op!(
    /// Reads the text inside every attached file again.
    FileReindex,
    "file.reindex",
    FileIndexInput,
    FileIndexStatus
);

pub(crate) const FILE_GET: OpDescriptor = OpDescriptor::of::<FileGet>(Meta {
    summary: "An attached file's name, type, size and owner.",
    kind: OpKind::Query,
    safety: Safety::Read,
    exposure: Exposure::Data,
    cli: Some("file show <attachment>"),
    input_name: "FileRef",
    output_name: "Attachment",
});

pub(crate) const FILE_READ: OpDescriptor = OpDescriptor::of::<FileRead>(Meta {
    summary: "An attached file's content: text for text files, Base64 for images, otherwise only its details.",
    kind: OpKind::Query,
    safety: Safety::Read,
    exposure: Exposure::Data,
    cli: Some("file cat <attachment>"),
    input_name: "FileReadInput",
    output_name: "FileContent",
});

pub(crate) const FILE_VERSIONS: OpDescriptor = OpDescriptor::of::<FileVersionList>(Meta {
    summary: "An attached file's versions outside the trash, newest first: number, size, type, who uploaded each and when.",
    kind: OpKind::Query,
    safety: Safety::Read,
    exposure: Exposure::Data,
    cli: Some("file versions <attachment>"),
    input_name: "FileRef",
    output_name: "FileVersions",
});

pub(crate) const FILE_UPLOAD_VERSION: OpDescriptor = OpDescriptor::of::<FileUploadVersion>(Meta {
    summary: "Upload a new version of an attached file, from a local file or Base64 data; the earlier versions are kept, the oldest beyond the workspace's file_versions_max go to the trash, and content the same as the current version changes nothing.",
    kind: OpKind::Command,
    safety: Safety::Write,
    exposure: Exposure::Data,
    cli: Some("file upload-version <attachment>"),
    input_name: "FileUploadVersionInput",
    output_name: "FileVersionChange",
});

pub(crate) const FILE_RESTORE_VERSION: OpDescriptor = OpDescriptor::of::<FileRestoreVersion>(
    Meta {
        summary: "Make an earlier version of an attached file current again, as a new version: no version is lost.",
        kind: OpKind::Command,
        safety: Safety::Write,
        exposure: Exposure::Data,
        cli: Some("file restore-version <attachment> <version>"),
        input_name: "FileVersionRef",
        output_name: "FileVersionChange",
    },
);

pub(crate) const FILE_DELETE_VERSION: OpDescriptor = OpDescriptor::of::<FileDeleteVersion>(Meta {
    summary: "Delete one earlier version of an attached file for good, with its content when nothing else uses it. The current version can't be deleted. Can't be undone.",
    kind: OpKind::Command,
    safety: Safety::Permanent,
    exposure: Exposure::Data,
    cli: Some("file delete-version <attachment> <version>"),
    input_name: "FileVersionRef",
    output_name: "FileVersionChange",
});

pub(crate) const FILE_ATTACH: OpDescriptor = OpDescriptor::of::<FileAttach>(Meta {
    summary: "Attach a local file, or Base64 data with a name, to a task, a comment or a wiki page.",
    kind: OpKind::Command,
    safety: Safety::Write,
    exposure: Exposure::Data,
    cli: Some("file attach"),
    input_name: "FileAttachInput",
    output_name: "FileChange",
});

pub(crate) const FILE_DELETE: OpDescriptor = OpDescriptor::of::<FileDelete>(Meta {
    summary: "Move an attached file to the trash.",
    kind: OpKind::Command,
    safety: Safety::Trash,
    exposure: Exposure::Data,
    cli: Some("file delete <attachment>"),
    input_name: "FileRef",
    output_name: "FileChange",
});

pub(crate) const FILE_COVER: OpDescriptor = OpDescriptor::of::<FileCover>(Meta {
    summary: "Choose the PNG, JPEG, GIF or WebP image attached to a task that its board card shows as its cover, or choose none; boards show covers when their layout's covers setting is on.",
    kind: OpKind::Command,
    safety: Safety::Write,
    exposure: Exposure::Data,
    cli: Some("file cover <task>"),
    input_name: "FileCoverInput",
    output_name: "FileCoverChange",
});

pub(crate) const FILE_THUMBNAIL: OpDescriptor = OpDescriptor::of::<FileThumbnail>(Meta {
    summary: "A small PNG of an attached PNG, JPEG, GIF or WebP image, at most 256 pixels wide and high, from the workspace's cache; made when the image is attached, and again when the cache has lost it.",
    kind: OpKind::Query,
    safety: Safety::Read,
    exposure: Exposure::App {
        reason: "It gives a path in the workspace's cache, which the app serves to its pages; agents and the command line read images with file.read.",
    },
    cli: None,
    input_name: "FileRef",
    output_name: "Thumbnail",
});

pub(crate) const FILE_INDEX_STATUS: OpDescriptor = OpDescriptor::of::<FileIndexGet>(Meta {
    summary: "How far reading the text inside attached files for search has come: files in use, read, waiting, with text and skipped.",
    kind: OpKind::Query,
    safety: Safety::Read,
    exposure: Exposure::App {
        reason: "Upkeep of the search index, shown in the app's preferences; agents search the text with search.query.",
    },
    cli: None,
    input_name: "FileIndexInput",
    output_name: "FileIndexStatus",
});

pub(crate) const FILE_REINDEX: OpDescriptor = OpDescriptor::of::<FileReindex>(Meta {
    summary: "Read the text inside every attached file again, in the background, keeping the text found so far until each file is read.",
    kind: OpKind::Command,
    safety: Safety::Write,
    exposure: Exposure::App {
        reason: "Upkeep of the search index, started from the app's preferences; it changes no data of the workspace.",
    },
    cli: None,
    input_name: "FileIndexInput",
    output_name: "FileIndexStatus",
});
