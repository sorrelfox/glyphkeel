// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Versions of attached files.
//!
//! Every attachment has versions numbered from 1 (`attachment_versions`),
//! each with its own stored file. `attachments.version_id` names the
//! current one, and the attachment row holds a copy of its content
//! columns, so what shows, covers and searches files reads the row alone.
//!
//! - Uploading a new version stores the file, adds the version and makes
//!   it current. Content the same as the current version's changes
//!   nothing.
//! - Restoring an earlier version adds its content again as a new version,
//!   sharing its stored file: history only ever grows.
//! - The workspace keeps at most `file_versions_max` versions of a file
//!   outside the trash; each new version moves the oldest beyond that to
//!   the trash, from where it can come back or is purged.
//! - Deleting one version is for good: its row, its history's values and
//!   its stored file when nothing else uses it. The current version can't
//!   go to the trash or be deleted.
//!
//! History records a version's life as `created` and `trashed` of entity
//! `attachment_version`, and the attachment's current version as its
//! `version` field (the version's ID), so Undo of an upload makes the
//! earlier version current again and moves the new one to the trash.

use std::sync::{Arc, Mutex, PoisonError};

use gk_api::ops::common::{Actor, ActorKind};
use gk_api::ops::file::{
    Attachment, FileDeleteVersion, FileRef, FileRestoreVersion, FileUploadVersion,
    FileUploadVersionInput, FileVersion, FileVersionChange, FileVersionList, FileVersionRef,
    FileVersions,
};
use gk_api::{OpError, Operation, descriptor};
use gk_core::Id;
use gk_store::StoreError;
use gk_store::rusqlite::{OptionalExtension, Row, Transaction, params};
use serde_json::{Value, json};

use super::desc;
use super::file::{self, Prepared};
use super::lookup::{b, id_at};
use super::relation::bump;
use super::settings;
use crate::failure::Failure;
use crate::messages;
use crate::registry::{CommandFn, Registry};
use crate::time::rfc3339;
use crate::write::WriteCtx;

/// History's name for a version of an attachment.
pub(crate) const ENTITY: &str = "attachment_version";
/// History's field of an attachment for its current version.
pub(crate) const CURRENT: &str = "version";

pub(super) fn register(r: &mut Registry) {
    r.query::<FileVersionList, _>(desc::<FileVersionList>(), |q, input: FileRef| {
        let id = file::find(q.tx, &input.attachment)?;
        Ok(FileVersions {
            file: file::load(q.tx, id)?,
            versions: list(q.tx, id)?,
            keep: settings::load(q.tx)?.file_versions_max,
        })
    });
    r.engine_op::<FileUploadVersion, _>(desc::<FileUploadVersion>(), upload_op);
    r.command::<FileRestoreVersion, _>(desc::<FileRestoreVersion>(), restore);
    r.engine_op::<FileDeleteVersion, _>(desc::<FileDeleteVersion>(), delete_op);
}

fn json_failure(e: &serde_json::Error) -> Failure {
    Failure::Op(messages::storage(
        "storage-json",
        &[("error", e.to_string())],
    ))
}

fn upload_op(
    engine: &crate::engine::Engine,
    ctx: &crate::Context,
    input: FileUploadVersionInput,
) -> Result<FileVersionChange, OpError> {
    // The new content is read as a file of the same name, for its type.
    let name = engine
        .store()
        .read(|tx| {
            let id = file::find(tx, &input.attachment)?;
            Ok::<String, Failure>(tx.query_row(
                "SELECT file_name FROM attachments WHERE id = ?1",
                [b(id)],
                |r| r.get(0),
            )?)
        })
        .map_err(OpError::from)?;
    let prepared = Arc::new(file::prepare_content(
        engine,
        ctx,
        input.path.as_ref(),
        input.data_base64.as_ref(),
        Some(name),
    )?);
    let value = serde_json::to_value(&input)
        .map_err(|e| messages::storage("storage-json", &[("error", e.to_string())]))?;
    let for_command = Arc::clone(&prepared);
    let attachment = input.attachment.clone();
    let f: CommandFn = Arc::new(move |w, _| {
        let id = file::find(w.tx(), &attachment)?;
        let change = upload(w, id, &for_command)?;
        serde_json::to_value(change).map_err(|e| json_failure(&e))
    });
    let op = descriptor(FileUploadVersion::ID)
        .ok_or_else(|| OpError::storage("file.upload_version is not in the catalog"))?;
    let output = engine.execute_command(ctx, op, f, value)?;
    file::make_thumbnail(engine, &prepared);
    engine.index_file_now(&prepared.sha256);
    serde_json::from_value(output)
        .map_err(|e| messages::storage("storage-json", &[("error", e.to_string())]))
}

