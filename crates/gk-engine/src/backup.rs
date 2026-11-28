// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Backups of one workspace, in a folder of their own:
//!
//! ```text
//! <backups>/<workspace name>/
//!   2026-11-22T091200Z.db   snapshots (VACUUM INTO, integrity-checked)
//!   blobs/ab/abcdef…        stored files any snapshot refers to, once each
//!   backups.json            the list: name, kind, time, sizes
//!   backups.lock            held while the list or the folder changes
//! ```
//!
//! A snapshot is written to a temporary name, checked with SQLite's
//! integrity check and renamed. Stored files never change, so each is
//! copied once (a hard link on the same file system) and shared by all
//! snapshots; files no snapshot refers to any more are removed when
//! snapshots are rotated out. Rotation keeps the last 7 daily and 4 weekly
//! snapshots by default, or what the schedule says (a daily one that ages
//! out becomes its week's weekly one when that week has none, and a weekly
//! one its month's monthly one), the last 3 of each other automatic kind,
//! and every manual one. Only snapshots the list names are ever removed,
//! and only stored files under `blobs/` named by their hash: other files in
//! the folder are left alone.

use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use gk_api::OpError;
use gk_api::ops::backup::{
    Backup, BackupCheck, BackupKind, BackupProblem, BackupProblemKind, BackupSchedule,
};
use gk_store::{LockFile, WorkspaceLayout};
use serde::{Deserialize, Serialize};

use crate::messages;
use crate::time::rfc3339;

/// The list file in a backup folder.
pub const LIST_FILE: &str = "backups.json";
const LOCK_FILE: &str = "backups.lock";
const BLOBS: &str = "blobs";
/// Daily snapshots kept by default.
pub const KEEP_DAILY: usize = 7;
/// Weekly snapshots kept by default.
pub const KEEP_WEEKLY: usize = 4;
/// Snapshots kept of each other automatic kind.
pub const KEEP_OTHER: usize = 3;
/// Most problems a check reports.
const MAX_PROBLEMS: usize = 100;
const DAY_MS: i64 = 86_400_000;

/// How many automatic snapshots of each kind rotation keeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Keep {
    /// Daily snapshots.
    pub daily: usize,
    /// Weekly snapshots.
    pub weekly: usize,
    /// Monthly snapshots.
    pub monthly: usize,
}

impl Default for Keep {
    fn default() -> Self {
        Self {
            daily: KEEP_DAILY,
            weekly: KEEP_WEEKLY,
            monthly: 0,
        }
    }
}

impl Keep {
    /// Keeps every automatic snapshot: for backups of the other kinds,
    /// which leave the automatic ones to the schedule's own rotation.
    pub const ALL: Self = Self {
        daily: usize::MAX,
        weekly: usize::MAX,
        monthly: usize::MAX,
    };

    /// What `schedule` keeps.
    #[must_use]
    pub fn of(schedule: &BackupSchedule) -> Self {
        let n = |v: u32| usize::try_from(v).unwrap_or(usize::MAX);
        Self {
            daily: n(schedule.keep_daily),
            weekly: n(schedule.keep_weekly),
            monthly: n(schedule.keep_monthly),
        }
    }
}

/// The workspace setting that moves the backup folder.
pub(crate) const SETTING: &str = "backup_folder";
/// The workspace setting of the automatic backup schedule.
pub(crate) const SCHEDULE_SETTING: &str = "backup_schedule";

