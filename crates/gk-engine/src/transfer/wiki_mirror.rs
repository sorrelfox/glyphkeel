// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Mirroring a project's wiki into a folder of Markdown files ("docs as
//! code").
//!
//! ```text
//! <slug>.md                   a page: front matter, then its text
//! <slug>/<child-slug>.md      the pages inside it, the tree as folders
//! files/<file name>           the files the pages hold or link to
//! ```
//!
//! The files are what a Markdown export of the whole wiki writes (the same
//! paths, the same relative links), with front matter on each page:
//!
//! ```text
//! ---
//! title: "Release plan"
//! id: 019ab000-…
//! parent: 019ab000-…        (left out at the top)
//! updated: 2026-11-28T10:00:00.000Z
//! ---
//! ```
//!
//! Rules:
//! - Every page change writes the files again, after its commit, in the
//!   process that made it; so does `wiki.sync`. Only the files that differ
//!   are written, each to a temporary file first and then renamed.
//! - `wiki_mirror_files` keeps what the mirror last wrote or read at each
//!   path. A file the mirror didn't write is never replaced or removed: it
//!   is reported as blocking its page. A file the mirror wrote is removed
//!   when its page or attachment goes or moves, unless it was edited since.
//! - The folder is the person's; paths stay inside it: every name is
//!   checked, and nothing is written or read through a link.
//! - Two-way, the folder is read first: a file edited outside becomes a new
//!   revision of its page, saved as the person, based on the revision the
//!   file was written from, so the wiki's merge applies; when both sides
//!   changed the same lines, the file's text is kept as a conflict copy and
//!   the file is left alone until the conflict is resolved. A file deleted
//!   outside marks its page; the page goes to the trash only when the
//!   person confirms (`delete_missing`). A new Markdown file becomes a new
//!   page; one whose front matter names a page of the wiki is that page's.
//! - The folder, and whether it is two-way, are the person's own setting on
//!   this computer (`wiki_mirrors` in the personal settings, see
//!   [`MirrorSettings`]), never workspace data or history. The workspace
//!   keeps only each mirror's state, under the mirror's own ID: another
//!   computer opening the same workspace, a backup or an archive copy has
//!   no such setting and writes nowhere.
//! - The program never runs version control; committing is the person's.
//! - An encrypted workspace writes its pages as plain files only after the
//!   person confirmed it (`plain_files`).

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::io::{self, Read as _, Write as _};
use std::path::{Component, Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use gk_api::ops::description::SaveOutcome;
use gk_api::ops::wiki::{
    WikiChange, WikiCreate, WikiCreateInput, WikiDelete, WikiDeleteInput, WikiExportInput,
    WikiPageRef, WikiUpdate, WikiUpdateInput,
};
use gk_api::ops::wiki_mirror::{
    WikiMirror, WikiMirrorInput, WikiMirrorRef, WikiSyncInput, WikiSyncResult,
};
use gk_api::{Changed, ErrorCode, OpError};
use gk_core::{Id, fold};
use gk_store::rusqlite::{OptionalExtension, Transaction, params};

use super::source::safe_path;
use super::wiki_export;
use super::wiki_import::{decode, external, hidden, is_markdown, join, title_of, wiki_link};
use crate::context::Context;
use crate::engine::Engine;
use crate::failure::Failure;
use crate::messages;
use crate::ops::description::{self, Owner, WIKI_CONFLICTS_SQL};
use crate::ops::lookup::{self, b, id_at, opt_id_at};
use crate::ops::wiki;
use gk_store::{UserSettings, WikiMirrorSetting};
/// The folder attached files go to, as in an export.
const FILES_DIR: &str = "files";
/// The largest page file read back.
const MAX_MARKDOWN: u64 = 1 << 20;
/// The most entries a mirrored folder is looked through for.
const MAX_ENTRIES: usize = 20_000;
/// How often the background jobs look at two-way folders, in ms.
const WATCH_EVERY_MS: i64 = 10_000;

/// Where the person's mirrors (`wiki_mirrors` in the personal settings)
/// come from: the folder is a place on one computer, never workspace data.
#[derive(Debug, Clone)]
pub enum MirrorSettings {
    /// The person's own settings file, read again whenever needed. The
    /// programs choose it; the engine's default is [`Self::Memory`], so
    /// nothing reads or writes the person's file unasked.
    Personal,
    /// The `wiki_mirrors` of this settings file (tests, other embedders).
    File(PathBuf),
    /// Kept in memory for as long as the engine is open (the default).
    Memory(std::sync::Arc<Mutex<Vec<WikiMirrorSetting>>>),
}

impl Default for MirrorSettings {
    fn default() -> Self {
        Self::Memory(std::sync::Arc::default())
    }
}

impl MirrorSettings {
    fn file(&self) -> Option<PathBuf> {
        match self {
            Self::Personal => gk_store::user_settings_file(),
            Self::File(path) => Some(path.clone()),
            Self::Memory(_) => None,
        }
    }

    fn load(&self) -> Vec<WikiMirrorSetting> {
        match self {
            Self::Memory(kept) => kept.lock().unwrap_or_else(PoisonError::into_inner).clone(),
            other => other
                .file()
                .map(|f| UserSettings::load(&f).wiki_mirrors)
                .unwrap_or_default(),
        }
    }

    /// Changes the list with `change`, keeping everything else in the file.
    fn change(&self, change: impl FnOnce(&mut Vec<WikiMirrorSetting>)) -> io::Result<()> {
        match self {
            Self::Memory(kept) => {
                change(&mut kept.lock().unwrap_or_else(PoisonError::into_inner));
                Ok(())
            }
            other => {
                let file = other
                    .file()
                    .ok_or_else(|| io::Error::other("no folder for personal settings"))?;
                let mut settings = UserSettings::load(&file);
                change(&mut settings.wiki_mirrors);
                settings.save(&file)
            }
        }
    }
}

/// This process's mirroring: where the person's mirrors are kept, one sync
/// at a time, and what the background jobs last saw in each two-way folder.
#[derive(Debug, Default)]
pub(crate) struct Mirrors {
    source: MirrorSettings,
    busy: Mutex<()>,
    seen: Mutex<HashMap<Id, u64>>,
    last_watch: Mutex<Option<i64>>,
}

impl Mirrors {
    pub(crate) fn new(source: MirrorSettings) -> Self {
        Self {
            source,
            ..Self::default()
        }
    }
}

/// A project's mirror on this computer, with what the workspace keeps of it.
#[derive(Debug, Clone)]
struct Config {
    /// The mirror's own ID, under which the workspace keeps its state.
    mirror: Id,
    project: Id,
    key: String,
    folder: PathBuf,
    two_way: bool,
    plain_files: bool,
    synced_at: Option<i64>,
    error: Option<String>,
}

/// What the mirror last wrote or read at one path.
#[derive(Debug, Clone)]
struct Row {
    path: String,
    page: Option<Id>,
    attachment: Option<Id>,
    revision: Option<Id>,
    sha256: String,
    size: u64,
    missing: bool,
}

/// One file the wiki wants in the folder.
struct Wanted {
    path: String,
    page: Option<Id>,
    attachment: Option<Id>,
    revision: Option<Id>,
    /// A page's file: its text with front matter.
    text: Option<String>,
    /// An attachment: its stored content.
    sha256: String,
    /// A page with open conflict copies.
    conflicted: bool,
}

// ---------------------------------------------------------------------
// The stored mirror

/// The mirror `entry` with what the workspace keeps of it; `None` when its
/// project is gone.
fn config_of(tx: &Transaction<'_>, entry: &WikiMirrorSetting) -> Result<Option<Config>, Failure> {
    let (Ok(project), Ok(mirror)) = (entry.project.parse::<Id>(), entry.id.parse::<Id>()) else {
        return Ok(None);
    };
    let Some(key) = tx
        .query_row(
            "SELECT key FROM projects WHERE id = ?1 AND deleted_at IS NULL",
            [b(project)],
            |r| r.get::<_, String>(0),
        )
        .optional()?
    else {
        return Ok(None);
    };
    let (synced_at, error) = tx
        .query_row(
            "SELECT synced_at, sync_error FROM wiki_mirror_syncs WHERE mirror_id = ?1",
            [b(mirror)],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?
        .unwrap_or((None, None));
    Ok(Some(Config {
        mirror,
        project,
        key,
        folder: PathBuf::from(&entry.folder),
        two_way: entry.two_way,
        plain_files: entry.plain_files,
        synced_at,
        error,
    }))
}

fn rows_of(tx: &Transaction<'_>, mirror: Id) -> Result<Vec<Row>, Failure> {
    let mut stmt = tx.prepare_cached(
        "SELECT path, page_id, attachment_id, revision_id, sha256, size, missing
           FROM wiki_mirror_files WHERE mirror_id = ?1 ORDER BY path",
    )?;
    let rows = stmt
        .query_map([b(mirror)], |r| {
            Ok(Row {
                path: r.get(0)?,
                page: opt_id_at(r, 1)?,
                attachment: opt_id_at(r, 2)?,
                revision: opt_id_at(r, 3)?,
                sha256: r.get(4)?,
                size: u64::try_from(r.get::<_, i64>(5)?).unwrap_or(0),
                missing: r.get(6)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

/// The mirror as the operations show it.
fn status(tx: &Transaction<'_>, key: &str, config: Option<&Config>) -> Result<WikiMirror, Failure> {
    let Some(c) = config else {
        return Ok(WikiMirror {
            project: key.to_owned(),
            ..WikiMirror::default()
        });
    };
    let rows = rows_of(tx, c.mirror)?;
    let mut conflicts = Vec::new();
    let mut missing = Vec::new();
    let mut listed = HashSet::new();
    for row in &rows {
        let Some(id) = row.page else { continue };
        let Some(page) = wiki::by_id(tx, id)? else {
            continue;
        };
        if row.missing && c.two_way {
            missing.push(wiki::page_ref(&page));
        } else if c.two_way && listed.insert(id) && conflict_count(tx, id)? > 0 {
            conflicts.push(wiki::page_ref(&page));
        }
    }
    Ok(WikiMirror {
        project: key.to_owned(),
        folder: Some(c.folder.to_string_lossy().into_owned()),
        two_way: c.two_way,
        synced_at: c.synced_at.map(crate::time::rfc3339),
        error: c.error.clone(),
        files: rows.len() as u64,
        conflicts,
        missing,
    })
}

fn conflict_count(tx: &Transaction<'_>, page: Id) -> Result<i64, Failure> {
    Ok(tx.query_row(
        &format!("SELECT {WIKI_CONFLICTS_SQL} FROM wiki_pages p WHERE p.id = ?1"),
        [b(page)],
        |r| r.get(0),
    )?)
}

// ---------------------------------------------------------------------
// The folder: paths inside it, never through a link

fn io_error(e: &io::Error) -> String {
    e.to_string()
}

/// `rel` inside `root`, checked one name at a time: no name may be a link,
/// the folders on the way must be folders, and the last name a file when
/// it exists. With `create`, missing folders are made.
fn inside(root: &Path, rel: &str, create: bool) -> io::Result<PathBuf> {
    if !safe_path(rel) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, rel.to_owned()));
    }
    let parts: Vec<&str> = rel.split('/').collect();
    let mut at = root.to_path_buf();
    for (i, part) in parts.iter().enumerate() {
        at.push(part);
        let last = i + 1 == parts.len();
        match fs::symlink_metadata(&at) {
            Ok(m) if m.file_type().is_symlink() => {
                return Err(io::Error::other(format!("{rel}: a link")));
            }
            Ok(m) if !last && !m.is_dir() => {
                return Err(io::Error::other(format!("{rel}: not a folder")));
            }
            Ok(m) if last && !m.is_file() => {
                return Err(io::Error::other(format!("{rel}: not a file")));
            }
            Ok(_) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                if !last {
                    if !create {
                        return Err(e);
                    }
                    fs::create_dir(&at)?;
                    if fs::symlink_metadata(&at)?.file_type().is_symlink() {
                        return Err(io::Error::other(format!("{rel}: a link")));
                    }
                }
            }
            Err(e) => return Err(e),
        }
    }
    Ok(at)
}

/// Writes `bytes` to `rel` in `root`: a temporary file next to it first,
/// then renamed over it.
fn write_file(root: &Path, rel: &str, bytes: &mut dyn io::Read) -> io::Result<()> {
    let target = inside(root, rel, true)?;
    let name = target
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let temp = target.with_file_name(format!(".{name}.glyphkeel-new"));
    match fs::symlink_metadata(&temp) {
        Ok(_) => fs::remove_file(&temp)?,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    let result = (|| {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)?;
        io::copy(bytes, &mut file)?;
        file.flush()?;
        file.sync_all()?;
        fs::rename(&temp, &target)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

/// The content of `rel` in `root`, at most `limit` bytes; `None` when it
/// isn't there.
fn read_file(root: &Path, rel: &str, limit: u64) -> io::Result<Option<Vec<u8>>> {
    let path = match inside(root, rel, false) {
        Ok(p) => p,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    let file = match fs::File::open(&path) {
        Ok(f) => f,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    let mut out = Vec::new();
    file.take(limit + 1).read_to_end(&mut out)?;
    if out.len() as u64 > limit {
        return Err(io::Error::other(format!("{rel}: too large")));
    }
    Ok(Some(out))
}

/// The SHA-256 of `rel` in `root`, and its size; `None` when it isn't
/// there.
fn hash_file(root: &Path, rel: &str) -> io::Result<Option<(String, u64)>> {
    let path = match inside(root, rel, false) {
        Ok(p) => p,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    match fs::File::open(&path) {
        Ok(mut f) => {
            let stored = gk_store::sha256_reader(&mut f)?;
            Ok(Some((stored.sha256, stored.size)))
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

/// Removes `rel` from `root`, then the folders it leaves empty.
fn remove_file(root: &Path, rel: &str) -> io::Result<()> {
    let path = inside(root, rel, false)?;
    fs::remove_file(&path)?;
    let mut dir = path.parent().map(Path::to_path_buf);
    while let Some(d) = dir {
        if d == root || !d.starts_with(root) || fs::remove_dir(&d).is_err() {
            break;
        }
        dir = d.parent().map(Path::to_path_buf);
    }
    Ok(())
}

/// A file found in the folder.
#[derive(Debug, Clone, Copy)]
struct Found {
    size: u64,
    modified: u128,
}

/// The Markdown files in `root`, by path: hidden names, links and the
/// files folder left out.
fn scan(root: &Path) -> io::Result<BTreeMap<String, Found>> {
    let mut out = BTreeMap::new();
    let mut seen = 0usize;
    let mut stack = vec![(root.to_path_buf(), String::new(), 0usize)];
    while let Some((dir, prefix, depth)) = stack.pop() {
        for item in fs::read_dir(&dir)? {
            let item = item?;
            seen += 1;
            if seen > MAX_ENTRIES {
                return Err(io::Error::other("too many files"));
            }
            let Ok(name) = item.file_name().into_string() else {
                continue;
            };
            let rel = if prefix.is_empty() {
                name.clone()
            } else {
                format!("{prefix}/{name}")
            };
            if hidden(&name) || !safe_path(&rel) {
                continue;
            }
            let kind = item.file_type()?;
            if kind.is_symlink() {
                continue;
            }
            if kind.is_dir() {
                if !(prefix.is_empty() && name == FILES_DIR) && depth <= wiki::MAX_DEPTH as usize {
                    stack.push((item.path(), rel, depth + 1));
                }
                continue;
            }
            if kind.is_file() && is_markdown(&rel) {
                let meta = item.metadata()?;
                let modified = meta
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map_or(0, |d| d.as_nanos());
                out.insert(
                    rel,
                    Found {
                        size: meta.len(),
                        modified,
                    },
                );
            }
        }
    }
    Ok(out)
}

/// A quick fingerprint of what `scan` found: names, sizes and times.
fn fingerprint(found: &BTreeMap<String, Found>) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for (path, f) in found {
        path.hash(&mut h);
        f.size.hash(&mut h);
        f.modified.hash(&mut h);
    }
    h.finish()
}

/// Checks a folder the person chose for a mirror and makes it if needed;
/// answers its full path, links resolved.
fn check_folder(engine: &Engine, text: &str) -> Result<PathBuf, OpError> {
    let invalid =
        |id: &str, path: &str| messages::invalid_at("to", id, &[("path", path.to_owned())]);
    let text = text.trim();
    if text.is_empty() {
        return Err(invalid("wiki-mirror-folder-needed", text));
    }
    let given = std::path::absolute(text).map_err(|_| invalid("wiki-mirror-folder-bad", text))?;
    if given
        .components()
        .any(|c| matches!(c, Component::ParentDir))
    {
        return Err(invalid("wiki-mirror-folder-bad", text));
    }
    fs::create_dir_all(&given).map_err(|e| {
        messages::invalid_at(
            "to",
            "wiki-mirror-folder-unwritable",
            &[("path", text.to_owned()), ("error", io_error(&e))],
        )
    })?;
    let folder = fs::canonicalize(&given).map_err(|_| invalid("wiki-mirror-folder-bad", text))?;
    if !folder.is_dir() {
        return Err(invalid("wiki-mirror-folder-bad", text));
    }
    let root = engine.store().layout().root();
    let workspace = gk_store::canonical_path(root).unwrap_or_else(|_| root.to_path_buf());
    if folder.starts_with(&workspace) || workspace.starts_with(&folder) {
        return Err(invalid(
            "wiki-mirror-folder-workspace",
            &folder.display().to_string(),
        ));
    }
    Ok(folder)
}

// ---------------------------------------------------------------------
// Front matter

/// The front matter of a page's file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct FrontMatter {
    pub(super) title: Option<String>,
    pub(super) id: Option<String>,
    /// When the page last changed before the file was written (ms).
    pub(super) updated: Option<i64>,
}

/// `text` as a YAML string in double quotes.
fn quoted(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c.is_control() => out.push_str(&format!("\\u{:04X}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// A YAML scalar as written: quoted strings read, plain ones trimmed.
fn scalar(text: &str) -> String {
    let t = text.trim();
    if let Some(inner) = t.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
        let mut out = String::with_capacity(inner.len());
        let mut chars = inner.chars();
        while let Some(c) = chars.next() {
            if c != '\\' {
                out.push(c);
                continue;
            }
            match chars.next() {
                Some('u') => {
                    let hex: String = chars.by_ref().take(4).collect();
                    if let Some(c) = u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32) {
                        out.push(c);
                    }
                }
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some(other) => out.push(other),
                None => {}
            }
        }
        return out;
    }
    if let Some(inner) = t.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')) {
        return inner.replace("''", "'");
    }
    t.to_owned()
}

/// Splits a file's text into its front matter (`---` lines around
/// `key: value` lines, at the very start) and the rest; the blank line
/// after the front matter goes with it.
pub(super) fn split_front_matter(text: &str) -> (Option<FrontMatter>, &str) {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let Some(rest) = text
        .strip_prefix("---\n")
        .or_else(|| text.strip_prefix("---\r\n"))
    else {
        return (None, text);
    };
    let mut at = 0;
    let mut fm = FrontMatter::default();
    for line in rest.split_inclusive('\n') {
        let trimmed = line.trim_end_matches(['\n', '\r']);
        at += line.len();
        if trimmed == "---" || trimmed == "..." {
            let body = &rest[at..];
            let body = body
                .strip_prefix("\r\n")
                .or_else(|| body.strip_prefix('\n'))
                .unwrap_or(body);
            return (Some(fm), body);
        }
        if let Some((key, value)) = trimmed.split_once(':') {
            match key.trim() {
                "title" => fm.title = Some(scalar(value)).filter(|t| !t.trim().is_empty()),
                "id" => fm.id = Some(scalar(value)).filter(|t| !t.is_empty()),
                "updated" => {
                    fm.updated = scalar(value)
                        .parse::<jiff::Timestamp>()
                        .ok()
                        .map(jiff::Timestamp::as_millisecond);
                }
                _ => {}
            }
        }
    }
    (None, text)
}

/// A page's file: front matter, a blank line, its text.
fn with_front_matter(
    title: &str,
    id: Id,
    parent: Option<Id>,
    updated: i64,
    template: bool,
    body: &str,
) -> String {
    let mut out = String::with_capacity(body.len() + 160);
    out.push_str("---\n");
    out.push_str(&format!("title: {}\n", quoted(title)));
    out.push_str(&format!("id: {id}\n"));
    if let Some(p) = parent {
        out.push_str(&format!("parent: {p}\n"));
    }
    out.push_str(&format!("updated: {}\n", crate::time::rfc3339(updated)));
    if template {
        out.push_str("template: true\n");
    }
    out.push_str("---\n\n");
    out.push_str(body);
    out
}

// ---------------------------------------------------------------------
// Links: the wiki's as the files write them, and back

/// The characters a link's label escapes, read back.
fn unescape_label(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\'
            && let Some(&next) = chars.peek()
            && matches!(next, '[' | ']' | '\\')
        {
            out.push(next);
            chars.next();
            continue;
        }
        out.push(c);
    }
    out
}

/// A wiki link's label for a Markdown link's `text` to page `title` (and
/// `heading`): none when the text is what the export writes without one.
pub(super) fn label_for(text: &str, title: &str, heading: Option<&str>) -> Option<String> {
    let plain = unescape_label(text.trim());
    let written = match heading {
        Some(h) if title.is_empty() => h.to_owned(),
        Some(h) => format!("{title} § {h}"),
        None => title.to_owned(),
    };
    if plain == written || (heading.is_none() && plain == title) {
        return None;
    }
    super::wiki_import::label_of(text, title)
}

/// What the files of a mirror name: page files and attached files by path.
struct Names<'a> {
    pages: &'a HashMap<String, (Id, String)>,
    files: &'a HashMap<String, Id>,
}

/// A file's text (`path` in the folder) with its relative links turned back
/// into wiki links and links to attached files into the attachments.
fn to_wiki(
    tx: &Transaction<'_>,
    text: &str,
    path: &str,
    own: Option<Id>,
    names: &Names<'_>,
) -> Result<String, Failure> {
    let base = path.rfind('/').map_or("", |i| &path[..i]);
    let mut edits: Vec<(std::ops::Range<usize>, String)> = Vec::new();
    for span in gk_markdown::link_spans(text) {
        let url = span.url.trim();
        let label = &text[span.text.clone()];
        if let Some(fragment) = url.strip_prefix('#') {
            // A link to a heading of this page.
            if span.image || fragment.is_empty() {
                continue;
            }
            if let Some(h) = super::wiki_import::heading_for(text, fragment)
                && unescape_label(label.trim()) == h
            {
                edits.push((span.range.clone(), wiki_link("", Some(&h), None)));
            }
            continue;
        }
        if external(url) {
            continue;
        }
        let (target, fragment) = match url.split_once('#') {
            Some((p, f)) => (p, Some(f)),
            None => (url, None),
        };
        let Some(joined) = join(base, &decode(target)) else {
            continue;
        };
        if let Some((id, title)) = names.pages.get(&joined).filter(|_| !span.image) {
            let heading = match fragment {
                Some(f) if !f.is_empty() => {
                    let (body, _) = description::current_text(tx, Owner::Wiki(*id))?;
                    let source = if Some(*id) == own {
                        text
                    } else {
                        body.as_str()
                    };
                    super::wiki_import::heading_for(source, f)
                }
                _ => None,
            };
            let label = label_for(label, title, heading.as_deref());
            edits.push((
                span.range.clone(),
                wiki_link(title, heading.as_deref(), label.as_deref()),
            ));
        } else if let Some(file) = names.files.get(&joined) {
            edits.push((span.destination.clone(), format!("gk-file://{file}")));
        }
    }
    edits.sort_by_key(|(r, _)| r.start);
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    for (range, replacement) in edits {
        if range.start < at {
            continue;
        }
        out.push_str(&text[at..range.start]);
        out.push_str(&replacement);
        at = range.end;
    }
    out.push_str(&text[at..]);
    Ok(out)
}

// ---------------------------------------------------------------------
// What the wiki wants in the folder

fn wanted(
    tx: &Transaction<'_>,
    config: &Config,
    zone: &crate::time::Zone,
    now: i64,
) -> Result<Vec<Wanted>, Failure> {
    let input = WikiExportInput {
        project: Some(config.key.clone()),
        subpages: true,
        ..WikiExportInput::default()
    };
    let (pages, files, _) = wiki_export::read(tx, &input, zone, now)?;
    let mut out = Vec::with_capacity(pages.len() + files.len());
    for page in pages {
        let Some(id) = page.id else { continue };
        let Some(row) = wiki::by_id(tx, id)? else {
            continue;
        };
        let (updated, template): (i64, bool) = tx.query_row(
            "SELECT updated_at, is_template FROM wiki_pages WHERE id = ?1",
            [b(id)],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        let (_, revision) = description::current_text(tx, Owner::Wiki(id))?;
        let text = with_front_matter(&row.title, id, row.parent, updated, template, &page.body);
        out.push(Wanted {
            path: page.path,
            page: Some(id),
            attachment: None,
            revision,
            sha256: gk_store::sha256_hex(text.as_bytes()),
            text: Some(text),
            conflicted: conflict_count(tx, id)? > 0,
        });
    }
    for file in files {
        out.push(Wanted {
            path: file.path,
            page: None,
            attachment: Some(file.id),
            revision: None,
            text: None,
            sha256: file.sha256,
            conflicted: false,
        });
    }
    Ok(out)
}

// ---------------------------------------------------------------------
// The operations

impl Engine {
    fn mirror_lock(&self) -> std::sync::MutexGuard<'_, ()> {
        self.mirrors
            .busy
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// This computer's mirror of `project` in this workspace, if any.
    fn mirror_entry(&self, project: Id) -> Option<WikiMirrorSetting> {
        let workspace = self.env.workspace_id.to_string();
        let project = project.to_string();
        self.mirrors
            .source
            .load()
            .into_iter()
            .find(|m| m.workspace == workspace && m.project == project)
    }

    /// This computer's mirrors in this workspace.
    fn mirror_entries(&self) -> Vec<WikiMirrorSetting> {
        let workspace = self.env.workspace_id.to_string();
        self.mirrors
            .source
            .load()
            .into_iter()
            .filter(|m| m.workspace == workspace)
            .collect()
    }

    fn mirror_config(
        &self,
        ctx: &Context,
        project: &str,
    ) -> Result<(String, Id, Option<Config>), OpError> {
        let (key, id) = self
            .store()
            .read(|tx| {
                let _scope = crate::scope::enter(tx, ctx)?;
                let p = lookup::project(tx, "project", project)?;
                Ok::<_, Failure>((p.key.clone(), p.id))
            })
            .map_err(OpError::from)?;
        let config = match self.mirror_entry(id) {
            Some(entry) => self
                .store()
                .read(|tx| config_of(tx, &entry))
                .map_err(OpError::from)?,
            None => None,
        };
        Ok((key, id, config))
    }

    /// Where `input.project`'s wiki is mirrored on this computer and how it
    /// stands.
    pub fn wiki_mirror_get(
        &self,
        ctx: &Context,
        input: &WikiMirrorRef,
    ) -> Result<WikiMirror, OpError> {
        let (key, _, config) = self.mirror_config(ctx, &input.project)?;
        self.store()
            .read(|tx| status(tx, &key, config.as_ref()))
            .map_err(OpError::from)
    }

    /// Mirrors a project's wiki to a folder of this computer, or changes its
    /// mode, and writes the folder. The choice is the person's own setting,
    /// not the workspace's.
    pub fn wiki_mirror_update(
        &self,
        ctx: &Context,
        input: &WikiMirrorInput,
    ) -> Result<WikiSyncResult, OpError> {
        let (key, project, config) = self.mirror_config(ctx, &input.project)?;
        self.store()
            .read(|tx| {
                let p = lookup::project(tx, "project", &key)?;
                lookup::ensure_active(&p)?;
                lookup::ensure_wiki_on(tx, &p)
            })
            .map_err(OpError::from)?;
        let folder = match (&input.to, &config) {
            (Some(to), _) => check_folder(self, to)?,
            (None, Some(c)) => c.folder.clone(),
            (None, None) => {
                return Err(messages::invalid_at(
                    "to",
                    "wiki-mirror-folder-needed",
                    &[("path", String::new())],
                ));
            }
        };
        let encrypted = gk_store::workspace_seals(self.store().layout()).is_some();
        let plain_files = input.plain_files || config.as_ref().is_some_and(|c| c.plain_files);
        if encrypted && !plain_files {
            return Err(messages::hint(
                messages::invalid_at("plain_files", "wiki-mirror-encrypted", &[]),
                "wiki-mirror-encrypted-hint",
                &[],
            ));
        }
        // Another folder is another mirror: what was written to the old one
        // says nothing about the new one.
        let same = config.as_ref().filter(|c| c.folder == folder);
        let mirror = same.map_or_else(
            || Id::generate_at(u64::try_from(self.now_ms()).unwrap_or(0)),
            |c| c.mirror,
        );
        if let Some(old) = config.as_ref().filter(|c| c.mirror != mirror) {
            self.forget_mirror(old.mirror);
        }
        let entry = WikiMirrorSetting {
            workspace: self.env.workspace_id.to_string(),
            project: project.to_string(),
            folder: folder.to_string_lossy().into_owned(),
            two_way: input.two_way,
            plain_files: encrypted && plain_files,
            id: mirror.to_string(),
        };
        self.mirrors
            .source
            .change(|all| {
                all.retain(|m| !(m.workspace == entry.workspace && m.project == entry.project));
                all.push(entry);
            })
            .map_err(|e| {
                messages::storage("wiki-mirror-setting-unsaved", &[("error", io_error(&e))])
            })?;
        self.wiki_sync(
            ctx,
            &WikiSyncInput {
                project: key,
                ..WikiSyncInput::default()
            },
        )
    }

    /// Removes what the workspace keeps of mirror `mirror`.
    fn forget_mirror(&self, mirror: Id) {
        let gone = self.store().write("wiki.mirror.state", move |tx| {
            tx.execute(
                "DELETE FROM wiki_mirror_syncs WHERE mirror_id = ?1",
                [b(mirror)],
            )?;
            Ok::<_, Failure>(())
        });
        if let Err(e) = gone {
            tracing::warn!(error = ?e, "the mirror's state was not removed");
        }
    }

    /// Stops mirroring a project's wiki on this computer; the files stay.
    pub fn wiki_mirror_remove(
        &self,
        ctx: &Context,
        input: &WikiMirrorRef,
    ) -> Result<WikiMirror, OpError> {
        let (key, project, config) = self.mirror_config(ctx, &input.project)?;
        let workspace = self.env.workspace_id.to_string();
        let project = project.to_string();
        self.mirrors
            .source
            .change(|all| all.retain(|m| !(m.workspace == workspace && m.project == project)))
            .map_err(|e| {
                messages::storage("wiki-mirror-setting-unsaved", &[("error", io_error(&e))])
            })?;
        if let Some(c) = config {
            self.forget_mirror(c.mirror);
        }
        self.wiki_mirror_get(ctx, &WikiMirrorRef { project: key })
    }

    /// Brings a project's mirrored folder in step: two-way, reads it first;
    /// then writes what changed.
    pub fn wiki_sync(
        &self,
        ctx: &Context,
        input: &WikiSyncInput,
    ) -> Result<WikiSyncResult, OpError> {
        let _busy = self.mirror_lock();
        let (key, _, config) = self.mirror_config(ctx, &input.project)?;
        let Some(config) = config else {
            return Err(messages::hint(
                messages::not_found("wiki-mirror-none", &[("project", key)]),
                "wiki-mirror-none-hint",
                &[],
            ));
        };
        let outcome = self.sync_now(ctx, &config, input);
        let error = outcome.as_ref().err().map(|e| e.message.clone());
        let at = self.now_ms();
        let (mirror, project) = (config.mirror, config.project);
        let saved = self.store().write("wiki.mirror.state", move |tx| {
            tx.execute(
                "INSERT INTO wiki_mirror_syncs (mirror_id, project_id, synced_at, sync_error)
                 VALUES (?1, ?2, CASE WHEN ?3 IS NULL THEN ?4 END, ?3)
                 ON CONFLICT (mirror_id) DO UPDATE SET
                    synced_at = CASE WHEN ?3 IS NULL THEN ?4 ELSE synced_at END,
                    sync_error = ?3",
                params![b(mirror), b(project), error, at],
            )?;
            Ok::<_, Failure>(())
        });
        if let Err(e) = saved {
            tracing::warn!(error = ?e, "the mirror's state was not saved");
        }
        let mut result = outcome?;
        result.mirror = self.wiki_mirror_get(
            ctx,
            &WikiMirrorRef {
                project: config.key.clone(),
            },
        )?;
        Ok(result)
    }

    fn sync_now(
        &self,
        ctx: &Context,
        config: &Config,
        input: &WikiSyncInput,
    ) -> Result<WikiSyncResult, OpError> {
        if gk_store::workspace_seals(self.store().layout()).is_some() && !config.plain_files {
            return Err(messages::invalid_at(
                "plain_files",
                "wiki-mirror-encrypted",
                &[],
            ));
        }
        let root = &config.folder;
        let shown = || root.display().to_string();
        match fs::symlink_metadata(root) {
            Ok(m) if m.is_dir() && !m.file_type().is_symlink() => {}
            _ => {
                return Err(messages::hint(
                    messages::error(
                        ErrorCode::Storage,
                        "wiki-mirror-folder-gone",
                        &[("path", shown())],
                    ),
                    "wiki-mirror-folder-gone-hint",
                    &[],
                ));
            }
        }
        let mut result = WikiSyncResult::default();
        if config.two_way {
            self.read_folder(ctx, config, input, &mut result)?;
        }
        self.write_folder(config, &mut result)?;
        Ok(result)
    }

    /// Two-way: the files edited, added and deleted outside, into the wiki.
    fn read_folder(
        &self,
        ctx: &Context,
        config: &Config,
        input: &WikiSyncInput,
        result: &mut WikiSyncResult,
    ) -> Result<(), OpError> {
        let root = &config.folder;
        let cant_read = |e: io::Error| {
            messages::error(
                ErrorCode::Storage,
                "wiki-mirror-unreadable",
                &[
                    ("path", root.display().to_string()),
                    ("error", io_error(&e)),
                ],
            )
        };
        let found = scan(root).map_err(cant_read)?;
        let project = config.project;
        let (mut rows, live, titles) = self
            .store()
            .read(|tx| {
                let rows = rows_of(tx, config.mirror)?;
                let mut live: HashMap<Id, String> = HashMap::new();
                let mut stmt = tx.prepare_cached(
                    "SELECT id, title, title_fold FROM wiki_pages
                      WHERE project_id = ?1 AND deleted_at IS NULL",
                )?;
                let mut titles = BTreeSet::new();
                for r in stmt.query_map([b(project)], |r| {
                    Ok((id_at(r, 0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?))
                })? {
                    let (id, title, folded) = r?;
                    live.insert(id, title);
                    titles.insert(folded);
                }
                Ok::<_, Failure>((rows, live, titles))
            })
            .map_err(OpError::from)?;
        let mut titles = titles;
        let tracked: HashSet<String> = rows.iter().map(|r| r.path.clone()).collect();
        let tracked_pages: HashSet<Id> = rows.iter().filter_map(|r| r.page).collect();
        let note = messages::ENGINE.text("wiki-mirror-edited-outside", &[]);

        // Pages made from new files, and files that name a page.
        struct Fresh {
            path: String,
            page: Id,
            text: String,
            sha256: String,
            size: u64,
        }
        let mut fresh: Vec<Fresh> = Vec::new();
        let mut adopted: Vec<(String, Id, String, String, u64, Option<i64>)> = Vec::new();
        let mut new_paths: Vec<&String> = found.keys().filter(|p| !tracked.contains(*p)).collect();
        new_paths.sort_by_key(|p| (p.matches('/').count(), (*p).clone()));
        let mut page_files: HashMap<String, Id> = rows
            .iter()
            .filter_map(|r| r.page.map(|p| (r.path.clone(), p)))
            .collect();
        for path in new_paths {
            let Some(bytes) = read_file(root, path, MAX_MARKDOWN).map_err(cant_read)? else {
                continue;
            };
            let Ok(text) = String::from_utf8(bytes) else {
                continue;
            };
            let sha256 = gk_store::sha256_hex(text.as_bytes());
            let size = text.len() as u64;
            let (fm, body) = split_front_matter(&text);
            let named = fm
                .as_ref()
                .and_then(|f| f.id.as_deref())
                .and_then(|id| id.parse::<Id>().ok())
                .filter(|id| live.contains_key(id) && !tracked_pages.contains(id));
            if let Some(id) = named
                && !adopted.iter().any(|a| a.1 == id)
            {
                page_files.insert(path.clone(), id);
                let updated = fm.as_ref().and_then(|f| f.updated);
                adopted.push((path.clone(), id, body.to_owned(), sha256, size, updated));
                continue;
            }
            let wanted = fm
                .as_ref()
                .and_then(|f| f.title.clone())
                .filter(|t| gk_core::check_page_title(t).is_ok())
                .unwrap_or_else(|| {
                    title_of(super::wiki_import::stem(
                        path.rsplit('/').next().unwrap_or(path),
                    ))
                });
            let mut title = wanted.clone();
            let mut n = 2;
            while titles.contains(&fold(&title)) {
                title = format!("{wanted} ({n})");
                n += 1;
            }
            let dir = path.rfind('/').map(|i| &path[..i]);
            let parent = dir.and_then(|d| page_files.get(&format!("{d}.md")).copied());
            let change: WikiChange = self.run::<WikiCreate>(
                ctx,
                &WikiCreateInput {
                    project: config.key.clone(),
                    title: title.clone(),
                    parent: parent.map(|p| p.to_string()),
                    message: Some(note.clone()),
                    ..WikiCreateInput::default()
                },
            )?;
            let id: Id = change
                .page
                .id
                .parse()
                .map_err(|_| messages::storage("wiki-no-place", &[]))?;
            titles.insert(fold(&change.page.title));
            page_files.insert(path.clone(), id);
            result.created.push(page_ref_of(&change));
            fresh.push(Fresh {
                path: path.clone(),
                page: id,
                text: body.to_owned(),
                sha256,
                size,
            });
        }

        // Edited files of tracked pages.
        struct Edit {
            row: usize,
            page: Id,
            text: String,
            title: Option<String>,
            sha256: String,
            size: u64,
        }
        let mut edits: Vec<Edit> = Vec::new();
        let mut missing_rows: Vec<usize> = Vec::new();
        for (i, row) in rows.iter_mut().enumerate() {
            let Some(page) = row.page else { continue };
            let Some(title) = live.get(&page) else {
                continue;
            };
            if !found.contains_key(&row.path) {
                missing_rows.push(i);
                continue;
            }
            row.missing = false;
            let Some(bytes) = read_file(root, &row.path, MAX_MARKDOWN).map_err(cant_read)? else {
                missing_rows.push(i);
                continue;
            };
            let sha256 = gk_store::sha256_hex(&bytes);
            if sha256 == row.sha256 {
                continue;
            }
            let Ok(text) = String::from_utf8(bytes) else {
                continue;
            };
            let (fm, body) = split_front_matter(&text);
            let renamed = fm
                .and_then(|f| f.title)
                .filter(|t| t != title && gk_core::check_page_title(t).is_ok());
            edits.push(Edit {
                row: i,
                page,
                text: body.to_owned(),
                title: renamed,
                size: text.len() as u64,
                sha256,
            });
        }

        // The texts with their links read back, now that every file has its
        // page.
        let names_pages: HashMap<String, (Id, String)> = {
            let mut m = HashMap::new();
            for (path, id) in &page_files {
                if let Some(t) = live.get(id) {
                    m.insert(path.clone(), (*id, t.clone()));
                }
            }
            for f in &fresh {
                if let Some(c) = result.created.iter().find(|c| c.id == f.page.to_string()) {
                    m.insert(f.path.clone(), (f.page, c.title.clone()));
                }
            }
            m
        };
        let names_files: HashMap<String, Id> = rows
            .iter()
            .filter_map(|r| r.attachment.map(|a| (r.path.clone(), a)))
            .collect();
        let names = Names {
            pages: &names_pages,
            files: &names_files,
        };
        let converted = self
            .store()
            .read(|tx| {
                let mut out: Vec<String> = Vec::new();
                for f in &fresh {
                    out.push(to_wiki(tx, &f.text, &f.path, Some(f.page), &names)?);
                }
                for (path, id, text, _, _, _) in &adopted {
                    out.push(to_wiki(tx, text, path, Some(*id), &names)?);
                }
                for e in &edits {
                    let path = &rows[e.row].path;
                    out.push(to_wiki(tx, &e.text, path, Some(e.page), &names)?);
                }
                Ok::<_, Failure>(out)
            })
            .map_err(OpError::from)?;
        let mut converted = converted.into_iter();
        let mut new_rows: Vec<Row> = Vec::new();
        for f in &fresh {
            let text = converted.next().unwrap_or_default();
            let revision = if text.trim().is_empty() {
                None
            } else {
                let change = self.run::<WikiUpdate>(
                    ctx,
                    &WikiUpdateInput {
                        page: f.page.to_string(),
                        body: Some(text),
                        message: Some(note.clone()),
                        ..WikiUpdateInput::default()
                    },
                )?;
                change.page.revision.and_then(|r| r.parse().ok())
            };
            new_rows.push(Row {
                path: f.path.clone(),
                page: Some(f.page),
                attachment: None,
                revision,
                sha256: f.sha256.clone(),
                size: f.size,
                missing: false,
            });
        }
        for (path, id, _, sha256, size, updated) in &adopted {
            let text = converted.next().unwrap_or_default();
            // The file was written from the revision that was current when
            // the page last changed before it: the base, so that edits on
            // both sides since are merged.
            let base = match updated {
                Some(at) => self
                    .store()
                    .read(|tx| {
                        tx.query_row(
                            "SELECT id FROM wiki_revisions
                              WHERE page_id = ?1 AND kind <> 'conflict' AND created_at <= ?2
                              ORDER BY created_at DESC, id DESC LIMIT 1",
                            params![b(*id), at],
                            |r| id_at(r, 0),
                        )
                        .optional()
                        .map_err(Failure::from)
                    })
                    .map_err(OpError::from)?,
                None => None,
            };
            let change = self.run::<WikiUpdate>(
                ctx,
                &WikiUpdateInput {
                    page: id.to_string(),
                    body: Some(text),
                    base_revision: base.map(|r| r.to_string()),
                    message: Some(note.clone()),
                    ..WikiUpdateInput::default()
                },
            )?;
            let conflict = change
                .save
                .as_ref()
                .is_some_and(|s| s.outcome == SaveOutcome::Conflict);
            if change.group.is_some() && !conflict {
                result.imported.push(page_ref_of(&change));
            }
            new_rows.push(Row {
                path: path.clone(),
                page: Some(*id),
                attachment: None,
                revision: if conflict {
                    base
                } else {
                    change.page.revision.and_then(|r| r.parse().ok())
                },
                sha256: sha256.clone(),
                size: *size,
                missing: false,
            });
        }
        for e in &edits {
            let text = converted.next().unwrap_or_default();
            let base = rows[e.row].revision;
            let update = WikiUpdateInput {
                page: e.page.to_string(),
                body: Some(text),
                base_revision: base.map(|r| r.to_string()),
                title: e.title.clone(),
                message: Some(note.clone()),
                ..WikiUpdateInput::default()
            };
            let change = match self.run::<WikiUpdate>(ctx, &update) {
                // A title the wiki can't take: the text still comes in.
                Err(_) if update.title.is_some() => self.run::<WikiUpdate>(
                    ctx,
                    &WikiUpdateInput {
                        title: None,
                        ..update.clone()
                    },
                )?,
                other => other?,
            };
            let conflict = change
                .save
                .as_ref()
                .is_some_and(|s| s.outcome == SaveOutcome::Conflict);
            let row = &mut rows[e.row];
            row.sha256.clone_from(&e.sha256);
            row.size = e.size;
            if !conflict {
                row.revision = change.page.revision.as_deref().and_then(|r| r.parse().ok());
            }
            if change.group.is_some() && !conflict {
                result.imported.push(page_ref_of(&change));
            }
        }

        // Files deleted outside.
        let mut trashed: HashSet<usize> = HashSet::new();
        for &i in &missing_rows {
            let Some(page) = rows[i].page else { continue };
            if input.delete_missing {
                let gone = self.run::<WikiDelete>(
                    ctx,
                    &WikiDeleteInput {
                        page: page.to_string(),
                        project: None,
                    },
                );
                match gone {
                    Ok(_) => {
                        if let Some(title) = live.get(&page) {
                            result.trashed.push(WikiPageRef {
                                title: title.clone(),
                                slug: gk_core::slug(title),
                                id: page.to_string(),
                            });
                        }
                        trashed.insert(i);
                    }
                    Err(e) if e.code == ErrorCode::NotFound => {
                        trashed.insert(i);
                    }
                    Err(e) => return Err(e),
                }
            } else {
                rows[i].missing = !input.restore_missing;
            }
        }
        let kept: Vec<Row> = rows
            .into_iter()
            .enumerate()
            .filter(|(i, _)| !trashed.contains(i))
            .map(|(_, r)| r)
            .chain(new_rows)
            .collect();
        self.save_rows(config, kept)
    }

    /// Replaces what the workspace keeps of `config`'s mirror with `rows`.
    fn save_rows(&self, config: &Config, rows: Vec<Row>) -> Result<(), OpError> {
        let (mirror, project) = (config.mirror, config.project);
        self.store()
            .write("wiki.mirror.state", move |tx| {
                tx.execute(
                    "INSERT OR IGNORE INTO wiki_mirror_syncs (mirror_id, project_id) VALUES (?1, ?2)",
                    params![b(mirror), b(project)],
                )?;
                tx.execute(
                    "DELETE FROM wiki_mirror_files WHERE mirror_id = ?1",
                    [b(mirror)],
                )?;
                let mut stmt = tx.prepare_cached(
                    "INSERT OR REPLACE INTO wiki_mirror_files
                       (mirror_id, path, page_id, attachment_id, revision_id, sha256, size, missing)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                )?;
                for r in &rows {
                    stmt.execute(params![
                        b(mirror),
                        r.path,
                        r.page.map(b),
                        r.attachment.map(b),
                        r.revision.map(b),
                        r.sha256,
                        i64::try_from(r.size).unwrap_or(i64::MAX),
                        r.missing,
                    ])?;
                }
                Ok::<_, Failure>(())
            })
            .map_err(OpError::from)
    }

    /// Writes the pages and files that differ from what the folder holds,
    /// and removes the ones the mirror wrote that are no longer wanted.
    fn write_folder(&self, config: &Config, result: &mut WikiSyncResult) -> Result<(), OpError> {
        let root = &config.folder;
        let now = self.now_ms();
        let zone = self.env.zone.clone();
        let (want, rows) = self
            .store()
            .read(|tx| {
                Ok::<_, Failure>((wanted(tx, config, &zone, now)?, rows_of(tx, config.mirror)?))
            })
            .map_err(OpError::from)?;
        let cant_write = |path: &str, e: &io::Error| {
            messages::error(
                ErrorCode::Storage,
                "wiki-mirror-write-failed",
                &[("path", path.to_owned()), ("error", io_error(e))],
            )
        };
        let by_path: HashMap<&str, &Row> = rows.iter().map(|r| (r.path.as_str(), r)).collect();
        // Pages whose file waits for the person: deleted outside, or
        // holding a conflict to resolve. Their rows and files stay.
        let held: HashSet<Id> = if config.two_way {
            let mut held: HashSet<Id> = rows
                .iter()
                .filter(|r| r.missing)
                .filter_map(|r| r.page)
                .collect();
            held.extend(want.iter().filter(|w| w.conflicted).filter_map(|w| w.page));
            held
        } else {
            HashSet::new()
        };
        let mut out_rows: Vec<Row> = Vec::new();
        let mut written_paths: HashSet<String> = HashSet::new();
        for w in &want {
            if w.page.is_some_and(|p| held.contains(&p)) {
                continue;
            }
            let row = by_path.get(w.path.as_str()).copied();
            let on_disk = hash_file(root, &w.path).map_err(|e| cant_write(&w.path, &e))?;
            let size = w.text.as_ref().map(|t| t.len() as u64);
            let same = on_disk.as_ref().is_some_and(|(sha, _)| *sha == w.sha256);
            if !same {
                if let Some((sha, _)) = &on_disk {
                    match row {
                        // Not the mirror's: left alone.
                        None => {
                            result.blocked.push(w.path.clone());
                            continue;
                        }
                        // Edited outside since it was read: the next look
                        // at the folder reads it first.
                        Some(r) if config.two_way && *sha != r.sha256 => {
                            written_paths.insert(w.path.clone());
                            out_rows.push(r.clone());
                            continue;
                        }
                        Some(_) => {}
                    }
                }
                let written = match &w.text {
                    Some(text) => write_file(root, &w.path, &mut text.as_bytes()),
                    None => gk_store::open_file(self.store().layout(), &w.sha256)
                        .and_then(|mut content| write_file(root, &w.path, &mut content)),
                };
                written.map_err(|e| cant_write(&w.path, &e))?;
                result.written += 1;
            }
            let size = match size {
                Some(s) => s,
                None => hash_file(root, &w.path)
                    .ok()
                    .flatten()
                    .map_or(0, |(_, s)| s),
            };
            written_paths.insert(w.path.clone());
            out_rows.push(Row {
                path: w.path.clone(),
                page: w.page,
                attachment: w.attachment,
                revision: w.revision,
                sha256: w.sha256.clone(),
                size,
                missing: false,
            });
        }
        for row in &rows {
            if written_paths.contains(&row.path) {
                continue;
            }
            if row.page.is_some_and(|p| held.contains(&p)) {
                out_rows.push(row.clone());
                continue;
            }
            // No longer wanted here: removed if it is still what the
            // mirror wrote.
            match hash_file(root, &row.path) {
                Ok(Some((sha, _))) if sha == row.sha256 => {
                    remove_file(root, &row.path).map_err(|e| cant_write(&row.path, &e))?;
                    result.removed += 1;
                }
                _ => {}
            }
        }
        self.save_rows(config, out_rows)
    }

    /// After a commit of this process: writes the mirrored folders of the
    /// projects whose pages or attachments it changed. A sync that is
    /// running already writes them when it ends.
    pub(crate) fn mirror_after(&self, event: &Changed) {
        let projects: BTreeSet<Id> = event
            .changes
            .iter()
            .filter(|c| {
                c.entity == crate::ops::fields::WIKI || c.entity == crate::ops::file::ENTITY
            })
            .filter_map(|c| c.project.as_deref()?.parse::<Id>().ok())
            .collect();
        if projects.is_empty() {
            return;
        }
        let Ok(_busy) = self.mirrors.busy.try_lock() else {
            return;
        };
        drop(_busy);
        // Only this computer's mirrors: the folder is the person's setting
        // here, so another computer or a copy of the workspace writes nowhere.
        for entry in self.mirror_entries() {
            if !entry
                .project
                .parse::<Id>()
                .is_ok_and(|p| projects.contains(&p))
            {
                continue;
            }
            let config = self.store().read(|tx| config_of(tx, &entry));
            let Ok(Some(config)) = config else { continue };
            let ctx = self.mirror_context();
            if let Err(e) = self.wiki_sync(
                &ctx,
                &WikiSyncInput {
                    project: config.key.clone(),
                    ..WikiSyncInput::default()
                },
            ) {
                tracing::warn!(project = %config.key, error = %e.message, "the wiki's mirror was not written");
            }
        }
    }

    /// The person, as the background syncs act.
    fn mirror_context(&self) -> Context {
        Context::user(match self.role {
            crate::engine::Role::App => gk_api::ops::common::Via::App,
            crate::engine::Role::Cli => gk_api::ops::common::Via::Cli,
            crate::engine::Role::Mcp => gk_api::ops::common::Via::Mcp,
        })
    }

    /// From the background jobs: syncs the two-way folders whose files
    /// changed since the last look.
    pub(crate) fn watch_mirrors(&self) {
        {
            let mut last = self
                .mirrors
                .last_watch
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            let now = self.now_ms();
            if last.is_some_and(|t| now - t < WATCH_EVERY_MS && now >= t) {
                return;
            }
            *last = Some(now);
        }
        let entries: Vec<WikiMirrorSetting> = self
            .mirror_entries()
            .into_iter()
            .filter(|m| m.two_way)
            .collect();
        if entries.is_empty() {
            return;
        }
        let configs = self.store().read(|tx| {
            let mut out = Vec::new();
            for entry in &entries {
                let Some(c) = config_of(tx, entry)? else {
                    continue;
                };
                let active: Option<String> = tx
                    .query_row(
                        "SELECT state FROM projects WHERE id = ?1",
                        [b(c.project)],
                        |r| r.get(0),
                    )
                    .optional()?;
                if active.as_deref() == Some("active") {
                    out.push(c);
                }
            }
            Ok::<_, Failure>(out)
        });
        let Ok(configs) = configs else { return };
        for config in configs {
            let Ok(found) = scan(&config.folder) else {
                continue;
            };
            let print = fingerprint(&found);
            let before = self
                .mirrors
                .seen
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .insert(config.mirror, print);
            if before == Some(print) {
                continue;
            }
            let ctx = self.mirror_context();
            match self.wiki_sync(
                &ctx,
                &WikiSyncInput {
                    project: config.key.clone(),
                    ..WikiSyncInput::default()
                },
            ) {
                Ok(_) => {
                    // The sync wrote files: what is there now is what was seen.
                    if let Ok(found) = scan(&config.folder) {
                        self.mirrors
                            .seen
                            .lock()
                            .unwrap_or_else(PoisonError::into_inner)
                            .insert(config.mirror, fingerprint(&found));
                    }
                }
                Err(e) => {
                    tracing::warn!(project = %config.key, error = %e.message, "the wiki's folder was not read");
                }
            }
        }
    }
}

fn page_ref_of(change: &WikiChange) -> WikiPageRef {
    WikiPageRef {
        title: change.page.title.clone(),
        slug: change.page.slug.clone(),
        id: change.page.id.clone(),
    }
}

/// Links between exported pages as the mirror writes them, for tests.
#[cfg(test)]
fn link_to(from: &str, to: &str, heading: Option<&str>) -> String {
    let mut url = wiki_export::encode(&wiki_export::relative(from, to));
    if let Some(h) = heading {
        url.push('#');
        url.push_str(&wiki_export::anchor(h));
    }
    url
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn front_matter_is_written_and_read_back() {
        let id: Id = "019ab000-0000-7000-8000-000000000001".parse().unwrap();
        let text = with_front_matter("Say \"hi\" \\ there", id, None, 0, false, "\nBody\n");
        let (fm, body) = split_front_matter(&text);
        let fm = fm.unwrap();
        assert_eq!(fm.title.as_deref(), Some("Say \"hi\" \\ there"));
        assert_eq!(fm.id.as_deref(), Some(id.to_string().as_str()));
        assert_eq!(body, "\nBody\n");
        assert_eq!(
            split_front_matter("# No front matter\n").1,
            "# No front matter\n"
        );
        assert_eq!(split_front_matter("---\nnot closed\n").0, None);
    }

    #[test]
    fn labels_the_export_writes_are_dropped() {
        assert_eq!(label_for("Setup", "Setup", None), None);
        assert_eq!(label_for("Setup § Install", "Setup", Some("Install")), None);
        assert_eq!(label_for("Install", "", Some("Install")), None);
        assert_eq!(
            label_for("the setup", "Setup", None).as_deref(),
            Some("the setup")
        );
        assert_eq!(label_for("A \\[b\\]", "A [b]", None), None);
    }

    #[test]
    fn paths_stay_inside_the_folder() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        for bad in ["../x.md", "/etc/passwd", "a/../../x", "a\\b", ""] {
            assert!(inside(root, bad, true).is_err(), "{bad}");
        }
        write_file(root, "a/b.md", &mut &b"text"[..]).unwrap();
        assert_eq!(read_file(root, "a/b.md", 10).unwrap().unwrap(), b"text");
        #[cfg(unix)]
        {
            let outside = tempfile::tempdir().unwrap();
            std::os::unix::fs::symlink(outside.path(), root.join("link")).unwrap();
            assert!(write_file(root, "link/x.md", &mut &b"x"[..]).is_err());
            assert!(!outside.path().join("x.md").exists());
            std::os::unix::fs::symlink(outside.path().join("y.md"), root.join("y.md")).unwrap();
            assert!(write_file(root, "y.md", &mut &b"y"[..]).is_err());
            assert!(!outside.path().join("y.md").exists());
            assert!(read_file(root, "y.md", 10).is_err());
        }
        remove_file(root, "a/b.md").unwrap();
        assert!(!root.join("a").exists(), "the empty folder goes too");
        assert_eq!(
            link_to("a/b.md", "c.md", Some("Two words")),
            "../c.md#two-words"
        );
    }
}