fn delete_op(
    engine: &crate::engine::Engine,
    ctx: &crate::Context,
    input: FileVersionRef,
) -> Result<FileVersionChange, OpError> {
    let unused = Arc::new(Mutex::new(Vec::new()));
    let out = Arc::clone(&unused);
    let value = serde_json::to_value(&input)
        .map_err(|e| messages::storage("storage-json", &[("error", e.to_string())]))?;
    let f: CommandFn = Arc::new(move |w, _| {
        let (change, files) = delete(w, &input)?;
        *out.lock().unwrap_or_else(PoisonError::into_inner) = files;
        serde_json::to_value(change).map_err(|e| json_failure(&e))
    });
    let op = descriptor(FileDeleteVersion::ID)
        .ok_or_else(|| OpError::storage("file.delete_version is not in the catalog"))?;
    let output = engine.execute_command(ctx, op, f, value)?;
    let unused = std::mem::take(&mut *unused.lock().unwrap_or_else(PoisonError::into_inner));
    file::remove_unused_files(engine.store(), &unused).map_err(OpError::from)?;
    serde_json::from_value(output)
        .map_err(|e| messages::storage("storage-json", &[("error", e.to_string())]))
}

/// The content columns of a version.
struct Content {
    mime: String,
    size: i64,
    sha256: String,
    width: Option<u32>,
    height: Option<u32>,
}

/// Uploads the stored file `p` as a new version of attachment `id`.
pub(crate) fn upload(
    w: &mut WriteCtx<'_>,
    id: Id,
    p: &Prepared,
) -> Result<FileVersionChange, Failure> {
    let owner = file::owner_of(w.tx(), id)?;
    file::ensure_writable(w.tx(), &owner)?;
    let current: String = w.tx().query_row(
        "SELECT sha256 FROM attachments WHERE id = ?1",
        [b(id)],
        |r| r.get(0),
    )?;
    if current == p.sha256 {
        return unchanged(w, id);
    }
    file::ensure_stored(w, &p.sha256, &p.bytes)?;
    add(
        w,
        id,
        owner.project,
        &Content {
            mime: p.mime.to_owned(),
            size: i64::try_from(p.bytes.len()).unwrap_or(i64::MAX),
            sha256: p.sha256.clone(),
            width: p.size.map(|s| s.0),
            height: p.size.map(|s| s.1),
        },
    )
}

fn unchanged(w: &WriteCtx<'_>, id: Id) -> Result<FileVersionChange, Failure> {
    Ok(FileVersionChange {
        file: file::load(w.tx(), id)?,
        version: None,
        unchanged: true,
        pruned: Vec::new(),
        group: w.group_if_changed(),
    })
}

/// Adds `content` as the newest version of attachment `id`, makes it
/// current and moves the oldest versions beyond the workspace's limit to
/// the trash.
fn add(
    w: &mut WriteCtx<'_>,
    id: Id,
    project: Id,
    content: &Content,
) -> Result<FileVersionChange, Failure> {
    let number: i64 = w.tx().query_row(
        "SELECT coalesce(max(number), 0) + 1 FROM attachment_versions WHERE attachment_id = ?1",
        [b(id)],
        |r| r.get(0),
    )?;
    let vid = Id::generate_at(u64::try_from(w.now()).unwrap_or(0));
    let caller = w.caller().clone();
    w.tx().execute(
        "INSERT INTO attachment_versions (id, attachment_id, number, mime, size, sha256, width,
                                          height, actor_kind, actor_name, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
        params![
            b(vid),
            b(id),
            number,
            content.mime,
            content.size,
            content.sha256,
            content.width,
            content.height,
            caller.actor.kind.as_str(),
            caller.actor.name,
            w.now()
        ],
    )?;
    let pid = Some(project);
    w.record_field(ENTITY, vid, pid, "created", None, Some(Value::Bool(true)));
    set_current(w, id, vid, pid)?;
    let pruned = prune(w, id, pid)?;
    Ok(FileVersionChange {
        file: file::load(w.tx(), id)?,
        version: Some(version(w.tx(), vid)?),
        unchanged: false,
        pruned,
        group: w.group_if_changed(),
    })
}