/// Checks a folder the person chose for backups and creates it: an
/// absolute path, outside the workspace's own folder, where files can be
/// written. Returns the path as given, without a trailing separator.
pub(crate) fn check_folder(
    layout: &WorkspaceLayout,
    text: &str,
) -> Result<PathBuf, crate::failure::Failure> {
    let field = "folder";
    let path = PathBuf::from(text.trim());
    if text.trim().is_empty() || !path.is_absolute() {
        return Err(messages::invalid(
            field,
            "backup-folder-not-absolute",
            &[("path", text.to_owned())],
        ));
    }
    let shown = [("path", path.display().to_string())];
    if path
        .components()
        .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return Err(messages::invalid(
            field,
            "backup-folder-not-absolute",
            &shown,
        ));
    }
    let inside = |folder: &Path| {
        let workspace =
            gk_store::canonical_path(layout.root()).unwrap_or_else(|_| layout.root().into());
        folder.starts_with(&workspace) || folder.starts_with(layout.root())
    };
    if inside(&path) {
        return Err(messages::invalid(
            field,
            "backup-folder-inside-workspace",
            &shown,
        ));
    }
    let unwritable = |e: std::io::Error| {
        messages::invalid(
            field,
            "backup-folder-unwritable",
            &[
                ("path", path.display().to_string()),
                ("error", e.to_string()),
            ],
        )
    };
    fs::create_dir_all(&path).map_err(unwritable)?;
    let real = gk_store::canonical_path(&path).map_err(unwritable)?;
    if inside(&real) {
        return Err(messages::invalid(
            field,
            "backup-folder-inside-workspace",
            &shown,
        ));
    }
    let probe = real.join(format!(".write-check-{}", std::process::id()));
    fs::write(&probe, b"").map_err(unwritable)?;
    let _ = fs::remove_file(&probe);
    Ok(path.components().collect())
}

