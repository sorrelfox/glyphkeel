// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Local git repositories linked to projects, and the commits in them that
//! mention tasks.
//!
//! Linking, changing and unlinking a repository are history's `record`
//! field of entity `repository`: its name and web home, shared with the
//! workspace. Its folder is this computer's own setting
//! ([`crate::DeviceSettings`]), so another computer, or a workspace imported
//! from an archive, never reads it. A project's branch name template is the
//! `branch_template` field of entity `git_settings` (by the project's ID).
//! All of it is the person's: the operations are for the app and the
//! command line only.
//!
//! A scan runs `git` outside the write transaction: it reads what is known
//! (each repository's branch tips at its last scan), asks git for the
//! commits on local branches beyond them and for the branches each kept
//! commit is on, then writes what it found in one command. Only commits
//! whose messages mention task keys (current or old, ignoring case) are
//! kept. The index is not history: unlinking a repository forgets it, and
//! a scan reads it again. A repository's first scan sets no automation
//! rule off, so old history doesn't move tasks.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::Path;
use std::sync::Arc;

use gk_api::ops::common::{Actor, ActorKind};
use gk_api::ops::git::{
    BranchTemplateInput, BranchTemplateSet, Commit, GitCommits, GitCommitsInput, GitGet,
    GitGetInput, GitScan, GitScanInput, GitScanOp, GitSettings, GitSettingsChange, PullRef,
    REPOSITORIES_MAX, REPOSITORY_PATH_MAX, Repository, RepositoryAdd, RepositoryAddInput,
    RepositoryChange, RepositoryField, RepositoryRef, RepositoryRemove, RepositoryUpdate,
    RepositoryUpdateInput, ScannedRepository, TaskBranch, TaskCommits, WebHome, WebKind,
};
use gk_api::{OpError, Operation, descriptor};
use gk_core::Id;
use gk_git::host::check_base;
use gk_git::repo::LogCommit;
use gk_git::{BranchParts, DEFAULT_TEMPLATE, Git, HostKind, WebHost};
use gk_store::StoreError;
use gk_store::rusqlite::{OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::desc;
use super::lookup::{self, b, id_at};
use crate::context::Context;
use crate::engine::Engine;
use crate::failure::Failure;
use crate::messages;
use crate::registry::{CommandFn, Registry};
use crate::time::rfc3339;
use crate::write::WriteCtx;

/// History's name for a linked repository.
pub(crate) const ENTITY: &str = "repository";
/// Its recorded field.
pub(crate) const RECORD: &str = "record";
/// History's name for a project's git setting, by the project's ID.
pub(crate) const SETTINGS: &str = "git_settings";
/// Its branch name template.
pub(crate) const TEMPLATE: &str = "branch_template";
/// The most commits `git.commits` returns.
const COMMITS_MAX: u32 = 200;
/// How many commits `git.commits` returns by default.
const COMMITS_DEFAULT: u32 = 50;

pub(super) fn register(r: &mut Registry) {
    r.query::<GitGet, _>(desc::<GitGet>(), |q, input: GitGetInput| {
        let project = lookup::project(q.tx, "project", &input.project)?;
        let paths = q.env.device.paths(project.id);
        settings(q.tx, project.id, &project.key, &paths)
    });
    r.engine_op::<RepositoryAdd, _>(desc::<RepositoryAdd>(), add);
    r.engine_op::<RepositoryUpdate, _>(desc::<RepositoryUpdate>(), update);
    r.engine_op::<RepositoryRemove, _>(desc::<RepositoryRemove>(), remove);
    r.engine_op::<BranchTemplateSet, _>(desc::<BranchTemplateSet>(), |engine, ctx, input| {
        let (project, _) = project_of(engine, ctx, &input.project)?;
        let paths = engine.env().device.paths(project);
        let value = to_json(&input)?;
        let f: CommandFn = Arc::new(move |w, _| encode(&set_template(w, &input, &paths)?));
        run_command::<BranchTemplateSet>(engine, ctx, value, f)
    });
    r.engine_op::<GitScanOp, _>(desc::<GitScanOp>(), scan);
    r.query::<GitCommits, _>(desc::<GitCommits>(), |q, input: GitCommitsInput| {
        commits(q.tx, &input)
    });
}

// ---------------------------------------------------------------------
// Stored links

/// A linked repository as history records it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Record {
    pub(crate) project: String,
    pub(crate) name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) web_kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) web_base: Option<String>,
    pub(crate) created_at: i64,
    pub(crate) created_by_kind: String,
    pub(crate) created_by_name: String,
    pub(crate) updated_at: i64,
}

impl Record {
    fn project_id(&self) -> Result<Id, Failure> {
        self.project
            .parse()
            .map_err(|_| Failure::Store(StoreError::Corrupt("repository project".to_owned())))
    }

    fn web(&self) -> Option<WebHost> {
        let kind = HostKind::parse(self.web_kind.as_deref()?)?;
        Some(WebHost {
            kind,
            base: self.web_base.clone()?,
        })
    }
}

const COLUMNS: &str = "id, project_id, name, web_kind, web_base, created_at, created_by_kind,
                       created_by_name, updated_at";

fn read_row(r: &gk_store::rusqlite::Row<'_>) -> gk_store::rusqlite::Result<(Id, Record)> {
    Ok((
        id_at(r, 0)?,
        Record {
            project: id_at(r, 1)?.to_string(),
            name: r.get(2)?,
            web_kind: r.get(3)?,
            web_base: r.get(4)?,
            created_at: r.get(5)?,
            created_by_kind: r.get(6)?,
            created_by_name: r.get(7)?,
            updated_at: r.get(8)?,
        },
    ))
}

fn load(tx: &Transaction<'_>, id: Id) -> Result<Option<Record>, StoreError> {
    Ok(tx
        .query_row(
            &format!("SELECT {COLUMNS} FROM repositories WHERE id = ?1"),
            [b(id)],
            read_row,
        )
        .optional()?
        .map(|(_, r)| r))
}