/// Moves the oldest versions of attachment `id` beyond the workspace's
/// limit to the trash, never the current one.
fn prune(w: &mut WriteCtx<'_>, id: Id, project: Option<Id>) -> Result<Vec<FileVersion>, Failure> {
    let keep = i64::from(settings::load(w.tx())?.file_versions_max.max(1));
    let live: i64 = w.tx().query_row(
        "SELECT count(*) FROM attachment_versions WHERE attachment_id = ?1 AND deleted_at IS NULL",
        [b(id)],
        |r| r.get(0),
    )?;
    let extra = live - keep;
    if extra <= 0 {
        return Ok(Vec::new());
    }
    let oldest: Vec<Id> = {
        let mut stmt = w.tx().prepare_cached(
            "SELECT v.id FROM attachment_versions v JOIN attachments a ON a.id = v.attachment_id
              WHERE v.attachment_id = ?1 AND v.deleted_at IS NULL AND v.id <> a.version_id
              ORDER BY v.number LIMIT ?2",
        )?;
        stmt.query_map(params![b(id), extra], |r| id_at(r, 0))?
            .collect::<Result<Vec<_>, _>>()?
    };
    let mut out = Vec::new();
    for vid in oldest {
        set_live(
            w,
            vid,
            project,
            crate::ops::trash::TRASHED,
            Some(Value::Bool(true)),
        )?;
        out.push(version(w.tx(), vid)?);
    }
    Ok(out)
}

fn restore(w: &mut WriteCtx<'_>, input: FileVersionRef) -> Result<FileVersionChange, Failure> {
    let id = file::find(w.tx(), &input.attachment)?;
    let owner = file::owner_of(w.tx(), id)?;
    file::ensure_writable(w.tx(), &owner)?;
    let v = by_number(w.tx(), id, input.version)?;
    if v.current {
        return unchanged(w, id);
    }
    let size = i64::try_from(v.size).unwrap_or(i64::MAX);
    if !gk_store::has_file(w.layout(), &v.sha256, v.size) {
        return Err(messages::conflict("file-content-gone", &[]).into());
    }
    add(
        w,
        id,
        owner.project,
        &Content {
            mime: v.mime,
            size,
            sha256: v.sha256,
            width: v.width,
            height: v.height,
        },
    )
}

/// Deletes the version `input` names for good; returns the change and the
/// stored files nothing uses any more, to remove after the commit.
fn delete(
    w: &mut WriteCtx<'_>,
    input: &FileVersionRef,
) -> Result<(FileVersionChange, Vec<String>), Failure> {
    let id = file::find(w.tx(), &input.attachment)?;
    let owner = file::owner_of(w.tx(), id)?;
    file::ensure_writable(w.tx(), &owner)?;
    let v = by_number(w.tx(), id, input.version)?;
    if v.current {
        return Err(Failure::Op(messages::hint(
            messages::conflict(
                "file-version-delete-current",
                &[("version", v.number.to_string())],
            ),
            "file-version-delete-current-hint",
            &[],
        )));
    }
    let vid: Id =
        v.id.parse()
            .map_err(|e: gk_core::IdError| Failure::Store(StoreError::Corrupt(e.to_string())))?;
    let unused = purge(w, vid)?;
    if let Some(task) = owner.task {
        bump(w, task)?;
    }
    w.record_field(
        ENTITY,
        vid,
        Some(owner.project),
        crate::ops::trash::PURGED,
        Some(json!({ "items": 1, "version": v.number })),
        None,
    );
    Ok((
        FileVersionChange {
            file: file::load(w.tx(), id)?,
            version: Some(v),
            unchanged: false,
            pruned: Vec::new(),
            group: w.group_if_changed(),
        },
        unused,
    ))
}

/// Deletes version `vid` and the values of its history for good, and its
/// blob row when nothing else uses it. Returns the hashes whose blob row
/// went, for their stored files to go after the commit.
pub(crate) fn purge(w: &WriteCtx<'_>, vid: Id) -> Result<Vec<String>, Failure> {
    let sha: String = w.tx().query_row(
        "SELECT sha256 FROM attachment_versions WHERE id = ?1",
        [b(vid)],
        |r| r.get(0),
    )?;
    crate::ops::trash::scrub(w, &[vid])?;
    w.tx()
        .execute("DELETE FROM attachment_versions WHERE id = ?1", [b(vid)])?;
    file::drop_unused_rows(w, &[sha])
}

