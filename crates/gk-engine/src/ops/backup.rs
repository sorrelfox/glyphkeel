// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! The backup operations: make one now, list, check, restore and delete.
//! The work is in `backup.rs` and in the engine (restoring needs its
//! locks).

use gk_api::ops::backup::{
    BackupCreate, BackupDelete, BackupDeleted, BackupFolderUpdate, BackupKind, BackupList,
    BackupListOp, BackupRestore, BackupRunOp, BackupScheduleUpdate, BackupVerify,
};
use serde_json::Value;

use super::{desc, settings};
use crate::backup::{SCHEDULE_SETTING, SETTING, check_folder};
use crate::registry::Registry;
use crate::time::rfc3339;

pub(super) fn register(r: &mut Registry) {
    r.engine_op::<BackupCreate, _>(desc::<BackupCreate>(), |engine, _, _| {
        engine.create_backup(BackupKind::Manual)
    });
    r.engine_op::<BackupListOp, _>(desc::<BackupListOp>(), |engine, _, _| {
        let folder = engine.backups();
        let items = folder.list();
        Ok(BackupList {
            folder: folder.root().to_string_lossy().into_owned(),
            last_backup_at: folder
                .newest(&[
                    BackupKind::Daily,
                    BackupKind::Weekly,
                    BackupKind::Manual,
                    BackupKind::PreMigration,
                    BackupKind::Safety,
                    BackupKind::PreRestore,
                    BackupKind::Monthly,
                ])
                .map(rfc3339),
            items,
            schedule: engine.backup_schedule(),
            next_backup_at: engine.backup_due().next.map(rfc3339),
            last_automatic: engine.last_automatic(),
        })
    });
    r.engine_op::<BackupRunOp, _>(desc::<BackupRunOp>(), |engine, ctx, input| {
        engine.backup_run_op(ctx, input.scheduled)
    });
    r.command::<BackupScheduleUpdate, _>(desc::<BackupScheduleUpdate>(), |w, input| {
        // An app operation without a command: the pipeline refuses agents
        // and the command line.
        match input.schedule {
            Some(schedule) => {
                crate::backup_schedule::check(&schedule)?;
                settings::set_all(w, &[(SCHEDULE_SETTING, settings::to_value(schedule)?)])
            }
            None => {
                settings::write_raw(w, SCHEDULE_SETTING, None)?;
                let mut change = settings::set_all(w, &[])?;
                if w.has_changes() {
                    change.changed.push(SCHEDULE_SETTING.to_owned());
                }
                Ok(change)
            }
        }
    });
    r.engine_op::<BackupVerify, _>(desc::<BackupVerify>(), |engine, _, input| {
        engine.backups().verify(&input.name)
    });
    r.engine_op::<BackupRestore, _>(desc::<BackupRestore>(), |engine, ctx, input| {
        engine.restore_backup(ctx, &input.name)
    });
    r.command::<BackupFolderUpdate, _>(desc::<BackupFolderUpdate>(), |w, input| {
        // Only the app reaches it: it is an app operation without a
        // command, so the pipeline refuses agents and the command line.
        let value = match input.folder.as_deref() {
            Some(text) => {
                let folder = check_folder(w.layout(), text)?;
                Value::String(folder.to_string_lossy().into_owned())
            }
            None => Value::Null,
        };
        if value.is_null() {
            settings::write_raw(w, SETTING, None)?;
            let mut change = settings::set_all(w, &[])?;
            if w.has_changes() {
                change.changed.push(SETTING.to_owned());
            }
            Ok(change)
        } else {
            settings::set_all(w, &[(SETTING, value)])
        }
    });
    r.engine_op::<BackupDelete, _>(desc::<BackupDelete>(), |engine, _, input| {
        let files_removed = engine.backups().delete(&input.name)?;
        Ok(BackupDeleted {
            name: input.name,
            files_removed,
        })
    });
}