/// Repository `id`'s `record` as history records it, or `None`.
pub(crate) fn raw(tx: &Transaction<'_>, id: Id) -> Result<Option<Value>, StoreError> {
    load(tx, id)?
        .map(|r| serde_json::to_value(r).map_err(|e| StoreError::Corrupt(e.to_string())))
        .transpose()
}

fn write_raw(tx: &Transaction<'_>, id: Id, value: Option<&Value>) -> Result<(), Failure> {
    let Some(value) = value else {
        tx.execute("DELETE FROM repositories WHERE id = ?1", [b(id)])?;
        return Ok(());
    };
    let r: Record = serde_json::from_value(value.clone())
        .map_err(|e| Failure::Store(StoreError::Corrupt(e.to_string())))?;
    tx.execute(
        "INSERT INTO repositories (id, project_id, name, web_kind, web_base, created_at,
                                   created_by_kind, created_by_name, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
         ON CONFLICT (id) DO UPDATE SET project_id = excluded.project_id, name = excluded.name,
                web_kind = excluded.web_kind, web_base = excluded.web_base,
                created_at = excluded.created_at, created_by_kind = excluded.created_by_kind,
                created_by_name = excluded.created_by_name, updated_at = excluded.updated_at",
        params![
            b(id),
            b(r.project_id()?),
            r.name,
            r.web_kind,
            r.web_base,
            r.created_at,
            r.created_by_kind,
            r.created_by_name,
            r.updated_at,
        ],
    )?;
    Ok(())
}

/// Forgets what scans read from repository `id`: another folder has
/// another history.
fn forget_index(tx: &Transaction<'_>, id: Id) -> Result<(), Failure> {
    tx.execute("DELETE FROM commits WHERE repository_id = ?1", [b(id)])?;
    tx.execute(
        "DELETE FROM repository_branches WHERE repository_id = ?1",
        [b(id)],
    )?;
    tx.execute(
        "DELETE FROM repository_scans WHERE repository_id = ?1",
        [b(id)],
    )?;
    Ok(())
}

/// Writes back what history recorded of a repository and records it.
pub(crate) fn apply(
    w: &mut WriteCtx<'_>,
    id: Id,
    project: Option<Id>,
    value: Option<Value>,
) -> Result<(), Failure> {
    let before = raw(w.tx(), id)?;
    write_raw(w.tx(), id, value.as_ref())?;
    w.record_field(ENTITY, id, project, RECORD, before, value);
    Ok(())
}

/// Project `project`'s branch name template as history records it.
pub(crate) fn raw_template(tx: &Transaction<'_>, project: Id) -> Result<Option<Value>, StoreError> {
    Ok(template_of(tx, project)?.map(Value::String))
}

fn template_of(tx: &Transaction<'_>, project: Id) -> Result<Option<String>, StoreError> {
    Ok(tx
        .query_row(
            "SELECT branch_template FROM git_settings WHERE project_id = ?1",
            [b(project)],
            |r| r.get(0),
        )
        .optional()?)
}

fn write_template(tx: &Transaction<'_>, project: Id, value: Option<&str>) -> Result<(), Failure> {
    match value {
        Some(t) => tx.execute(
            "INSERT INTO git_settings (project_id, branch_template) VALUES (?1, ?2)
             ON CONFLICT (project_id) DO UPDATE SET branch_template = excluded.branch_template",
            params![b(project), t],
        )?,
        None => tx.execute(
            "DELETE FROM git_settings WHERE project_id = ?1",
            [b(project)],
        )?,
    };
    Ok(())
}

/// Writes back a recorded branch name template and records it.
pub(crate) fn apply_template(
    w: &mut WriteCtx<'_>,
    project: Id,
    value: Option<Value>,
) -> Result<(), Failure> {
    let before = raw_template(w.tx(), project)?;
    write_template(w.tx(), project, value.as_ref().and_then(Value::as_str))?;
    w.record_field(SETTINGS, project, Some(project), TEMPLATE, before, value);
    Ok(())
}

/// The repositories linked to project `project`, oldest first.
fn rows(tx: &Transaction<'_>, project: Id) -> Result<Vec<(Id, Record)>, Failure> {
    let mut stmt = tx.prepare_cached(&format!(
        "SELECT {COLUMNS} FROM repositories WHERE project_id = ?1 ORDER BY created_at, id"
    ))?;
    Ok(stmt
        .query_map([b(project)], read_row)?
        .collect::<Result<Vec<_>, _>>()?)
}

/// `text` without a trailing separator, for comparing folders.
fn tidy_path(text: &str) -> &str {
    let t = text.trim();
    let trimmed = t.trim_end_matches(['/', '\\']);
    if trimmed.is_empty() { t } else { trimmed }
}

/// This computer's folders of a project's repositories, by repository ID.
type Paths = BTreeMap<String, String>;

/// The repository of `project` that `text` names: its ID, its folder on
/// this computer (`paths`) or its name.
fn find(
    tx: &Transaction<'_>,
    project: Id,
    text: &str,
    paths: &Paths,
) -> Result<(Id, Record), Failure> {
    let all = rows(tx, project)?;
    if let Ok(id) = text.trim().parse::<Id>()
        && let Some(found) = all.iter().find(|(i, _)| *i == id)
    {
        return Ok(found.clone());
    }
    let wanted = tidy_path(text);
    if let Some(found) = all.iter().find(|(id, _)| {
        paths
            .get(&id.to_string())
            .is_some_and(|p| tidy_path(p) == wanted)
    }) {
        return Ok(found.clone());
    }
    let named = gk_core::fold(text.trim());
    if let Some(found) = all.iter().find(|(_, r)| gk_core::fold(&r.name) == named) {
        return Ok(found.clone());
    }
    let paths: Vec<&str> = all.iter().map(|(_, r)| r.name.as_str()).collect();
    let error = messages::with(
        "git-repository-not-found",
        &[("repository", text.to_owned())],
        |m| OpError::not_found(m, &paths),
    )
    .with_detail("field", "repository");
    Err(messages::hint(error, "git-repository-not-found-hint", &[]).into())
}