/// Makes version `vid` the current version of attachment `id` and records
/// it.
fn set_current(w: &mut WriteCtx<'_>, id: Id, vid: Id, project: Option<Id>) -> Result<(), Failure> {
    let before = raw_current(w.tx(), id)?;
    let after = Some(Value::String(vid.to_string()));
    if before == after {
        return Ok(());
    }
    let n = w.tx().execute(
        "UPDATE attachments SET (version_id, mime, size, sha256, width, height) =
           (SELECT id, mime, size, sha256, width, height FROM attachment_versions
             WHERE id = ?2 AND attachment_id = ?1)
          WHERE id = ?1
            AND EXISTS (SELECT 1 FROM attachment_versions WHERE id = ?2 AND attachment_id = ?1)",
        params![b(id), b(vid)],
    )?;
    if n == 0 {
        return Err(messages::conflict("file-version-gone", &[]).into());
    }
    file::reindex(w, id)?;
    if let Some(task) = file::owner_of(w.tx(), id)?.task {
        bump(w, task)?;
    }
    w.record_field(file::ENTITY, id, project, CURRENT, before, after);
    Ok(())
}

/// The current version of attachment `id`, as history records it: the
/// version's ID.
pub(crate) fn raw_current(tx: &Transaction<'_>, id: Id) -> Result<Option<Value>, StoreError> {
    let v: Option<Option<Vec<u8>>> = tx
        .query_row(
            "SELECT version_id FROM attachments WHERE id = ?1",
            [b(id)],
            |r| r.get(0),
        )
        .optional()?;
    Ok(v.flatten()
        .and_then(|bytes| Id::from_slice(&bytes).ok())
        .map(|v| Value::String(v.to_string())))
}

/// Sets the current version of attachment `id` back to the one `value`
/// names, for revert and Undo.
pub(crate) fn apply_current(
    w: &mut WriteCtx<'_>,
    id: Id,
    project: Option<Id>,
    value: Option<Value>,
) -> Result<(), Failure> {
    let Some(vid) = value
        .as_ref()
        .and_then(Value::as_str)
        .and_then(|t| t.parse::<Id>().ok())
    else {
        return Err(messages::conflict("file-version-gone", &[]).into());
    };
    let live: Option<bool> = w
        .tx()
        .query_row(
            "SELECT deleted_at IS NULL FROM attachment_versions WHERE id = ?1",
            [b(vid)],
            |r| r.get(0),
        )
        .optional()?;
    if live != Some(true) {
        return Err(messages::conflict("file-version-gone", &[]).into());
    }
    set_current(w, id, vid, project)
}

/// Whether version `vid` is live, as `created` (`true` while live) or
/// `trashed` (`true` while in the trash) records it.
pub(crate) fn raw_life(
    tx: &Transaction<'_>,
    vid: Id,
    field: &str,
) -> Result<Option<Value>, StoreError> {
    let live: Option<bool> = tx
        .query_row(
            "SELECT deleted_at IS NULL FROM attachment_versions WHERE id = ?1",
            [b(vid)],
            |r| r.get(0),
        )
        .optional()?;
    Ok(live
        .filter(|l| *l == (field == "created"))
        .map(|_| Value::Bool(true)))
}