/// The backup folder of the workspace at `layout` when nothing else is set:
/// `<data>/backups/<name>` for a workspace in the data folder
/// (`<data>/workspaces/<name>`), else the workspace's own `backups` folder.
#[must_use]
pub fn default_folder(layout: &WorkspaceLayout) -> PathBuf {
    let root = layout.root();
    let parent = root.parent();
    let in_data_dir = parent
        .and_then(Path::file_name)
        .is_some_and(|n| n == "workspaces");
    match (in_data_dir, parent.and_then(Path::parent), root.file_name()) {
        (true, Some(data), Some(name)) => data.join("backups").join(name),
        _ => layout.backups_dir(),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct List {
    format: u32,
    items: Vec<Item>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Item {
    name: String,
    file: String,
    kind: BackupKind,
    created_at: i64,
    size: u64,
    files: u64,
    files_size: u64,
    schema_version: i64,
    app_version: String,
}

impl Item {
    fn public(&self) -> Backup {
        Backup {
            name: self.name.clone(),
            kind: self.kind,
            created_at: rfc3339(self.created_at),
            size: self.size,
            files: self.files,
            files_size: self.files_size,
            schema_version: self.schema_version,
            app_version: self.app_version.clone(),
        }
    }
}

fn storage(e: impl std::fmt::Display) -> OpError {
    let args = [("error", e.to_string())];
    messages::tag(
        OpError::storage(messages::text("backup-storage", &args)),
        "backup-storage",
        &args,
    )
}

/// One workspace's backup folder.
#[derive(Debug, Clone)]
pub struct BackupFolder {
    root: PathBuf,
}

impl BackupFolder {
    /// The backup folder at `root`.
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// The folder of the stored files the backups refer to.
    pub(crate) fn blobs_dir(&self) -> PathBuf {
        self.root.join(BLOBS)
    }

    /// The folder.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    fn lock(&self) -> Result<LockFile, OpError> {
        fs::create_dir_all(&self.root).map_err(storage)?;
        LockFile::acquire(&self.root.join(LOCK_FILE)).map_err(storage)
    }

    fn blob_path(&self, sha256: &str) -> Option<PathBuf> {
        let ok = sha256.len() == 64
            && sha256
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
        ok.then(|| self.root.join(BLOBS).join(&sha256[..2]).join(sha256))
    }

    /// The list, newest first. A missing or unreadable list file is
    /// rebuilt from the snapshots in the folder.
    fn load(&self) -> Vec<Item> {
        let mut items = fs::read(self.root.join(LIST_FILE))
            .ok()
            .and_then(|bytes| serde_json::from_slice::<List>(&bytes).ok())
            .map(|l| l.items)
            .unwrap_or_else(|| self.scan());
        items.retain(|i| self.root.join(&i.file).is_file());
        items.sort_by(|a, b| b.created_at.cmp(&a.created_at).then(b.name.cmp(&a.name)));
        items
    }

    /// The snapshots in the folder, for a list file that is gone.
    fn scan(&self) -> Vec<Item> {
        let Ok(dir) = fs::read_dir(&self.root) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for entry in dir.flatten() {
            let file = entry.file_name().to_string_lossy().into_owned();
            let Some(name) = file.strip_suffix(".db") else {
                continue;
            };
            if name.starts_with('.') {
                continue;
            }
            let path = entry.path();
            let created_at = entry
                .metadata()
                .ok()
                .and_then(|m| m.modified().ok())
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(0));
            out.push(Item {
                name: name.to_owned(),
                file: file.clone(),
                kind: BackupKind::Manual,
                created_at,
                size: entry.metadata().map_or(0, |m| m.len()),
                files: snapshot_blobs(&path).map_or(0, |b| b.len() as u64),
                files_size: 0,
                schema_version: gk_store::schema_version_of(&path).unwrap_or(0),
                app_version: String::new(),
            });
        }
        out
    }

    fn save(&self, items: &[Item]) -> Result<(), OpError> {
        let list = List {
            format: 1,
            items: items.to_vec(),
        };
        let text = serde_json::to_vec_pretty(&list).map_err(storage)?;
        let tmp = self.root.join(format!(".{LIST_FILE}.part"));
        fs::write(&tmp, text).map_err(storage)?;
        fs::rename(&tmp, self.root.join(LIST_FILE)).map_err(storage)
    }

    /// The backups, newest first.
    #[must_use]
    pub fn list(&self) -> Vec<Backup> {
        self.load().iter().map(Item::public).collect()
    }

    /// When the newest backup of one of `kinds` was made.
    #[must_use]
    pub fn newest(&self, kinds: &[BackupKind]) -> Option<i64> {
        self.load()
            .iter()
            .filter(|i| kinds.contains(&i.kind))
            .map(|i| i.created_at)
            .max()
    }

    fn find(&self, name: &str) -> Result<Item, OpError> {
        self.load()
            .into_iter()
            .find(|i| i.name == name)
            .ok_or_else(|| {
                messages::hint(
                    messages::not_found("backup-not-found", &[("name", name.to_owned())]),
                    "backup-not-found-hint",
                    &[],
                )
            })
    }

    /// The database file of the backup `name`.
    pub(crate) fn database_of(&self, name: &str) -> Result<(PathBuf, Backup), OpError> {
        let item = self.find(name)?;
        Ok((self.root.join(&item.file), item.public()))
    }

    /// Makes a snapshot of the workspace at `layout` now (`now`, ms) and
    /// rotates the older ones: those of its own kind for a backup made by
    /// hand or before a change, all automatic ones by the default rules
    /// for an automatic one.
    pub fn create(
        &self,
        layout: &WorkspaceLayout,
        kind: BackupKind,
        now: i64,
        app_version: &str,
    ) -> Result<Backup, OpError> {
        let keep = if is_automatic(kind) {
            Keep::default()
        } else {
            Keep::ALL
        };
        self.create_keeping(layout, kind, now, app_version, keep)
    }

    /// When the newest automatic backup was made, and its kind.
    #[must_use]
    pub fn newest_automatic(&self) -> Option<i64> {
        self.newest(&[BackupKind::Daily, BackupKind::Weekly, BackupKind::Monthly])
    }

    /// Makes a snapshot of the workspace at `layout` now (`now`, ms) and
    /// rotates the older ones, keeping `keep` of the automatic kinds.
    ///
    /// The snapshot is written to a temporary name and checked (SQLite's
    /// integrity check, then opened and its tasks and projects counted)
    /// before it is renamed into place; a copy that fails is removed and
    /// the backups made before stay as they were.
    pub fn create_keeping(
        &self,
        layout: &WorkspaceLayout,
        kind: BackupKind,
        now: i64,
        app_version: &str,
        keep: Keep,
    ) -> Result<Backup, OpError> {
        let _lock = self.lock()?;
        let mut items = self.load();
        let base = stamp(now);
        let mut name = base.clone();
        let mut n = 2;
        while items.iter().any(|i| i.name == name) || self.root.join(format!("{name}.db")).exists()
        {
            name = format!("{base}-{n}");
            n += 1;
        }
        let file = format!("{name}.db");
        let tmp = self.root.join(format!(".{file}.part"));
        let _ = fs::remove_file(&tmp);
        let made = (|| {
            gk_store::vacuum_into(&layout.database(), &tmp).map_err(storage)?;
            #[cfg(test)]
            tests::after_copy(&tmp);
            let problems = gk_store::check_integrity(&tmp, false).map_err(storage)?;
            if !problems.is_empty() {
                return Err(messages::tag(
                    OpError::storage(messages::text("backup-check-failed", &[])),
                    "backup-check-failed",
                    &[],
                )
                .with_detail("problems", problems));
            }
            count_rows(&tmp).map_err(|e| {
                messages::tag(
                    OpError::storage(messages::text("backup-check-failed", &[])),
                    "backup-check-failed",
                    &[],
                )
                .with_detail("problems", vec![e.to_string()])
            })?;
            Ok(())
        })();
        if let Err(e) = made {
            let _ = fs::remove_file(&tmp);
            return Err(e);
        }
        let blobs = snapshot_blobs(&tmp).map_err(storage)?;
        let mut files_size = 0;
        for (sha, size) in &blobs {
            files_size += size;
            let (Some(source), Some(target)) = (layout.blob_path(sha), self.blob_path(sha)) else {
                continue;
            };
            if !source.is_file() {
                tracing::warn!(sha256 = %sha, "a stored file is missing and was not backed up");
                continue;
            }
            gk_store::copy_blob(&source, &target).map_err(storage)?;
        }
        let schema_version = gk_store::schema_version_of(&tmp).map_err(storage)?;
        fs::rename(&tmp, self.root.join(&file)).map_err(storage)?;
        let item = Item {
            name,
            file: file.clone(),
            kind,
            created_at: now,
            size: fs::metadata(self.root.join(&file)).map_or(0, |m| m.len()),
            files: blobs.len() as u64,
            files_size,
            schema_version,
            app_version: app_version.to_owned(),
        };
        items.insert(0, item.clone());
        let removed = rotate(&mut items, keep);
        for gone in &removed {
            let _ = fs::remove_file(self.root.join(&gone.file));
        }
        self.save(&items)?;
        if !removed.is_empty() {
            self.collect_blobs(&items);
        }
        tracing::info!(name = %item.name, kind = kind.as_str(), "backup made");
        Ok(item.public())
    }

    /// Removes stored files that no snapshot in `items` refers to. Returns
    /// how many went.
    fn collect_blobs(&self, items: &[Item]) -> u64 {
        let mut used = HashSet::new();
        for item in items {
            match snapshot_blobs(&self.root.join(&item.file)) {
                Ok(blobs) => used.extend(blobs.into_keys()),
                // A snapshot that can't be read keeps every file.
                Err(_) => return 0,
            }
        }
        let mut removed = 0;
        let Ok(dirs) = fs::read_dir(self.root.join(BLOBS)) else {
            return 0;
        };
        for dir in dirs.flatten() {
            let Ok(files) = fs::read_dir(dir.path()) else {
                continue;
            };
            for f in files.flatten() {
                let name = f.file_name().to_string_lossy().into_owned();
                // Only stored files: named by their hash, in the folder of
                // its first two digits.
                let ours = self.blob_path(&name).is_some_and(|p| p == f.path());
                if ours && !used.contains(&name) && fs::remove_file(f.path()).is_ok() {
                    removed += 1;
                }
            }
        }
        removed
    }

    /// Deletes the backup `name`, with the stored files only it used.
    pub fn delete(&self, name: &str) -> Result<u64, OpError> {
        let _lock = self.lock()?;
        let mut items = self.load();
        let Some(i) = items.iter().position(|i| i.name == name) else {
            return Err(self.find(name).err().unwrap_or_else(|| storage(name)));
        };
        let gone = items.remove(i);
        fs::remove_file(self.root.join(&gone.file)).map_err(storage)?;
        self.save(&items)?;
        Ok(self.collect_blobs(&items))
    }

    /// Checks the backup `name`: the database's full integrity check and
    /// every stored file by hash.
    pub fn verify(&self, name: &str) -> Result<BackupCheck, OpError> {
        let item = self.find(name)?;
        let path = self.root.join(&item.file);
        let mut problems = Vec::new();
        match gk_store::check_integrity(&path, false) {
            Ok(found) => problems.extend(found.into_iter().map(|detail| BackupProblem {
                kind: BackupProblemKind::Database,
                detail,
            })),
            Err(e) => problems.push(BackupProblem {
                kind: BackupProblemKind::Database,
                detail: e.to_string(),
            }),
        }
        let mut files_checked = 0;
        if let Ok(blobs) = snapshot_blobs(&path) {
            for (sha, size) in blobs {
                let Some(file) = self.blob_path(&sha) else {
                    continue;
                };
                match gk_store::sha256_stored(&file) {
                    Ok(found) if found.sha256 == sha && found.size == size => {}
                    Ok(_) => problems.push(BackupProblem {
                        kind: BackupProblemKind::DamagedFile,
                        detail: sha,
                    }),
                    Err(_) => problems.push(BackupProblem {
                        kind: BackupProblemKind::MissingFile,
                        detail: sha,
                    }),
                }
                files_checked += 1;
            }
        }
        problems.truncate(MAX_PROBLEMS);
        Ok(BackupCheck {
            backup: item.public(),
            ok: problems.is_empty(),
            problems,
            files_checked,
        })
    }

    /// The stored files of backup `name` that are missing from the backup
    /// folder.
    pub(crate) fn missing_files(&self, name: &str) -> Result<Vec<String>, OpError> {
        let (path, _) = self.database_of(name)?;
        let blobs = snapshot_blobs(&path).map_err(storage)?;
        Ok(blobs
            .into_iter()
            .filter(|(sha, size)| {
                !self
                    .blob_path(sha)
                    .and_then(|p| gk_store::content_len(&p).ok().flatten())
                    .is_some_and(|n| n == *size)
            })
            .map(|(sha, _)| sha)
            .collect())
    }

    /// Copies the stored files backup `name` refers to into the workspace
    /// at `layout` where they are missing.
    pub(crate) fn put_files_back(
        &self,
        name: &str,
        layout: &WorkspaceLayout,
    ) -> Result<u64, OpError> {
        let (path, _) = self.database_of(name)?;
        let mut copied = 0;
        for sha in snapshot_blobs(&path).map_err(storage)?.into_keys() {
            let (Some(source), Some(target)) = (self.blob_path(&sha), layout.blob_path(&sha))
            else {
                continue;
            };
            if gk_store::copy_blob(&source, &target).map_err(storage)?
                != gk_store::BlobCopy::Present
            {
                copied += 1;
            }
        }
        Ok(copied)
    }
}

/// The stored files the database file at `path` refers to, with their
/// sizes.
fn snapshot_blobs(path: &Path) -> Result<BTreeMap<String, u64>, gk_store::StoreError> {
    let conn = gk_store::open_read_only(path)?;
    let mut stmt = conn.prepare("SELECT sha256, size FROM blobs")?;
    let rows = stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                u64::try_from(r.get::<_, i64>(1)?).unwrap_or(0),
            ))
        })?
        .collect::<Result<BTreeMap<_, _>, _>>()?;
    Ok(rows)
}