fn web_home(r: &Record) -> Option<WebHome> {
    Some(WebHome {
        kind: WebKind::parse(r.web_kind.as_deref()?)?,
        base: r.web_base.clone()?,
    })
}

struct ScanRow {
    scanned_at: Option<i64>,
    default_branch: Option<String>,
    origin_base: Option<String>,
    error: Option<String>,
}

fn scan_row(tx: &Transaction<'_>, id: Id) -> Result<Option<ScanRow>, Failure> {
    Ok(tx
        .query_row(
            "SELECT scanned_at, default_branch, origin_base, error FROM repository_scans
              WHERE repository_id = ?1",
            [b(id)],
            |r| {
                Ok(ScanRow {
                    scanned_at: r.get(0)?,
                    default_branch: r.get(1)?,
                    origin_base: r.get(2)?,
                    error: r.get(3)?,
                })
            },
        )
        .optional()?)
}

fn output(
    tx: &Transaction<'_>,
    id: Id,
    r: &Record,
    path: Option<String>,
) -> Result<Repository, Failure> {
    let project = lookup::project_by_id(tx, r.project_id()?)?
        .map(|p| p.key)
        .unwrap_or_default();
    let scan = scan_row(tx, id)?;
    let commits: i64 = tx.query_row(
        "SELECT count(*) FROM commits WHERE repository_id = ?1",
        [b(id)],
        |row| row.get(0),
    )?;
    Ok(Repository {
        id: id.to_string(),
        project,
        name: r.name.clone(),
        path,
        web: web_home(r),
        suggested_web_base: scan.as_ref().and_then(|s| s.origin_base.clone()),
        default_branch: scan.as_ref().and_then(|s| s.default_branch.clone()),
        scanned_at: scan.as_ref().and_then(|s| s.scanned_at).map(rfc3339),
        scan_error: scan.as_ref().and_then(|s| s.error.clone()),
        commits: u64::try_from(commits).unwrap_or(0),
        created_by: Actor {
            kind: ActorKind::from_stored(&r.created_by_kind),
            name: r.created_by_name.clone(),
        },
        created_at: rfc3339(r.created_at),
        updated_at: rfc3339(r.updated_at),
    })
}

/// Project `project`'s git setting.
fn settings(
    tx: &Transaction<'_>,
    project: Id,
    key: &str,
    paths: &Paths,
) -> Result<GitSettings, Failure> {
    let branch_template = template_of(tx, project)?;
    let repositories = rows(tx, project)?
        .iter()
        .map(|(id, r)| output(tx, *id, r, paths.get(&id.to_string()).cloned()))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(GitSettings {
        project: key.to_owned(),
        template: branch_template
            .clone()
            .unwrap_or_else(|| DEFAULT_TEMPLATE.to_owned()),
        branch_template,
        repositories,
    })
}

// ---------------------------------------------------------------------
// Changing the setting

/// What git says about a folder the person picked, read before the
/// command.
struct Inspected {
    top: String,
    default_branch: Option<String>,
    origin_base: Option<String>,
}

fn git_failed(field: &str, e: &gk_git::GitError) -> OpError {
    match e {
        gk_git::GitError::Missing(error) => messages::hint(
            messages::error(
                gk_api::ErrorCode::Storage,
                "git-missing",
                &[("error", error.clone())],
            ),
            "git-missing-hint",
            &[],
        ),
        gk_git::GitError::NotARepository(path) => {
            messages::invalid_at(field, "git-not-a-repository", &[("path", path.clone())])
        }
        gk_git::GitError::Failed(error) => {
            messages::invalid_at(field, "git-failed", &[("error", error.clone())])
        }
    }
}

/// The repository at or above `given`, a folder on this computer.
fn inspect(given: &str) -> Result<Inspected, OpError> {
    let given = given.trim();
    if given.is_empty() || given.chars().count() > REPOSITORY_PATH_MAX {
        return Err(messages::invalid_at(
            "path",
            "git-path-length",
            &[("max", REPOSITORY_PATH_MAX.to_string())],
        ));
    }
    let path = std::path::absolute(given).map_err(|_| {
        messages::invalid_at("path", "git-folder-missing", &[("path", given.to_owned())])
    })?;
    if !path.is_dir() {
        return Err(messages::invalid_at(
            "path",
            "git-folder-missing",
            &[("path", path.display().to_string())],
        ));
    }
    let git = Git::at(&path);
    let top = git.toplevel().map_err(|e| git_failed("path", &e))?;
    let git = Git::at(&top);
    Ok(Inspected {
        top: top.to_string_lossy().into_owned(),
        default_branch: git.default_branch().ok().flatten(),
        origin_base: git
            .remote_url("origin")
            .ok()
            .flatten()
            .and_then(|u| gk_git::web_base_from_remote(&u)),
    })
}

/// The web home given, checked: both parts or none.
fn check_web(
    kind: Option<WebKind>,
    base: Option<&str>,
) -> Result<Option<(String, String)>, Failure> {
    match (kind, base.map(str::trim).filter(|b| !b.is_empty())) {
        (None, None) => Ok(None),
        (Some(kind), Some(base)) => {
            let base = check_base(base).map_err(|e| {
                messages::invalid("web_base", "git-web-base", &[("error", e.to_string())])
            })?;
            Ok(Some((kind.as_str().to_owned(), base)))
        }
        (None, Some(_)) => Err(messages::invalid("web_kind", "git-web-both", &[])),
        (Some(_), None) => Err(messages::invalid("web_base", "git-web-both", &[])),
    }
}

fn note_inspected(tx: &Transaction<'_>, id: Id, found: &Inspected) -> Result<(), Failure> {
    tx.execute(
        "INSERT INTO repository_scans (repository_id, default_branch, origin_base)
         VALUES (?1, ?2, ?3)
         ON CONFLICT (repository_id) DO UPDATE SET default_branch = excluded.default_branch,
                origin_base = excluded.origin_base",
        params![b(id), found.default_branch, found.origin_base],
    )?;
    Ok(())
}

fn to_json<T: Serialize>(v: &T) -> Result<Value, OpError> {
    serde_json::to_value(v)
        .map_err(|e| messages::storage("storage-json", &[("error", e.to_string())]))
}