/// Moves version `vid` to the trash or back, as `field` (`created` or
/// `trashed`) set to `value` asks, and records the change. The current
/// version stays.
pub(crate) fn set_live(
    w: &mut WriteCtx<'_>,
    vid: Id,
    project: Option<Id>,
    field: &str,
    value: Option<Value>,
) -> Result<(), Failure> {
    let live = (field == "created") == value.is_some();
    let before = raw_life(w.tx(), vid, field)?;
    if before == value {
        return Ok(());
    }
    let (attachment, sha256, size, current): (Id, String, i64, bool) = w.tx().query_row(
        "SELECT v.attachment_id, v.sha256, v.size, a.version_id IS v.id
           FROM attachment_versions v JOIN attachments a ON a.id = v.attachment_id
          WHERE v.id = ?1",
        [b(vid)],
        |r| Ok((id_at(r, 0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
    )?;
    if live {
        if !gk_store::has_file(w.layout(), &sha256, u64::try_from(size).unwrap_or(0)) {
            return Err(messages::conflict("file-content-gone", &[]).into());
        }
        w.tx().execute(
            "UPDATE attachment_versions SET deleted_at = NULL, deleted_group = NULL WHERE id = ?1",
            [b(vid)],
        )?;
    } else {
        if current {
            return Err(messages::conflict("file-version-current", &[]).into());
        }
        w.tx().execute(
            "UPDATE attachment_versions SET deleted_at = ?2, deleted_group = ?3 WHERE id = ?1",
            params![b(vid), w.now(), b(w.group())],
        )?;
    }
    if let Some(task) = file::owner_of(w.tx(), attachment)?.task {
        bump(w, task)?;
    }
    w.record_field(ENTITY, vid, project, field, before, value);
    Ok(())
}

const VERSION_COLUMNS: &str = "v.id, v.number, v.id IS a.version_id, v.mime, v.size, v.sha256,
    v.width, v.height, v.actor_kind, v.actor_name, v.created_at, a.file_name";

fn version_row(r: &Row<'_>) -> gk_store::rusqlite::Result<FileVersion> {
    let mime: String = r.get(3)?;
    let name: String = r.get(11)?;
    let size = |i| -> gk_store::rusqlite::Result<Option<u32>> {
        Ok(r.get::<_, Option<i64>>(i)?
            .and_then(|v| u32::try_from(v).ok()))
    };
    Ok(FileVersion {
        id: id_at(r, 0)?.to_string(),
        number: u32::try_from(r.get::<_, i64>(1)?).unwrap_or(1),
        current: r.get(2)?,
        kind: file::kind(&mime, &name),
        mime,
        size: u64::try_from(r.get::<_, i64>(4)?).unwrap_or(0),
        sha256: r.get(5)?,
        width: size(6)?,
        height: size(7)?,
        added_by: Actor {
            kind: ActorKind::from_stored(&r.get::<_, String>(8)?),
            name: r.get(9)?,
        },
        created_at: rfc3339(r.get(10)?),
    })
}

/// The versions of attachment `id` outside the trash, newest first.
pub(crate) fn list(tx: &Transaction<'_>, id: Id) -> Result<Vec<FileVersion>, Failure> {
    let mut stmt = tx.prepare_cached(&format!(
        "SELECT {VERSION_COLUMNS} FROM attachment_versions v
           JOIN attachments a ON a.id = v.attachment_id
          WHERE v.attachment_id = ?1 AND v.deleted_at IS NULL
          ORDER BY v.number DESC"
    ))?;
    let rows = stmt
        .query_map([b(id)], version_row)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

/// Version `vid`, in the trash or not.
pub(crate) fn version(tx: &Transaction<'_>, vid: Id) -> Result<FileVersion, Failure> {
    Ok(tx.query_row(
        &format!(
            "SELECT {VERSION_COLUMNS} FROM attachment_versions v
               JOIN attachments a ON a.id = v.attachment_id WHERE v.id = ?1"
        ),
        [b(vid)],
        version_row,
    )?)
}

/// Version `number` of attachment `id`, outside the trash.
pub(crate) fn by_number(tx: &Transaction<'_>, id: Id, number: u32) -> Result<FileVersion, Failure> {
    tx.query_row(
        &format!(
            "SELECT {VERSION_COLUMNS} FROM attachment_versions v
               JOIN attachments a ON a.id = v.attachment_id
              WHERE v.attachment_id = ?1 AND v.number = ?2 AND v.deleted_at IS NULL"
        ),
        params![b(id), number],
        version_row,
    )
    .optional()?
    .ok_or_else(|| {
        Failure::Op(messages::hint(
            messages::not_found("file-version-not-found", &[("version", number.to_string())])
                .with_detail("field", "version"),
            "file-version-not-found-hint",
            &[],
        ))
    })
}

/// Shows attachment `file` as its version `v`: that version's number and
/// content.
pub(crate) fn as_version(file: &mut Attachment, v: &FileVersion) {
    file.version = v.number;
    file.version_at = (v.number > 1).then(|| v.created_at.clone());
    file.mime.clone_from(&v.mime);
    file.kind = v.kind;
    file.size = v.size;
    file.sha256.clone_from(&v.sha256);
    file.width = v.width;
    file.height = v.height;
}