/// Whether backups of `kind` are made by the schedule (and rotated by it).
#[must_use]
pub const fn is_automatic(kind: BackupKind) -> bool {
    matches!(
        kind,
        BackupKind::Daily | BackupKind::Weekly | BackupKind::Monthly
    )
}

/// Opens the snapshot at `path` and counts its projects and tasks: a copy
/// that can't be read that way is not kept.
fn count_rows(path: &Path) -> Result<(i64, i64), gk_store::StoreError> {
    let conn = gk_store::open_read_only(path)?;
    let projects = conn.query_row("SELECT count(*) FROM projects", [], |r| r.get(0))?;
    let tasks = conn.query_row("SELECT count(*) FROM tasks", [], |r| r.get(0))?;
    Ok((projects, tasks))
}

/// A snapshot's name from its time: `2026-11-22T091200Z`.
fn stamp(ms: i64) -> String {
    let text = rfc3339(ms);
    // 2026-11-22T09:12:00.000Z
    format!("{}{}{}Z", &text[..13], &text[14..16], &text[17..19])
}

/// The week (Monday to Sunday, UTC) that moment `ms` falls in, as a count
/// of weeks.
fn week_of(ms: i64) -> i64 {
    // 1970-01-01 was a Thursday.
    (ms.div_euclid(DAY_MS) + 3).div_euclid(7)
}