fn run_command<O: Operation>(
    engine: &Engine,
    ctx: &Context,
    input: Value,
    f: CommandFn,
) -> Result<O::Output, OpError> {
    let op = descriptor(O::ID).ok_or_else(|| OpError::storage(O::ID))?;
    let output = engine.execute_command(ctx, op, f, input)?;
    serde_json::from_value(output)
        .map_err(|e| messages::storage("storage-json", &[("error", e.to_string())]))
}

fn encode<T: Serialize>(v: &T) -> Result<Value, Failure> {
    serde_json::to_value(v).map_err(|e| {
        Failure::Op(messages::storage(
            "storage-json",
            &[("error", e.to_string())],
        ))
    })
}

/// The project `text` names, its ID and key, read before a command.
fn project_of(engine: &Engine, ctx: &Context, text: &str) -> Result<(Id, String), OpError> {
    engine
        .store()
        .read(|tx| {
            let _limit = crate::scope::enter(tx, ctx)?;
            let p = lookup::project(tx, "project", text)?;
            lookup::ensure_active(&p)?;
            Ok::<_, Failure>((p.id, p.key))
        })
        .map_err(OpError::from)
}

/// The name a repository gets from its folder: the folder's own name.
fn name_of(top: &str) -> String {
    let name = Path::new(top)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let name = gk_core::clean_line(&name);
    let name: String = name.chars().take(200).collect();
    if name.is_empty() {
        top.chars().take(200).collect()
    } else {
        name
    }
}

fn add(
    engine: &Engine,
    ctx: &Context,
    input: RepositoryAddInput,
) -> Result<RepositoryChange, OpError> {
    let found = Arc::new(inspect(&input.path)?);
    let (project_id, project_key) = project_of(engine, ctx, &input.project)?;
    let device = &engine.env().device;
    let paths = device.paths(project_id);
    if paths
        .values()
        .any(|p| tidy_path(p) == tidy_path(&found.top))
    {
        let error = messages::conflict(
            "git-repository-linked",
            &[("path", found.top.clone()), ("project", project_key)],
        )
        .with_detail("field", "path");
        return Err(error);
    }
    let id = Id::generate();
    // The folder is kept first: a command that fails takes it back.
    device.set_path(project_id, id, Some(&found.top))?;
    let value = to_json(&input)?;
    let for_command = Arc::clone(&found);
    let f: CommandFn = Arc::new(move |w, _| {
        let found = &for_command;
        let project = lookup::project(w.tx(), "project", &input.project)?;
        lookup::ensure_active(&project)?;
        let web = check_web(input.web_kind, input.web_base.as_deref())?;
        if rows(w.tx(), project.id)?.len() >= REPOSITORIES_MAX {
            return Err(messages::invalid(
                "path",
                "git-repositories-max",
                &[("max", REPOSITORIES_MAX.to_string())],
            ));
        }
        let caller = w.caller().actor.clone();
        let record = Record {
            project: project.id.to_string(),
            name: name_of(&found.top),
            web_kind: web.as_ref().map(|(k, _)| k.clone()),
            web_base: web.map(|(_, base)| base),
            created_at: w.now(),
            created_by_kind: caller.kind.as_str().to_owned(),
            created_by_name: caller.name,
            updated_at: w.now(),
        };
        let after = encode(&record)?;
        write_raw(w.tx(), id, Some(&after))?;
        note_inspected(w.tx(), id, found)?;
        w.record_field(ENTITY, id, Some(project.id), RECORD, None, Some(after));
        encode(&RepositoryChange {
            repository: output(w.tx(), id, &record, Some(found.top.clone()))?,
            removed: false,
            group: w.group_if_changed(),
        })
    });
    let result = run_command::<RepositoryAdd>(engine, ctx, value, f);
    if result.is_err() {
        let _ = device.set_path(project_id, id, None);
    }
    result
}

/// The repository `text` names in project `project`, read before a
/// command, with this computer's folders of the project's repositories.
fn repository_of(
    engine: &Engine,
    ctx: &Context,
    project: Id,
    text: &str,
) -> Result<(Id, Paths), OpError> {
    let paths = engine.env().device.paths(project);
    let id = engine
        .store()
        .read(|tx| {
            let _limit = crate::scope::enter(tx, ctx)?;
            Ok::<_, Failure>(find(tx, project, text, &paths)?.0)
        })
        .map_err(OpError::from)?;
    Ok((id, paths))
}

