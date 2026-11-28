// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Work outside single commands: backups and restoring them, purging the
//! trash, removing stored files nothing uses, and the daily jobs that run
//! them in the process holding the jobs lock.

use std::collections::HashSet;
use std::fs;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, SystemTime};

use gk_api::ops::backup::{
    Backup, BackupFrequency, BackupKind, BackupRestored, BackupRun, BackupRunResult, BackupSchedule,
};
use gk_api::ops::common::Via;
use gk_api::ops::trash::{TrashChange, TrashPurgeInput};
use gk_api::{ErrorCode, OpError, descriptor};
use gk_store::LockFile;
use serde_json::{Value, json};

use crate::backup::{BackupFolder, Keep, is_automatic};
use crate::backup_schedule::{self, Due};
use crate::context::Context;
use crate::engine::{Engine, Role};
use crate::failure::{Failure, store_error};
use crate::messages;
use crate::ops::{file, trash};
use crate::registry::CommandFn;
use crate::time::rfc3339;

/// How often a long-running process looks whether a daily job is due.
const CHECK_EVERY_MS: i64 = 10 * 60_000;
/// How often it runs the automation rules set off by due dates and the
/// schedule.
const AUTOMATION_EVERY_MS: i64 = 60_000;
/// How often a long-running process looks whether an automatic backup is
/// due.
const BACKUP_CHECK_EVERY_MS: i64 = 60_000;
/// How long after a failed automatic backup the next try is made.
const BACKUP_RETRY_AFTER_MS: i64 = 3_600_000;
/// How much longer than the schedule's period a one-shot command waits
/// before it makes the automatic backup itself: long-running programs
/// evidently haven't.
const CLI_BACKUP_GRACE_MS: i64 = 2 * 3_600_000;
/// The kind of history row an automatic backup writes, and its operation.
pub(crate) const BACKUP_ENTITY: &str = "backup";
const BACKUP_RUN_OP: &str = "backup.run";

/// When this process last looked for a due automatic backup, and when one
/// last failed.
#[derive(Debug, Default)]
pub(crate) struct BackupChecks {
    checked_at: Option<i64>,
    failed_at: Option<i64>,
}
/// Stored files younger than this are never removed as unused: a file is
/// stored before the row that uses it is committed.
const UNUSED_FILE_AGE: Duration = Duration::from_secs(3600);
/// Leftover temporary files of the file store older than this are removed.
const TEMP_FILE_AGE: Duration = Duration::from_secs(86_400);
/// How long a restore waits for other programs' write transactions.
const RESTORE_BUSY_BUDGET: Duration = Duration::from_secs(30);

/// What one run of the daily jobs did.
#[derive(Debug, Clone, Default)]
pub struct JobsReport {
    /// The daily backup, when one was due.
    pub backup: Option<Backup>,
    /// Items purged from the trash because their time was up.
    pub purged: u64,
    /// Stored files removed because nothing used them.
    pub unused_files: u64,
    /// Occurrences of recurring tasks made because their day came.
    pub occurrences: u64,
}

impl Engine {
    /// This workspace's backup folder: the one the configuration fixed,
    /// else the workspace's `backup_folder` setting, else the default. The
    /// setting is read each time, so a change by another program applies
    /// at once.
    #[must_use]
    pub fn backups(&self) -> BackupFolder {
        if self.backups_fixed {
            return self.backups.clone();
        }
        let chosen = self
            .store
            .read(|tx| Ok::<_, gk_store::StoreError>(crate::ops::settings::load(tx)?.backup_folder))
            .ok()
            .flatten();
        chosen.map_or_else(|| self.backups.clone(), BackupFolder::new)
    }

    fn now(&self) -> i64 {
        (self.clock)()
    }

    fn housekeeping(&self) -> Context {
        Context::user(match self.role {
            Role::App => Via::App,
            Role::Cli => Via::Cli,
            Role::Mcp => Via::Mcp,
        })
    }

    /// Makes a backup of kind `kind` now. Automatic kinds are rotated by
    /// the schedule's keep rules, the others only among their own kind.
    pub fn create_backup(&self, kind: BackupKind) -> Result<Backup, OpError> {
        let keep = if is_automatic(kind) {
            Keep::of(&self.backup_schedule())
        } else {
            Keep::ALL
        };
        self.backups().create_keeping(
            self.store.layout(),
            kind,
            self.now(),
            &self.env.program_version,
            keep,
        )
    }