/// The month (UTC) that moment `ms` falls in, as a count of months.
fn month_of(ms: i64) -> i64 {
    let (y, m, _) = crate::time::civil_from_days(ms.div_euclid(DAY_MS));
    y * 12 + m - 1
}

/// Promotes the snapshots of kind `from` beyond the first `limit` (newest
/// first) to kind `to` when their period (`period_of`) has none of that
/// kind yet.
fn promote(
    items: &mut [Item],
    from: BackupKind,
    to: BackupKind,
    limit: usize,
    period_of: fn(i64) -> i64,
) {
    let mut periods: HashSet<i64> = items
        .iter()
        .filter(|i| i.kind == to)
        .map(|i| period_of(i.created_at))
        .collect();
    let mut seen = 0;
    for item in items.iter_mut() {
        if item.kind != from {
            continue;
        }
        seen += 1;
        if seen > limit && periods.insert(period_of(item.created_at)) {
            item.kind = to;
        }
    }
}

/// Applies the keep rules to `items` (newest first) and returns what goes.
fn rotate(items: &mut Vec<Item>, keep: Keep) -> Vec<Item> {
    let mut removed = Vec::new();
    promote(
        items,
        BackupKind::Daily,
        BackupKind::Weekly,
        keep.daily,
        week_of,
    );
    promote(
        items,
        BackupKind::Weekly,
        BackupKind::Monthly,
        keep.weekly,
        month_of,
    );
    let mut seen: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut kept = Vec::with_capacity(items.len());
    for item in items.drain(..) {
        let limit = match item.kind {
            BackupKind::Manual => usize::MAX,
            BackupKind::Daily => keep.daily,
            BackupKind::Weekly => keep.weekly,
            BackupKind::Monthly => keep.monthly,
            BackupKind::PreMigration | BackupKind::Safety | BackupKind::PreRestore => KEEP_OTHER,
        };
        let n = seen.entry(item.kind.as_str()).or_insert(0);
        *n += 1;
        if *n > limit {
            removed.push(item);
        } else {
            kept.push(item);
        }
    }
    *items = kept;
    removed
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    thread_local! {
        /// Damages the next copy before it is checked.
        static DAMAGE: Cell<bool> = const { Cell::new(false) };
    }

    /// Called between the copy and its check: damages the copy when a test
    /// asked for it.
    pub(super) fn after_copy(tmp: &Path) {
        if DAMAGE.with(|d| d.replace(false)) {
            fs::write(tmp, b"not a database at all").unwrap_or_default();
        }
    }

    fn item(kind: BackupKind, day: i64) -> Item {
        Item {
            name: format!("d{day}"),
            file: format!("d{day}.db"),
            kind,
            created_at: day * DAY_MS + 9 * 3_600_000,
            size: 0,
            files: 0,
            files_size: 0,
            schema_version: 1,
            app_version: String::new(),
        }
    }

    #[test]
    fn rotation_keeps_seven_daily_four_weekly_and_every_manual() {
        // 60 days of daily backups (day 0 is a Thursday), newest first, and
        // a few others.
        let mut items: Vec<Item> = (0..60).rev().map(|d| item(BackupKind::Daily, d)).collect();
        items.push(item(BackupKind::Manual, 1));
        for d in [2, 3, 4, 5] {
            items.push(item(BackupKind::Safety, d));
        }
        items.sort_by_key(|i| std::cmp::Reverse(i.created_at));
        let removed = rotate(&mut items, Keep::default());
        let names = |k: BackupKind| -> Vec<String> {
            items
                .iter()
                .filter(|i| i.kind == k)
                .map(|i| i.name.clone())
                .collect()
        };
        assert_eq!(
            names(BackupKind::Daily),
            ["d59", "d58", "d57", "d56", "d55", "d54", "d53"]
        );
        // The newest aged-out daily of each week becomes its weekly one.
        let weekly = names(BackupKind::Weekly);
        assert_eq!(weekly.len(), KEEP_WEEKLY);
        let weeks: HashSet<i64> = items
            .iter()
            .filter(|i| i.kind == BackupKind::Weekly)
            .map(|i| week_of(i.created_at))
            .collect();
        assert_eq!(weeks.len(), KEEP_WEEKLY);
        assert_eq!(weekly[0], "d52");
        assert_eq!(names(BackupKind::Manual), ["d1"]);
        assert_eq!(names(BackupKind::Safety), ["d5", "d4", "d3"]);
        assert_eq!(items.len() + removed.len(), 65);
        // Rotating again changes nothing.
        assert!(rotate(&mut items, Keep::default()).is_empty());
    }

    #[test]
    fn names_carry_the_time() {
        assert_eq!(stamp(1_795_000_000_000), "2026-11-18T110640Z");
        assert_eq!(week_of(0), week_of(3 * DAY_MS));
        assert_ne!(week_of(3 * DAY_MS), week_of(4 * DAY_MS));
    }

    #[test]
    fn the_default_folder_sits_next_to_the_workspaces() {
        let named = WorkspaceLayout::new("/data/glyphkeel/workspaces/Personal");
        assert_eq!(
            default_folder(&named),
            PathBuf::from("/data/glyphkeel/backups/Personal")
        );
        let elsewhere = WorkspaceLayout::new("/tmp/w");
        assert_eq!(default_folder(&elsewhere), PathBuf::from("/tmp/w/backups"));
    }

    /// 60 days of daily backups (day 0 is a Thursday, 1970-01-01), each
    /// rotated in as it is made, under `keep`: what is left, by kind.
    fn sixty_days(keep: Keep) -> (Vec<String>, Vec<String>, Vec<String>) {
        let mut items: Vec<Item> = Vec::new();
        for day in 0..60 {
            items.insert(0, item(BackupKind::Daily, day));
            let _ = rotate(&mut items, keep);
        }
        let names = |k: BackupKind| -> Vec<String> {
            items
                .iter()
                .filter(|i| i.kind == k)
                .map(|i| i.name.clone())
                .collect()
        };
        (
            names(BackupKind::Daily),
            names(BackupKind::Weekly),
            names(BackupKind::Monthly),
        )
    }

    #[test]
    fn retention_over_sixty_days_keeps_the_expected_set() {
        let keep = |daily, weekly, monthly| Keep {
            daily,
            weekly,
            monthly,
        };
        let s = |v: &[&str]| -> Vec<String> { v.iter().map(|x| (*x).to_owned()).collect() };
        // (keep, daily, weekly, monthly). Each backup is rotated in as it is
        // made, so the daily one that ages out first in a week (its Monday,
        // days 4, 11, …, 53) becomes the week's weekly one, and the weekly
        // one that ages out first in a month its monthly one (January: days
        // 0 to 30, February: from day 31).
        let cases = [
            (
                keep(7, 4, 0),
                s(&["d59", "d58", "d57", "d56", "d55", "d54", "d53"]),
                s(&["d46", "d39", "d32", "d25"]),
                s(&[]),
            ),
            (
                keep(7, 4, 3),
                s(&["d59", "d58", "d57", "d56", "d55", "d54", "d53"]),
                s(&["d46", "d39", "d32", "d25"]),
                s(&["d0"]),
            ),
            (
                keep(3, 2, 2),
                s(&["d59", "d58", "d57"]),
                s(&["d53", "d46"]),
                s(&["d32", "d0"]),
            ),
            (keep(1, 0, 0), s(&["d59"]), s(&[]), s(&[])),
            (keep(1, 1, 12), s(&["d59"]), s(&["d53"]), s(&["d32", "d0"])),
            (
                keep(30, 0, 0),
                (30..60).rev().map(|d| format!("d{d}")).collect(),
                s(&[]),
                s(&[]),
            ),
        ];
        for (k, daily, weekly, monthly) in cases {
            let (d, w, m) = sixty_days(k);
            assert_eq!((&d, &w, &m), (&daily, &weekly, &monthly), "{k:?}");
            assert!(d.len() <= k.daily && w.len() <= k.weekly && m.len() <= k.monthly);
        }
    }

    #[test]
    fn months_and_weeks_are_counted_in_utc() {
        assert_eq!(month_of(0), 1970 * 12);
        assert_eq!(month_of(30 * DAY_MS), 1970 * 12);
        assert_eq!(month_of(31 * DAY_MS), 1970 * 12 + 1);
        assert_eq!(month_of(-1), 1969 * 12 + 11);
    }

    fn workspace(dir: &tempfile::TempDir) -> (WorkspaceLayout, crate::Engine) {
        let layout = WorkspaceLayout::new(dir.path().join("Personal"));
        let engine = crate::Engine::open(&layout, crate::EngineConfig::new(crate::Role::Cli))
            .unwrap_or_else(|e| panic!("{e:?}"));
        (layout, engine)
    }

    #[test]
    fn a_damaged_copy_is_never_renamed_into_place() {
        let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
        let (layout, engine) = workspace(&dir);
        let folder = BackupFolder::new(dir.path().join("backups"));
        let first = folder
            .create(&layout, BackupKind::Manual, 1_000, "test")
            .unwrap_or_else(|e| panic!("{e:?}"));
        DAMAGE.with(|d| d.set(true));
        let err = folder
            .create(&layout, BackupKind::Daily, 2_000, "test")
            .unwrap_err();
        assert_eq!(err.code, gk_api::ErrorCode::Storage, "{err:?}");
        // Only the first backup is listed, and no part file is left.
        let names: Vec<String> = folder.list().into_iter().map(|b| b.name).collect();
        assert_eq!(names, std::slice::from_ref(&first.name));
        let left: Vec<String> = fs::read_dir(folder.root())
            .unwrap_or_else(|e| panic!("{e}"))
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.ends_with(".db") || n.ends_with(".part"))
            .collect();
        assert_eq!(left, [format!("{}.db", first.name)]);
        // The backup that was kept still checks out.
        assert!(folder.verify(&first.name).map(|c| c.ok).unwrap_or(false));
        engine.close();
    }

    #[test]
    fn pruning_leaves_files_it_did_not_make() {
        let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
        let (layout, engine) = workspace(&dir);
        let root = dir.path().join("backups");
        let folder = BackupFolder::new(&root);
        fs::create_dir_all(root.join(BLOBS).join("ab")).unwrap_or_else(|e| panic!("{e}"));
        let strangers = [
            root.join("notes.txt"),
            root.join("holiday.db.txt"),
            root.join(BLOBS).join("ab").join("readme.txt"),
            root.join(BLOBS).join("ab").join("a".repeat(64)),
        ];
        for path in &strangers {
            fs::write(path, b"mine").unwrap_or_else(|e| panic!("{e}"));
        }
        // A snapshot file the list doesn't name: not ours to remove.
        fs::write(root.join("2020-01-01T000000Z.db"), b"x").unwrap_or_else(|e| panic!("{e}"));
        let keep = Keep {
            daily: 1,
            weekly: 0,
            monthly: 0,
        };
        for day in 0..5 {
            folder
                .create_keeping(&layout, BackupKind::Daily, day * DAY_MS, "test", keep)
                .unwrap_or_else(|e| panic!("{e:?}"));
        }
        for path in &strangers {
            assert!(path.is_file(), "{} was removed", path.display());
        }
        assert!(root.join("2020-01-01T000000Z.db").is_file());
        let daily: Vec<_> = folder
            .list()
            .into_iter()
            .filter(|b| b.kind == BackupKind::Daily)
            .collect();
        assert_eq!(daily.len(), 1);
        engine.close();
    }
}