fn update(
    engine: &Engine,
    ctx: &Context,
    input: RepositoryUpdateInput,
) -> Result<RepositoryChange, OpError> {
    let found = input.path.as_deref().map(inspect).transpose()?;
    let (project_id, project_key) = project_of(engine, ctx, &input.project)?;
    let (id, paths) = repository_of(engine, ctx, project_id, &input.repository)?;
    let before = paths.get(&id.to_string()).cloned();
    let mut moved = false;
    if let Some(found) = &found {
        if paths
            .iter()
            .any(|(other, p)| *other != id.to_string() && tidy_path(p) == tidy_path(&found.top))
        {
            return Err(messages::conflict(
                "git-repository-linked",
                &[("path", found.top.clone()), ("project", project_key)],
            )
            .with_detail("field", "path"));
        }
        moved = before
            .as_deref()
            .is_some_and(|b| tidy_path(b) != tidy_path(&found.top));
        engine
            .env()
            .device
            .set_path(project_id, id, Some(&found.top))?;
    }
    let path = found
        .as_ref()
        .map(|f| f.top.clone())
        .or_else(|| before.clone());
    let given = found.is_some();
    let found = found.map(Arc::new);
    let value = to_json(&input)?;
    let f: CommandFn = Arc::new(move |w, _| {
        let project = lookup::project(w.tx(), "project", &input.project)?;
        lookup::ensure_active(&project)?;
        let old = load(w.tx(), id)?.ok_or_else(|| {
            Failure::Op(messages::not_found(
                "git-repository-not-found",
                &[("repository", input.repository.clone())],
            ))
        })?;
        let mut r = old.clone();
        let cleared = input.clear.contains(&RepositoryField::Web);
        if cleared {
            r.web_kind = None;
            r.web_base = None;
        }
        if input.web_kind.is_some() || input.web_base.is_some() {
            let kind = input.web_kind.or_else(|| {
                (!cleared)
                    .then(|| old.web_kind.as_deref().and_then(WebKind::parse))
                    .flatten()
            });
            let base = input
                .web_base
                .clone()
                .or_else(|| (!cleared).then(|| old.web_base.clone()).flatten());
            let web = check_web(kind, base.as_deref())?;
            r.web_kind = web.as_ref().map(|(k, _)| k.clone());
            r.web_base = web.map(|(_, base)| base);
        }
        if r != old {
            r.updated_at = w.now();
            let before = encode(&old)?;
            let after = encode(&r)?;
            write_raw(w.tx(), id, Some(&after))?;
            w.record_field(
                ENTITY,
                id,
                Some(project.id),
                RECORD,
                Some(before),
                Some(after),
            );
        }
        if moved {
            // Another folder has another history.
            forget_index(w.tx(), id)?;
        }
        if let Some(found) = &found {
            note_inspected(w.tx(), id, found)?;
        }
        encode(&RepositoryChange {
            repository: output(w.tx(), id, &r, path.clone())?,
            removed: false,
            group: w.group_if_changed(),
        })
    });
    let result = run_command::<RepositoryUpdate>(engine, ctx, value, f);
    if result.is_err() && given {
        // The folder it had here before comes back.
        let _ = engine
            .env()
            .device
            .set_path(project_id, id, before.as_deref());
    }
    result
}

fn remove(
    engine: &Engine,
    ctx: &Context,
    input: RepositoryRef,
) -> Result<RepositoryChange, OpError> {
    let (project_id, _) = project_of(engine, ctx, &input.project)?;
    let (id, paths) = repository_of(engine, ctx, project_id, &input.repository)?;
    // The folder stays in this computer's settings, so that Undo links the
    // repository again with it; without the link it is never read.
    let path = paths.get(&id.to_string()).cloned();
    let value = to_json(&input)?;
    let f: CommandFn = Arc::new(move |w, _| {
        let project = lookup::project(w.tx(), "project", &input.project)?;
        lookup::ensure_active(&project)?;
        let old = load(w.tx(), id)?.ok_or_else(|| {
            Failure::Op(messages::not_found(
                "git-repository-not-found",
                &[("repository", input.repository.clone())],
            ))
        })?;
        let shown = output(w.tx(), id, &old, path.clone())?;
        let before = raw(w.tx(), id)?;
        write_raw(w.tx(), id, None)?;
        w.record_field(ENTITY, id, Some(project.id), RECORD, before, None);
        encode(&RepositoryChange {
            repository: shown,
            removed: true,
            group: w.group_if_changed(),
        })
    });
    run_command::<RepositoryRemove>(engine, ctx, value, f)
}

fn set_template(
    w: &mut WriteCtx<'_>,
    input: &BranchTemplateInput,
    paths: &Paths,
) -> Result<GitSettingsChange, Failure> {
    let project = lookup::project(w.tx(), "project", &input.project)?;
    lookup::ensure_active(&project)?;
    let template = input
        .template
        .as_deref()
        .map(str::trim)
        .filter(|t| !t.is_empty());
    if let Some(t) = template {
        gk_git::check_template(t).map_err(|e| {
            messages::invalid("template", "git-template", &[("error", e.to_string())])
        })?;
    }
    let after = template.map(|t| Value::String(t.to_owned()));
    apply_template(w, project.id, after)?;
    Ok(GitSettingsChange {
        settings: settings(w.tx(), project.id, &project.key, paths)?,
        group: w.group_if_changed(),
    })
}

// ---------------------------------------------------------------------
// Scanning

/// A repository to scan, as known before.
struct Target {
    id: Id,
    project_key: String,
    name: String,
    /// Its folder on this computer; without one it is not read.
    path: Option<String>,
    scanned: bool,
    tips: BTreeMap<String, String>,
    stored: HashSet<String>,
}

/// One new commit that mentions tasks.
struct Found {
    commit: LogCommit,
    keys: Vec<String>,
}

/// What git said about one repository.
struct Scanned {
    id: Id,
    error: Option<String>,
    /// It has no folder on this computer: nothing is written for it.
    elsewhere: bool,
    /// The `git` program could not be started.
    git_missing: bool,
    first: bool,
    default_branch: Option<String>,
    origin_base: Option<String>,
    branches: BTreeMap<String, String>,
    found: Vec<Found>,
    /// For each branch that moved or is new: the kept commits on it.
    on_branch: Vec<(String, Vec<String>)>,
    removed: Vec<String>,
}

/// The project keys tasks may be named by: every project's current key,
/// its old keys, and the old project keys of tasks that moved.
pub(crate) fn known_keys(tx: &Transaction<'_>) -> Result<Vec<String>, Failure> {
    let mut stmt = tx.prepare_cached(
        "SELECT key FROM projects
         UNION SELECT key FROM project_key_aliases
         UNION SELECT project_key FROM task_key_aliases",
    )?;
    Ok(stmt
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?)
}