    /// The automatic backup schedule.
    #[must_use]
    pub fn backup_schedule(&self) -> BackupSchedule {
        self.store
            .read(|tx| {
                Ok::<_, gk_store::StoreError>(crate::ops::settings::load(tx)?.backup_schedule)
            })
            .ok()
            .flatten()
            .unwrap_or_default()
    }

    /// Whether an automatic backup is due now, and when the next one is.
    pub(crate) fn backup_due(&self) -> Due {
        backup_schedule::due(
            &self.backup_schedule(),
            &self.env.zone,
            self.now(),
            self.backups().newest_automatic(),
        )
    }

    /// Whether an automatic backup failed less than an hour ago.
    fn backup_failed_recently(&self) -> bool {
        let now = self.now();
        self.backup_checks
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .failed_at
            .is_some_and(|t| now >= t && now - t < BACKUP_RETRY_AFTER_MS)
    }

    /// For long-running programs, about once a minute: makes the automatic
    /// backup when it is due. After a failure the next try waits an hour.
    pub(crate) fn scheduled_backup_tick(&self) -> Result<Option<Backup>, OpError> {
        let now = self.now();
        {
            let mut checks = self
                .backup_checks
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            let recent =
                |t: Option<i64>, after: i64| t.is_some_and(|t| now >= t && now - t < after);
            if recent(checks.checked_at, BACKUP_CHECK_EVERY_MS)
                || recent(checks.failed_at, BACKUP_RETRY_AFTER_MS)
            {
                return Ok(None);
            }
            checks.checked_at = Some(now);
        }
        let ctx = self.housekeeping();
        self.scheduled_backup(&ctx, true, self.records_backups())
            .map(|run| run.backup)
    }

    /// Whether this program's automatic backups go to the activity when
    /// they succeed: the app's do; an agent server's and the command line's
    /// are made on the side of their work, so only their failures do.
    fn records_backups(&self) -> bool {
        self.role == Role::App
    }

    /// Runs `backup.run`: makes the automatic backup into the backup folder,
    /// or (`only_when_due`) only when the schedule says one is due, and
    /// records the result in the activity. A failure that follows a failure
    /// is not recorded again, so a missing drive notifies once.
    pub fn run_scheduled_backup(
        &self,
        ctx: &Context,
        only_when_due: bool,
    ) -> Result<BackupRun, OpError> {
        self.scheduled_backup(ctx, only_when_due, true)
    }

    fn scheduled_backup(
        &self,
        ctx: &Context,
        only_when_due: bool,
        record_success: bool,
    ) -> Result<BackupRun, OpError> {
        let schedule = self.backup_schedule();
        let due = self.backup_due();
        if only_when_due && !due.now {
            return Ok(BackupRun {
                backup: None,
                missed: false,
                next_backup_at: due.next.map(rfc3339),
            });
        }
        let kind = if schedule.frequency == BackupFrequency::Weekly {
            BackupKind::Weekly
        } else {
            BackupKind::Daily
        };
        let missed = only_when_due && due.missed;
        let made = self.backups().create_keeping(
            self.store.layout(),
            kind,
            self.now(),
            &self.env.program_version,
            Keep::of(&schedule),
        );
        let checks = |failed: Option<i64>| {
            self.backup_checks
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .failed_at = failed;
        };
        match made {
            Ok(backup) => {
                checks(None);
                // A success after a failure is always recorded, so the
                // last result shown is this one.
                if record_success || self.last_automatic().is_some_and(|r| !r.ok) {
                    self.record_backup_run(ctx, Ok(&backup), missed)?;
                }
                let next = self.backup_due();
                Ok(BackupRun {
                    backup: Some(backup),
                    missed,
                    next_backup_at: next.next.map(rfc3339),
                })
            }
            Err(e) => {
                checks(Some(self.now()));
                let again = self.last_automatic().is_some_and(|r| !r.ok);
                if !again && let Err(record) = self.record_backup_run(ctx, Err(&e), missed) {
                    tracing::warn!(error = %record, "the failed backup was not recorded");
                }
                Err(e)
            }
        }
    }

