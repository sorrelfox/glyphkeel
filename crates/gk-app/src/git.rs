// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Linking a git repository the person picks in the native folder chooser,
//! and opening a linked repository's folder in the file manager.
//!
//! The page never names a folder: it names the project (and the linked
//! repository, by ID), and the app runs `git.repo_add` or `git.repo_update`
//! with the folder the person chose, as for backups.

use std::sync::Arc;

use gk_api::OpError;
use serde_json::{Value, json};
use tauri::{AppHandle, State, Url, WebviewWindow};

use crate::files::{blocking, dialog};
use crate::ipc::Workspace;

/// Lets the person choose a repository's folder and links it to `project`,
/// or moves the link `repository` there. Returns the change, or `null`
/// when the person cancelled.
#[tauri::command]
pub(crate) async fn choose_repository(
    window: WebviewWindow,
    workspace: State<'_, Arc<Workspace>>,
    project: String,
    repository: Option<String>,
) -> Result<Option<Value>, OpError> {
    let workspace = Arc::clone(&workspace);
    let Some(path) = dialog::choose(&window, dialog::Mode::Repository)
        .await?
        .into_iter()
        .next()
    else {
        return Ok(None);
    };
    blocking(move || {
        let path = path.to_string_lossy().into_owned();
        let (op, input) = match repository {
            Some(repository) => (
                "git.repo_update",
                json!({ "project": project, "repository": repository, "path": path }),
            ),
            None => ("git.repo_add", json!({ "project": project, "path": path })),
        };
        workspace.call(op, input, None).map(Some)
    })
    .await
}

/// Opens the folder of repository `repository` linked to `project` in the
/// desktop's file manager.
#[tauri::command]
pub(crate) async fn open_repository_folder(
    app: AppHandle,
    workspace: State<'_, Arc<Workspace>>,
    project: String,
    repository: String,
) -> Result<(), OpError> {
    let workspace = Arc::clone(&workspace);
    let settings =
        blocking(move || workspace.call("git.get", json!({ "project": project }), None)).await?;
    let path = settings["repositories"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|r| r["id"].as_str() == Some(repository.as_str()))
        .and_then(|r| r["path"].as_str())
        .map(str::to_owned)
        .ok_or_else(|| {
            crate::messages::error("repository-unknown", &[], |m| OpError::not_found(m, &[]))
        })?;
    let uri = Url::from_directory_path(&path).map_err(|()| {
        crate::messages::error(
            "repository-folder-missing",
            &[("path", path.clone())],
            OpError::invalid,
        )
    })?;
    crate::links::open_folder(&app, uri.as_str()).await
}