fn targets(
    tx: &Transaction<'_>,
    input: &GitScanInput,
    device: &crate::DeviceSettings,
) -> Result<Vec<Target>, Failure> {
    let project = input
        .project
        .as_deref()
        .map(|p| lookup::project(tx, "project", p))
        .transpose()?;
    let mut stmt = tx.prepare_cached(
        "SELECT r.id, r.project_id, p.key, r.name, s.scanned_at IS NOT NULL
           FROM repositories r JOIN projects p ON p.id = r.project_id
           LEFT JOIN repository_scans s ON s.repository_id = r.id
          WHERE p.deleted_at IS NULL AND p.state = 'active'
          ORDER BY p.key, r.created_at, r.id",
    )?;
    let all = stmt
        .query_map([], |r| {
            Ok((
                id_at(r, 0)?,
                id_at(r, 1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, bool>(4)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let wanted = input.repository.as_deref().map(str::trim);
    let mut out = Vec::new();
    let mut paths_of: BTreeMap<Id, Paths> = BTreeMap::new();
    for (id, project_id, key, name, scanned) in all {
        if project.as_ref().is_some_and(|p| p.id != project_id)
            || !crate::scope::allows(tx, project_id)?
        {
            continue;
        }
        let path = paths_of
            .entry(project_id)
            .or_insert_with(|| device.paths(project_id))
            .get(&id.to_string())
            .cloned();
        if let Some(w) = wanted
            && w != id.to_string()
            && !path
                .as_deref()
                .is_some_and(|p| Path::new(tidy_path(w)).starts_with(tidy_path(p)))
        {
            continue;
        }
        let mut tips = BTreeMap::new();
        let mut branches = tx
            .prepare_cached("SELECT name, tip FROM repository_branches WHERE repository_id = ?1")?;
        for row in branches.query_map([b(id)], |r| Ok((r.get(0)?, r.get(1)?)))? {
            let (name, tip): (String, String) = row?;
            tips.insert(name, tip);
        }
        let mut hashes = tx.prepare_cached("SELECT hash FROM commits WHERE repository_id = ?1")?;
        let stored = hashes
            .query_map([b(id)], |r| r.get::<_, String>(0))?
            .collect::<Result<HashSet<_>, _>>()?;
        out.push(Target {
            id,
            project_key: key,
            name,
            path,
            scanned,
            tips,
            stored,
        });
    }
    if out.is_empty()
        && let Some(w) = wanted
    {
        let error = messages::with(
            "git-repository-not-found",
            &[("repository", w.to_owned())],
            |m| OpError::not_found(m, &[] as &[&str]),
        )
        .with_detail("field", "repository");
        return Err(messages::hint(error, "git-repository-not-found-hint", &[]).into());
    }
    Ok(out)
}

/// Runs git for one repository.
fn read_repository(t: &Target, known: &[String], full: bool) -> Scanned {
    let mut out = Scanned {
        id: t.id,
        error: None,
        elsewhere: false,
        git_missing: false,
        first: !t.scanned,
        default_branch: None,
        origin_base: None,
        branches: BTreeMap::new(),
        found: Vec::new(),
        on_branch: Vec::new(),
        removed: Vec::new(),
    };
    let Some(path) = &t.path else {
        out.error = Some(messages::text("git-no-folder-here", &[]));
        out.elsewhere = true;
        return out;
    };
    if !Path::new(path).is_dir() {
        out.error = Some(messages::text(
            "git-folder-missing",
            &[("path", path.clone())],
        ));
        return out;
    }
    let git = Git::at(path);
    let result = (|| -> Result<(), gk_git::GitError> {
        let branches = git.branches()?;
        let seen: Vec<String> = if full {
            Vec::new()
        } else {
            t.tips.values().cloned().collect()
        };
        for commit in git.new_commits(&seen)? {
            let keys: Vec<String> = gk_git::find_keys(&commit.message, known)
                .iter()
                .map(gk_git::Mention::key)
                .collect();
            if !keys.is_empty() {
                out.found.push(Found { commit, keys });
            }
        }
        let kept: HashSet<&str> = t
            .stored
            .iter()
            .map(String::as_str)
            .chain(out.found.iter().map(|f| f.commit.hash.as_str()))
            .collect();
        for (name, tip) in &branches {
            if !full && t.tips.get(name) == Some(tip) {
                continue;
            }
            let on: Vec<String> = if kept.is_empty() {
                Vec::new()
            } else {
                git.reachable(tip)?
                    .into_iter()
                    .filter(|h| kept.contains(h.as_str()))
                    .collect()
            };
            out.on_branch.push((name.clone(), on));
        }
        out.removed = t
            .tips
            .keys()
            .filter(|n| !branches.contains_key(*n))
            .cloned()
            .collect();
        out.branches = branches;
        out.default_branch = git.default_branch().ok().flatten();
        out.origin_base = git
            .remote_url("origin")
            .ok()
            .flatten()
            .and_then(|u| gk_git::web_base_from_remote(&u));
        Ok(())
    })();
    if let Err(e) = result {
        out.error = Some(match e {
            gk_git::GitError::Missing(error) => {
                out.git_missing = true;
                messages::text("git-missing", &[("error", error)])
            }
            e => e.to_string(),
        });
        out.found.clear();
        out.on_branch.clear();
        out.removed.clear();
    }
    out
}

/// Repository `t`, unread: git could not be started for another one, and
/// it would fail the same way, with `error`.
fn without_git(t: &Target, error: &str) -> Scanned {
    Scanned {
        id: t.id,
        error: Some(error.to_owned()),
        elsewhere: false,
        git_missing: true,
        first: !t.scanned,
        default_branch: None,
        origin_base: None,
        branches: BTreeMap::new(),
        found: Vec::new(),
        on_branch: Vec::new(),
        removed: Vec::new(),
    }
}

/// The task a key names now, if it exists.
fn task_of(tx: &Transaction<'_>, key: &str) -> Option<Id> {
    lookup::task(tx, "task", key).ok().map(|t| t.id)
}

fn store_scan(w: &mut WriteCtx<'_>, s: &Scanned, full: bool) -> Result<u64, Failure> {
    let tx = w.tx();
    if s.elsewhere || load(tx, s.id)?.is_none() {
        return Ok(0);
    }
    tx.execute(
        "INSERT INTO repository_scans (repository_id, scanned_at, default_branch, origin_base,
                                       error)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT (repository_id) DO UPDATE SET scanned_at = excluded.scanned_at,
                default_branch = coalesce(excluded.default_branch, default_branch),
                origin_base = coalesce(excluded.origin_base, origin_base),
                error = excluded.error",
        params![b(s.id), w.now(), s.default_branch, s.origin_base, s.error],
    )?;
    if s.error.is_some() {
        return Ok(0);
    }
    let mut added = 0u64;
    let mut new_mentions: Vec<(Id, String, i64)> = Vec::new();
    for (position, f) in s.found.iter().enumerate() {
        let c = &f.commit;
        let inserted = tx.execute(
            "INSERT OR IGNORE INTO commits (repository_id, hash, subject, message, author_name,
                                            committed_at, found_at, position)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                b(s.id),
                c.hash,
                c.subject(),
                c.message,
                c.author,
                c.committed_at,
                w.now(),
                i64::try_from(position).unwrap_or(i64::MAX)
            ],
        )?;
        added += u64::try_from(inserted).unwrap_or(0);
        for key in &f.keys {
            let task = task_of(tx, key);
            tx.execute(
                "INSERT OR IGNORE INTO commit_tasks (repository_id, hash, task_key, task_id)
                 VALUES (?1, ?2, ?3, ?4)",
                params![b(s.id), c.hash, key, task.map(b)],
            )?;
            if inserted > 0
                && let Some(task) = task
            {
                new_mentions.push((task, c.message.clone(), c.committed_at));
            }
        }
    }
    // Keys of tasks made since a commit was read.
    let mut stmt = tx.prepare_cached(
        "SELECT hash, task_key FROM commit_tasks WHERE repository_id = ?1 AND task_id IS NULL",
    )?;
    let open: Vec<(String, String)> = stmt
        .query_map([b(s.id)], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<Result<_, _>>()?;
    drop(stmt);
    for (hash, key) in open {
        if let Some(task) = task_of(tx, &key) {
            tx.execute(
                "UPDATE commit_tasks SET task_id = ?4
                  WHERE repository_id = ?1 AND hash = ?2 AND task_key = ?3",
                params![b(s.id), hash, key, b(task)],
            )?;
        }
    }
    if full {
        tx.execute(
            "DELETE FROM commit_branches WHERE repository_id = ?1",
            [b(s.id)],
        )?;
        tx.execute(
            "DELETE FROM repository_branches WHERE repository_id = ?1",
            [b(s.id)],
        )?;
    }
    for name in &s.removed {
        tx.execute(
            "DELETE FROM commit_branches WHERE repository_id = ?1 AND branch = ?2",
            params![b(s.id), name],
        )?;
        tx.execute(
            "DELETE FROM repository_branches WHERE repository_id = ?1 AND name = ?2",
            params![b(s.id), name],
        )?;
    }
    for (name, hashes) in &s.on_branch {
        tx.execute(
            "DELETE FROM commit_branches WHERE repository_id = ?1 AND branch = ?2",
            params![b(s.id), name],
        )?;
        for hash in hashes {
            tx.execute(
                "INSERT OR IGNORE INTO commit_branches (repository_id, hash, branch)
                 SELECT ?1, ?2, ?3 WHERE EXISTS (
                   SELECT 1 FROM commits WHERE repository_id = ?1 AND hash = ?2)",
                params![b(s.id), hash, name],
            )?;
        }
        if let Some(tip) = s.branches.get(name) {
            tx.execute(
                "INSERT INTO repository_branches (repository_id, name, tip) VALUES (?1, ?2, ?3)
                 ON CONFLICT (repository_id, name) DO UPDATE SET tip = excluded.tip",
                params![b(s.id), name, tip],
            )?;
        }
    }
    if !s.first {
        for (task, message, at) in new_mentions {
            super::automation::commit_mentioned(w, task, &message, at)?;
        }
    }
    Ok(added)
}

fn scan(engine: &Engine, ctx: &Context, input: GitScanInput) -> Result<GitScan, OpError> {
    let (list, known) = engine
        .store()
        .read(|tx| {
            let _limit = crate::scope::enter(tx, ctx)?;
            Ok::<_, Failure>((targets(tx, &input, &engine.env().device)?, known_keys(tx)?))
        })
        .map_err(OpError::from)?;
    let full = input.full;
    // Once git can't be started, it isn't tried again for the others.
    let mut missing: Option<String> = None;
    let mut read = Vec::with_capacity(list.len());
    for t in list {
        let s = match &missing {
            Some(error) if t.path.is_some() => without_git(&t, error),
            _ => read_repository(&t, &known, full),
        };
        if s.git_missing && missing.is_none() {
            missing.clone_from(&s.error);
        }
        read.push((s, t));
    }
    let git_missing = missing.is_some();
    let scanned: Arc<Vec<(Scanned, Target)>> = Arc::new(read);
    let value = to_json(&input)?;
    let f: CommandFn = Arc::new(move |w, _| {
        let mut items = Vec::new();
        let mut total = 0;
        for (s, t) in scanned.iter() {
            let added = store_scan(w, s, full)?;
            total += added;
            let commits: i64 = w.tx().query_row(
                "SELECT count(*) FROM commits WHERE repository_id = ?1",
                [b(s.id)],
                |r| r.get(0),
            )?;
            items.push(ScannedRepository {
                id: s.id.to_string(),
                project: t.project_key.clone(),
                name: t.name.clone(),
                path: t.path.clone(),
                new_commits: added,
                commits: u64::try_from(commits).unwrap_or(0),
                error: s.error.clone(),
            });
        }
        encode(&GitScan {
            items,
            new_commits: total,
            git_missing,
        })
    });
    run_command::<GitScanOp>(engine, ctx, value, f)
}

// ---------------------------------------------------------------------
// A task's commits

/// Every key task `task` has had: its key now and its old ones.
fn keys_of_task(tx: &Transaction<'_>, task: Id, now: &str) -> Result<BTreeSet<String>, Failure> {
    let mut keys = BTreeSet::from([now.to_owned()]);
    let mut stmt =
        tx.prepare_cached("SELECT project_key, number FROM task_key_aliases WHERE task_id = ?1")?;
    for row in stmt.query_map([b(task)], |r| {
        Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))
    })? {
        let (p, n) = row?;
        keys.insert(format!("{p}-{n}"));
    }
    Ok(keys)
}

/// The branch name of task `task` from `template` (else its project's,
/// else the default).
pub(crate) fn branch_of(
    tx: &Transaction<'_>,
    task: Id,
    template: Option<&str>,
) -> Result<String, Failure> {
    let (project, number, title, type_name): (Id, i64, String, String) = tx.query_row(
        "SELECT t.project_id, t.number, t.title, y.name
           FROM tasks t JOIN task_types y ON y.id = t.type_id WHERE t.id = ?1",
        [b(task)],
        |r| Ok((id_at(r, 0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
    )?;
    let key = lookup::task_key(tx, project, number)?;
    let own = template_of(tx, project)?;
    let template = template
        .map(str::trim)
        .filter(|t| gk_git::check_template(t).is_ok())
        .map(str::to_owned)
        .or(own)
        .unwrap_or_else(|| DEFAULT_TEMPLATE.to_owned());
    Ok(gk_git::branch_name(
        &template,
        BranchParts {
            key: &key,
            type_name: &type_name,
            title: &title,
        },
    ))
}

fn pulls(web: Option<&WebHost>, text: &str) -> Vec<PullRef> {
    gk_git::pull_refs(text)
        .into_iter()
        .map(|number| PullRef {
            number,
            url: web.map(|w| w.pull_url(number)),
        })
        .collect()
}

fn commits(tx: &Transaction<'_>, input: &GitCommitsInput) -> Result<TaskCommits, Failure> {
    let task = lookup::task(tx, "task", &input.task)?;
    let key = lookup::task_key(tx, task.project, task.number)?;
    let limit = input.limit.unwrap_or(COMMITS_DEFAULT).clamp(1, COMMITS_MAX);
    let mut stmt = tx.prepare_cached(
        "SELECT c.repository_id, c.hash, c.subject, c.message, c.author_name, c.committed_at,
                r.project_id, r.name, r.web_kind, r.web_base
           FROM commit_tasks ct
           JOIN commits c ON c.repository_id = ct.repository_id AND c.hash = ct.hash
           JOIN repositories r ON r.id = c.repository_id
          WHERE ct.task_id = ?1
          ORDER BY c.committed_at DESC, c.found_at DESC, c.position, r.created_at",
    )?;
    let rows = stmt
        .query_map([b(task.id)], |r| {
            Ok((
                id_at(r, 0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, i64>(5)?,
                id_at(r, 6)?,
                r.get::<_, String>(7)?,
                r.get::<_, Option<String>>(8)?,
                r.get::<_, Option<String>>(9)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let mut seen = HashSet::new();
    let mut list = Vec::new();
    for (repo, hash, subject, message, author, at, project, name, kind, base) in rows {
        if !crate::scope::sees(project) || !seen.insert(hash.clone()) {
            continue;
        }
        let web = kind
            .as_deref()
            .and_then(HostKind::parse)
            .zip(base)
            .map(|(kind, base)| WebHost { kind, base });
        let mut branches = tx.prepare_cached(
            "SELECT branch FROM commit_branches WHERE repository_id = ?1 AND hash = ?2
              ORDER BY branch",
        )?;
        let on = branches
            .query_map(params![b(repo), hash], |r| r.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()?;
        list.push(Commit {
            short_hash: hash.chars().take(10).collect(),
            url: web.as_ref().map(|w| w.commit_url(&hash)),
            pulls: pulls(web.as_ref(), &message),
            hash,
            subject,
            author,
            committed_at: rfc3339(at),
            branches: on,
            repository: repo.to_string(),
            repository_name: name,
        });
    }
    let total = list.len() as u64;
    list.truncate(limit as usize);
    let branch = branch_of(tx, task.id, None)?;
    let names = keys_of_task(tx, task.id, &key)?;
    let projects: Vec<String> = names
        .iter()
        .filter_map(|k| k.rsplit_once('-').map(|(p, _)| p.to_owned()))
        .collect();
    let mut branches = Vec::new();
    for (id, r) in rows_with_scan(tx, task.project)? {
        let web = r.0.web();
        let mut found: Vec<(String, bool)> = Vec::new();
        let mut stmt = tx.prepare_cached(
            "SELECT name FROM repository_branches WHERE repository_id = ?1 ORDER BY name",
        )?;
        for name in stmt.query_map([b(id)], |row| row.get::<_, String>(0))? {
            let name = name?;
            if gk_git::find_keys(&name, &projects)
                .iter()
                .any(|m| names.contains(&m.key()))
            {
                found.push((name, true));
            }
        }
        if !found.iter().any(|(n, _)| *n == branch) {
            found.push((branch.clone(), false));
        }
        for (name, exists) in found {
            let compare_url = match (&web, &r.1) {
                (Some(w), Some(default)) if *default != name => Some(w.compare_url(default, &name)),
                _ => None,
            };
            branches.push(TaskBranch {
                repository: id.to_string(),
                repository_name: r.0.name.clone(),
                url: web.as_ref().map(|w| w.branch_url(&name)),
                compare_url,
                pulls: pulls(web.as_ref(), &name),
                name,
                exists,
            });
        }
    }
    Ok(TaskCommits {
        task: key,
        branch,
        commits: list,
        total,
        branches,
    })
}

/// A linked repository with its default branch, as of its last scan.
type WithDefault = (Id, (Record, Option<String>));

/// The repositories of project `project` with their default branch.
fn rows_with_scan(tx: &Transaction<'_>, project: Id) -> Result<Vec<WithDefault>, Failure> {
    rows(tx, project)?
        .into_iter()
        .map(|(id, r)| {
            let default = scan_row(tx, id)?.and_then(|s| s.default_branch);
            Ok((id, (r, default)))
        })
        .collect()
}

impl Engine {
    /// The current key of the first existing task that `text` (a branch
    /// name) names by a key of a project, current or old, ignoring case.
    ///
    /// # Errors
    /// When the workspace can't be read.
    pub fn task_named_in(&self, text: &str) -> Result<Option<String>, OpError> {
        self.store()
            .read(|tx| {
                let known = known_keys(tx)?;
                for m in gk_git::find_keys(text, &known) {
                    if let Ok(t) = lookup::task(tx, "task", &m.key()) {
                        return Ok::<_, Failure>(Some(lookup::task_key(tx, t.project, t.number)?));
                    }
                }
                Ok(None)
            })
            .map_err(OpError::from)
    }
}