    /// Records an automatic backup's result as a history row of its own,
    /// which the activity lists and the app's notifications hear of.
    fn record_backup_run(
        &self,
        ctx: &Context,
        result: Result<&Backup, &OpError>,
        missed: bool,
    ) -> Result<(), OpError> {
        let mut fields: Vec<(&'static str, Value)> = Vec::new();
        match result {
            Ok(backup) => {
                fields.push(("name", json!(backup.name)));
                fields.push(("kind", json!(backup.kind)));
                fields.push(("size", json!(backup.size)));
            }
            Err(e) => fields.push(("failed", json!(e.message))),
        }
        if missed {
            fields.push(("missed", json!(true)));
        }
        let f: CommandFn = Arc::new(move |w, _| {
            let id = gk_core::Id::generate_at(u64::try_from(w.now()).unwrap_or(0));
            for (field, value) in &fields {
                w.record_field(BACKUP_ENTITY, id, None, field, None, Some(value.clone()));
            }
            Ok(Value::Null)
        });
        let desc = descriptor(BACKUP_RUN_OP).ok_or_else(|| OpError::storage("no backup.run"))?;
        self.execute_command(ctx, desc, f, Value::Null).map(|_| ())
    }

    /// The last automatic backup's result, from the activity.
    #[must_use]
    pub fn last_automatic(&self) -> Option<BackupRunResult> {
        let row: Option<(i64, String)> = self
            .store
            .read(|tx| {
                use gk_store::rusqlite::OptionalExtension;
                tx.query_row(
                    "SELECT at, changes FROM activity
                      WHERE entity_kind = ?1 AND op = ?2 ORDER BY seq DESC LIMIT 1",
                    [BACKUP_ENTITY, BACKUP_RUN_OP],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()
                .map_err(gk_store::StoreError::from)
            })
            .ok()
            .flatten();
        let (at, changes) = row?;
        let changes: Value = serde_json::from_str(&changes).ok()?;
        let after = |field: &str| changes.pointer(&format!("/fields/{field}/after")).cloned();
        let error = after("failed").and_then(|v| v.as_str().map(str::to_owned));
        Some(BackupRunResult {
            at: rfc3339(at),
            ok: error.is_none(),
            name: after("name").and_then(|v| v.as_str().map(str::to_owned)),
            size: after("size").and_then(|v| v.as_u64()),
            error,
            missed: after("missed").and_then(|v| v.as_bool()).unwrap_or(false),
        })
    }

    /// Whether the daily jobs should be looked at again.
    pub(crate) fn daily_jobs_due(&self) -> bool {
        let last = *self
            .last_daily
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        last.is_none_or(|t| self.now() - t >= CHECK_EVERY_MS)
    }

    /// Runs the daily jobs that are due: the automatic backup when the
    /// schedule says so, the purge of items whose time in the trash is up,
    /// and the removal of stored files nothing uses. Long-running programs
    /// call it through [`Engine::jobs_tick`] while they hold the jobs lock.
    pub fn run_daily_jobs(&self) -> Result<JobsReport, OpError> {
        let now = self.now();
        *self
            .last_daily
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(now);
        let mut report = JobsReport::default();
        let ctx = self.housekeeping();
        if !self.backup_failed_recently() {
            match self.scheduled_backup(&ctx, true, self.records_backups()) {
                Ok(run) => report.backup = run.backup,
                Err(e) => tracing::warn!(error = %e, "the automatic backup failed"),
            }
        }
        let (change, unused) = self.purge_command(&ctx, None)?;
        report.purged = change.total;
        report.unused_files =
            file::remove_unused_files(&self.store, &unused).map_err(OpError::from)?;
        report.unused_files += self.sweep_unused_files()?;
        report.occurrences = self.make_occurrences(&ctx)?;
        Ok(report)
    }

    /// Whether the automation rules of due dates and the schedule should be
    /// looked at again.
    pub(crate) fn automation_due(&self) -> bool {
        let last = *self
            .last_automation
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        last.is_none_or(|t| self.now() - t >= AUTOMATION_EVERY_MS || self.now() < t)
    }

    /// Runs `automation.run`: the due date rules for tasks whose due date
    /// came or passed, and the scheduled rules whose time has come. Returns
    /// how many runs of rules it started. Long-running programs call it
    /// every minute through [`Engine::jobs_tick`].
    pub fn run_automation(&self) -> Result<u32, OpError> {
        *self
            .last_automation
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(self.now());
        let ctx = self.housekeeping();
        let f: CommandFn = Arc::new(|w, _| {
            let run = crate::ops::automation::tick_command(w)?;
            serde_json::to_value(run).map_err(|e| {
                Failure::Op(messages::storage(
                    "storage-json",
                    &[("error", e.to_string())],
                ))
            })
        });
        let desc =
            descriptor("automation.run").ok_or_else(|| OpError::storage("no automation.run"))?;
        let output = self.execute_command(&ctx, desc, f, Value::Null)?;
        Ok(output
            .get("runs")
            .and_then(Value::as_u64)
            .and_then(|n| u32::try_from(n).ok())
            .unwrap_or(0))
    }

    /// Runs `recurrence.run`: makes the occurrences of recurring tasks made
    /// ahead whose day has come. Returns how many were made.
    pub fn make_occurrences(&self, ctx: &Context) -> Result<u64, OpError> {
        let f: CommandFn = Arc::new(|w, _| {
            let run = crate::ops::recurrence::run(w)?;
            serde_json::to_value(run).map_err(|e| {
                Failure::Op(messages::storage(
                    "storage-json",
                    &[("error", e.to_string())],
                ))
            })
        });
        let desc =
            descriptor("recurrence.run").ok_or_else(|| OpError::storage("no recurrence.run"))?;
        let output = self.execute_command(ctx, desc, f, Value::Null)?;
        Ok(output
            .get("created")
            .and_then(Value::as_array)
            .map_or(0, |a| a.len() as u64))
    }

    /// For a one-shot command: makes the automatic backup when it is due,
    /// the newest one is two hours older than the schedule's period, and no
    /// other program holds the jobs lock, so a person who only uses agents
    /// and the command line still gets automatic backups.
    pub fn backup_if_overdue(&self) -> Result<Option<Backup>, OpError> {
        let schedule = self.backup_schedule();
        let period = match schedule.frequency {
            BackupFrequency::Off => return Ok(None),
            BackupFrequency::Daily => 24 * 3_600_000,
            BackupFrequency::Weekly => 7 * 24 * 3_600_000,
        };
        let newest = self.backups().newest_automatic();
        if !self.backup_due().now
            || newest.is_some_and(|t| self.now() - t < period + CLI_BACKUP_GRACE_MS)
        {
            return Ok(None);
        }
        let Some(_lock) =
            LockFile::try_acquire(&self.store.layout().jobs_lock()).map_err(|e| store_error(&e))?
        else {
            return Ok(None);
        };
        let ctx = self.housekeeping();
        // Made on the side of another command: only a failure goes to the
        // activity, so the command's own change stays the newest there.
        self.scheduled_backup(&ctx, true, false)
            .map(|run| run.backup)
    }

    /// `backup.run` from the command line or the app. With `scheduled`
    /// from a one-shot command, it does nothing while another program holds
    /// the jobs lock: that program makes the backup when it is due.
    pub(crate) fn backup_run_op(
        &self,
        ctx: &Context,
        scheduled: bool,
    ) -> Result<BackupRun, OpError> {
        if scheduled && self.role == Role::Cli {
            let Some(_lock) = LockFile::try_acquire(&self.store.layout().jobs_lock())
                .map_err(|e| store_error(&e))?
            else {
                return Ok(BackupRun {
                    backup: None,
                    missed: false,
                    next_backup_at: self.backup_due().next.map(rfc3339),
                });
            };
            return self.run_scheduled_backup(ctx, true);
        }
        self.run_scheduled_backup(ctx, scheduled)
    }

    /// Purges trash entries for `trash.purge`: the command, then the stored
    /// files nobody uses any more.
    pub(crate) fn purge_trash(
        &self,
        ctx: &Context,
        input: TrashPurgeInput,
    ) -> Result<TrashChange, OpError> {
        let (change, unused) = self.purge_command(ctx, Some(input))?;
        file::remove_unused_files(&self.store, &unused).map_err(OpError::from)?;
        Ok(change)
    }

    /// Runs a purge as the command `trash.purge`: of the entries `input`
    /// names, or (`None`) of those whose time in the trash is up. Returns
    /// the result and the stored files to remove.
    fn purge_command(
        &self,
        ctx: &Context,
        input: Option<TrashPurgeInput>,
    ) -> Result<(TrashChange, Vec<String>), OpError> {
        let unused = Arc::new(Mutex::new(Vec::new()));
        let out = Arc::clone(&unused);
        let f: CommandFn = Arc::new(move |w, _| {
            let mut purged = trash::Purged::default();
            let change = match &input {
                Some(input) => trash::purge(w, input, &mut purged)?,
                None => trash::purge_expired(w, &mut purged)?,
            };
            *out.lock().unwrap_or_else(PoisonError::into_inner) = purged.unused_files;
            serde_json::to_value(change).map_err(|e| {
                Failure::Op(messages::storage(
                    "storage-json",
                    &[("error", e.to_string())],
                ))
            })
        });
        let desc = descriptor("trash.purge").ok_or_else(|| OpError::storage("no trash.purge"))?;
        let output = self.execute_command(ctx, desc, f, Value::Null)?;
        let change: TrashChange = serde_json::from_value(output)
            .map_err(|e| messages::storage("storage-json", &[("error", e.to_string())]))?;
        let unused = std::mem::take(&mut *unused.lock().unwrap_or_else(PoisonError::into_inner));
        Ok((change, unused))
    }

    /// Removes stored files that no blob row knows and that are older than
    /// an hour, and leftover temporary files older than a day. Returns how
    /// many went.
    pub fn sweep_unused_files(&self) -> Result<u64, OpError> {
        let known: HashSet<String> = self
            .store
            .read(|tx| {
                let mut stmt = tx.prepare("SELECT sha256 FROM blobs")?;
                let rows = stmt
                    .query_map([], |r| r.get::<_, String>(0))?
                    .collect::<Result<HashSet<_>, _>>()?;
                Ok::<_, Failure>(rows)
            })
            .map_err(OpError::from)?;
        let layout = self.store.layout();
        let old = |path: &std::path::Path, age: Duration| {
            fs::metadata(path)
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| SystemTime::now().duration_since(t).ok())
                .is_some_and(|d| d >= age)
        };
        let mut removed = 0;
        let Ok(dirs) = fs::read_dir(layout.files_dir()) else {
            return Ok(0);
        };
        for dir in dirs.flatten() {
            let is_temp = dir.file_name() == "tmp";
            let Ok(files) = fs::read_dir(dir.path()) else {
                continue;
            };
            for f in files.flatten() {
                let path = f.path();
                let name = f.file_name().to_string_lossy().into_owned();
                if is_temp {
                    if old(&path, TEMP_FILE_AGE) && fs::remove_file(&path).is_ok() {
                        removed += 1;
                    }
                } else if layout.blob_path(&name).is_some()
                    && !known.contains(&name)
                    && old(&path, UNUSED_FILE_AGE)
                    && gk_store::remove_file(layout, &name).is_ok()
                {
                    removed += 1;
                }
            }
        }
        Ok(removed)
    }

    /// Replaces the workspace with the backup `name`, for the person only:
    /// after a confirmation, checks the backup, backs up the current state,
    /// puts the stored files back, brings the copy to this program's schema
    /// and copies it into the live database. Every program that had the
    /// workspace open, this one included, must restart afterwards.
    ///
    /// The command line refuses while the app has the workspace open; the
    /// app restores itself. The migrate lock keeps two restores (or a
    /// restore and an upgrade) apart.
    pub fn restore_backup(&self, ctx: &Context, name: &str) -> Result<BackupRestored, OpError> {
        let desc =
            descriptor("backup.restore").ok_or_else(|| OpError::storage("no backup.restore"))?;
        if ctx.is_agent() {
            return Err(messages::error(
                ErrorCode::Forbidden,
                "backup-restore-app-only",
                &[("op", desc.id.to_owned())],
            ));
        }
        let folder = self.backups();
        let (path, restored) = folder.database_of(name)?;
        self.ask_confirmation(ctx, desc, desc, &json!({ "name": name }))?;
        let layout = self.store.layout().clone();
        let _app = if self.role == Role::App {
            None
        } else {
            match LockFile::try_acquire(&layout.app_lock()).map_err(|e| store_error(&e))? {
                Some(lock) => Some(lock),
                None => {
                    return Err(messages::hint(
                        messages::tag(
                            OpError::new(
                                ErrorCode::Busy,
                                messages::text("backup-restore-app-open", &[]),
                            ),
                            "backup-restore-app-open",
                            &[],
                        ),
                        "backup-restore-app-open-hint",
                        &[],
                    ));
                }
            }
        };
        let _migrate = LockFile::acquire(&layout.migrate_lock()).map_err(|e| store_error(&e))?;
        let problems = gk_store::check_integrity(&path, true).map_err(|e| store_error(&e))?;
        if !problems.is_empty() {
            let args = [("name", name.to_owned())];
            return Err(messages::tag(
                OpError::conflict(messages::text("backup-restore-damaged", &args)),
                "backup-restore-damaged",
                &args,
            )
            .with_detail("problems", problems));
        }
        let missing = folder.missing_files(name)?;
        if !missing.is_empty() {
            let args = [
                ("name", name.to_owned()),
                ("count", missing.len().to_string()),
            ];
            return Err(messages::tag(
                OpError::conflict(messages::text("backup-restore-missing-files", &args)),
                "backup-restore-missing-files",
                &args,
            )
            .with_detail("missing", missing));
        }
        let previous = self.create_backup(BackupKind::PreRestore)?;
        // The file keys the workspace and the backup keep: the restored
        // database must still open the stored files of both.
        let live_keys = gk_store::workspace_keys(layout.root()).unwrap_or((None, Vec::new()));
        let backup_keys = gk_store::file_keys_of(&path).map_err(|e| store_error(&e))?;
        folder.put_files_back(name, &layout)?;
        let copy = layout.root().join(format!(".restore-{}.db", self.now()));
        let result = (|| {
            fs::copy(&path, &copy).map_err(|e| {
                messages::error(
                    ErrorCode::Storage,
                    "backup-copy-failed",
                    &[
                        ("path", path.display().to_string()),
                        ("error", e.to_string()),
                    ],
                )
            })?;
            gk_store::upgrade_copy(&copy).map_err(|e| store_error(&e))?;
            gk_store::replace_database(&layout, &copy, RESTORE_BUSY_BUDGET)
                .map_err(|e| store_error(&e))
        })();
        let _ = fs::remove_file(&copy);
        let _ = fs::remove_file(copy.with_extension("db-journal"));
        result?;
        restore_file_keys(&layout, live_keys, &backup_keys);
        self.upgraded.store(true, Ordering::Release);
        tracing::info!(name, previous = %previous.name, "workspace restored from a backup");
        Ok(BackupRestored { restored, previous })
    }
}

/// After a restore: keeps the file keys of the workspace before it and of
/// the backup in the restored database (the workspace's key still seals
/// new files when it is encrypted), and brings every stored file to the
/// workspace's encryption. Problems are only logged: every file still
/// opens with the keys kept.
fn restore_file_keys(
    layout: &gk_store::WorkspaceLayout,
    (current, live): (Option<gk_store::FileKey>, Vec<gk_store::FileKey>),
    backup: &[gk_store::FileKey],
) {
    let encrypted = gk_store::encryption_of(&layout.database())
        .is_ok_and(|e| e == gk_store::Encryption::Encrypted);
    let mut keys = Vec::new();
    for key in current.iter().chain(&live).chain(backup) {
        if !keys.contains(key) {
            keys.push(key.clone());
        }
    }
    if encrypted && keys.is_empty() {
        match gk_store::FileKey::generate() {
            Ok(key) => keys.push(key),
            Err(e) => tracing::warn!(error = %e, "no file key"),
        }
    }
    if let Err(e) = gk_store::save_file_keys(layout, &keys) {
        tracing::warn!(error = %e, "the file keys were not kept after the restore");
        return;
    }
    let target = if encrypted { keys.first() } else { None };
    match gk_store::convert_blobs(&layout.files_dir(), target, None) {
        Ok(done) if done.failed == 0 && !encrypted && !keys.is_empty() => {
            if let Err(e) = gk_store::save_file_keys(layout, &[]) {
                tracing::warn!(error = %e, "the file keys stayed after the restore");
            }
        }
        Ok(_) => {}
        Err(e) => tracing::warn!(error = %e, "stored files were not converted after the restore"),
    }
    let _ = gk_store::clear_thumbs(layout);
}
