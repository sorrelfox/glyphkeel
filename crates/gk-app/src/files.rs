// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Attached files between the app and the page.
//!
//! - **`gk-file:`** shows attached images to the page: `gk-file://localhost/<id>`
//!   (`http://gk-file.localhost/<id>` with WebView2), and their thumbnails at
//!   `<id>/thumb`. It answers only for known attachment IDs, only for images
//!   within the size limits, with the type the engine sniffed from the
//!   content and `nosniff`. Other files are never served to the page.
//! - **The file chooser** and **files dropped on a window** are handled here
//!   in Rust: the page names the task or the wiki page, never a path, so it
//!   can't make the app read a file the person didn't choose.
//! - **Opening and saving** go through the system: a file opens in the
//!   desktop's default app from a copy, and an executable or a script is
//!   never opened, only saved.
//! - **Encrypted workspaces**: the protocol opens sealed images and
//!   thumbnails in memory, never through a plain file on disk. Opening a
//!   file in another app needs a plain copy: it goes to a private folder
//!   (only this user may enter it; on Linux in the per-user runtime folder,
//!   which lives in memory) that is removed when the app locks or quits,
//!   and folders a crashed run left behind are removed at the next start.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use gk_api::OpError;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tauri::http::{Response, StatusCode, header};
use tauri::ipc::Channel;
use tauri::{AppHandle, DragDropEvent, Runtime, State, WebviewWindow, Window};

use crate::ipc::Workspace;

/// The protocol's scheme.
pub(crate) const SCHEME: &str = "gk-file";

/// The largest image the protocol serves.
const MAX_IMAGE_BYTES: u64 = 50 * 1024 * 1024;
/// The most pixels of an image the protocol serves, when its size is known.
const MAX_IMAGE_PIXELS: u64 = 100_000_000;
/// The largest thumbnail the protocol serves (they are at most 256 pixels a side).
const MAX_THUMB_BYTES: u64 = 4 * 1024 * 1024;
/// Drops kept per window until the page attaches them.
const KEPT_DROPS: usize = 8;

/// An attached file as `file.get` describes it: the fields the app needs.
#[derive(Debug, Deserialize)]
struct FileInfo {
    id: String,
    name: String,
    kind: String,
    mime: String,
    sha256: String,
    size: u64,
    width: Option<u64>,
    height: Option<u64>,
}

fn file_info(workspace: &Workspace, attachment: &str) -> Result<FileInfo, OpError> {
    let value = workspace.call("file.get", json!({ "attachment": attachment }), None)?;
    serde_json::from_value(value).map_err(unreadable)
}

fn unreadable(e: serde_json::Error) -> OpError {
    crate::messages::error(
        "file-details-unreadable",
        &[("error", e.to_string())],
        OpError::storage,
    )
}

/// The details of attached file `attachment` as its version `version`
/// (its number), or as its current version.
fn version_info(
    workspace: &Workspace,
    attachment: &str,
    version: Option<u32>,
) -> Result<FileInfo, OpError> {
    let info = file_info(workspace, attachment)?;
    let Some(number) = version else {
        return Ok(info);
    };
    let listed = workspace.call("file.versions", json!({ "attachment": attachment }), None)?;
    let found = listed["versions"]
        .as_array()
        .and_then(|all| all.iter().find(|v| v["number"] == number))
        .cloned()
        .ok_or_else(|| {
            crate::messages::error(
                "file-version-unknown",
                &[("version", number.to_string())],
                |m| OpError::not_found(m, &[]),
            )
        })?;
    serde_json::from_value(json!({
        "id": info.id,
        "name": info.name,
        "kind": found["kind"],
        "mime": found["mime"],
        "sha256": found["sha256"],
        "size": found["size"],
        "width": found["width"],
        "height": found["height"],
    }))
    .map_err(unreadable)
}

/// The stored content of `info`.
fn stored_path(workspace: &Workspace, info: &FileInfo) -> Result<PathBuf, OpError> {
    workspace
        .layout()
        .and_then(|layout| gk_store::file_path(&layout, &info.sha256))
        .ok_or_else(|| {
            crate::messages::hint(
                crate::messages::error(
                    "file-content-missing",
                    &[("name", info.name.clone())],
                    OpError::storage,
                ),
                "file-content-missing-hint",
                &[],
            )
        })
}

// ---------- the gk-file: protocol ----------

/// Whether `text` is an attachment ID: a UUID in its usual lower-case form.
fn is_id(text: &str) -> bool {
    text.len() == 36
        && text.char_indices().all(|(i, c)| match i {
            8 | 13 | 18 | 23 => c == '-',
            _ => c.is_ascii_digit() || ('a'..='f').contains(&c),
        })
}

/// What a request asks for: an attached image, or its thumbnail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Wanted {
    Image,
    Thumbnail,
}

/// The attachment a request's path names, and what of it: `/<id>` or
/// `/<id>/thumb`, nothing else.
pub(crate) fn attachment_in(path: &str) -> Option<(&str, Wanted)> {
    let rest = path.strip_prefix('/')?;
    let (id, wanted) = match rest.strip_suffix("/thumb") {
        Some(id) => (id, Wanted::Thumbnail),
        None => (rest, Wanted::Image),
    };
    is_id(id).then_some((id, wanted))
}

fn status(code: StatusCode) -> Response<Vec<u8>> {
    let mut response = Response::new(Vec::new());
    *response.status_mut() = code;
    response
}

/// Answers a `gk-file:` request with the query `query`. A file's content
/// changes with a new version, so only an address that names the content
/// (`?v=` and its hash or version) may be kept for good; any other is
/// asked for again.
pub(crate) fn respond_to(
    workspace: &Workspace,
    method: &str,
    path: &str,
    query: Option<&str>,
) -> Response<Vec<u8>> {
    let mut response = respond(workspace, method, path);
    let keyed = query.is_some_and(|q| q.split('&').any(|part| part.starts_with("v=")));
    if !keyed && response.status() == StatusCode::OK {
        response.headers_mut().insert(
            header::CACHE_CONTROL,
            header::HeaderValue::from_static("private, no-cache"),
        );
    }
    response
}

/// Answers a `gk-file:` request for the page, for an address that names
/// the content.
pub(crate) fn respond(workspace: &Workspace, method: &str, path: &str) -> Response<Vec<u8>> {
    if method != "GET" {
        return status(StatusCode::METHOD_NOT_ALLOWED);
    }
    let Some((id, wanted)) = attachment_in(path) else {
        return status(StatusCode::NOT_FOUND);
    };
    let info = match file_info(workspace, id) {
        Ok(info) => info,
        Err(err) if err.code == gk_api::ErrorCode::NotFound => {
            return status(StatusCode::NOT_FOUND);
        }
        Err(err) => {
            eprintln!("glyphkeel-app: {SCHEME}: {}", err.message);
            return status(StatusCode::INTERNAL_SERVER_ERROR);
        }
    };
    // Only images reach the page, and only through <img>: an SVG shown that
    // way never runs script. Every other file opens in its own app.
    if info.kind != "image" || !info.mime.starts_with("image/") {
        return status(StatusCode::FORBIDDEN);
    }
    if wanted == Wanted::Thumbnail {
        return thumbnail(workspace, &info);
    }
    let pixels = info
        .width
        .unwrap_or(0)
        .saturating_mul(info.height.unwrap_or(0));
    if info.size > MAX_IMAGE_BYTES || pixels > MAX_IMAGE_PIXELS {
        return status(StatusCode::PAYLOAD_TOO_LARGE);
    }
    let Some(layout) = workspace.layout() else {
        return status(StatusCode::SERVICE_UNAVAILABLE);
    };
    let bytes = match gk_store::read_file(&layout, &info.sha256, MAX_IMAGE_BYTES) {
        Ok(bytes) => bytes,
        Err(err) => {
            eprintln!("glyphkeel-app: {SCHEME}: {}: {err}", info.name);
            return status(StatusCode::NOT_FOUND);
        }
    };
    image_response(&info.mime, bytes)
}

/// The thumbnail of the image `info`, made by the engine (again, when the
/// cache lost it). An image the engine can't decode has none: 404, and the
/// page shows the file's icon.
fn thumbnail(workspace: &Workspace, info: &FileInfo) -> Response<Vec<u8>> {
    let made = workspace
        .call("file.thumbnail", json!({ "attachment": info.id }), None)
        .and_then(|value| {
            serde_json::from_value::<ThumbInfo>(value).map_err(|e| {
                crate::messages::error(
                    "file-thumbnail-unreadable",
                    &[("error", e.to_string())],
                    OpError::storage,
                )
            })
        });
    let thumb = match made {
        Ok(thumb) => thumb,
        Err(err)
            if matches!(
                err.code,
                gk_api::ErrorCode::NotFound | gk_api::ErrorCode::Invalid
            ) =>
        {
            return status(StatusCode::NOT_FOUND);
        }
        Err(err) => {
            eprintln!("glyphkeel-app: {SCHEME}: {}: {}", info.name, err.message);
            return status(StatusCode::INTERNAL_SERVER_ERROR);
        }
    };
    // Only the workspace's own thumbnail of this file is read, whatever path
    // the answer names.
    let expected = workspace
        .layout()
        .and_then(|layout| layout.thumb_path(&info.sha256));
    if thumb.mime != "image/png" || expected.as_deref() != Some(Path::new(&thumb.path)) {
        eprintln!(
            "glyphkeel-app: {SCHEME}: {}: unexpected thumbnail",
            info.name
        );
        return status(StatusCode::INTERNAL_SERVER_ERROR);
    }
    // Read through the store: in an encrypted workspace the cached
    // thumbnail is sealed and opened here, in memory.
    let read = workspace.layout().map_or_else(
        || Ok(None),
        |layout| gk_store::read_thumb(&layout, &info.sha256, MAX_THUMB_BYTES),
    );
    let bytes = match read.and_then(|b| b.ok_or_else(|| std::io::ErrorKind::NotFound.into())) {
        Ok(bytes) => bytes,
        Err(err) => {
            eprintln!("glyphkeel-app: {SCHEME}: {}: {err}", info.name);
            return status(StatusCode::NOT_FOUND);
        }
    };
    image_response("image/png", bytes)
}

/// What `file.thumbnail` answers: the fields the app needs.
#[derive(Debug, Deserialize)]
struct ThumbInfo {
    path: String,
    mime: String,
}

/// An image for `<img>`, of the type the engine named.
fn image_response(mime: &str, bytes: Vec<u8>) -> Response<Vec<u8>> {
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, mime)
        .header("X-Content-Type-Options", "nosniff")
        // An image opened on its own still can't run anything.
        .header(
            header::CONTENT_SECURITY_POLICY,
            "default-src 'none'; style-src 'unsafe-inline'; sandbox",
        )
        // The address names the content; see `respond_to`.
        .header(header::CACHE_CONTROL, "private, max-age=86400, immutable")
        .body(bytes)
        .unwrap_or_else(|_| status(StatusCode::INTERNAL_SERVER_ERROR))
}

// ---------- attaching ----------

/// What an attach did: the files attached, and those that failed with why.
#[derive(Debug, Default, Serialize)]
pub(crate) struct Attached {
    /// The engine's answers (`FileChange`), in order.
    files: Vec<Value>,
    failed: Vec<AttachFailure>,
}

#[derive(Debug, Serialize)]
struct AttachFailure {
    name: String,
    error: OpError,
}

fn display_name(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}

/// What files are attached to: a task (its key) or a wiki page (its ID).
fn owner(task: Option<String>, page: Option<String>) -> Result<Value, OpError> {
    match (task, page) {
        (Some(task), None) => Ok(json!({ "task": task })),
        (None, Some(page)) => Ok(json!({ "page": page })),
        _ => Err(crate::messages::error(
            "file-attach-owner",
            &[],
            OpError::invalid,
        )),
    }
}

/// Attaches each of `paths` to `owner`, one command each; with
/// `as_version`, a file of the same name attached there already gets it as
/// its new version.
fn attach_paths(
    workspace: &Workspace,
    owner: &Value,
    paths: &[PathBuf],
    as_version: bool,
) -> Attached {
    let mut attached = Attached::default();
    for path in paths {
        let result = match path.to_str() {
            Some(text) => {
                let mut input = owner.clone();
                input["path"] = json!(text);
                if as_version {
                    input["as_version"] = json!(true);
                }
                workspace.call("file.attach", input, None)
            }
            None => Err(crate::messages::error(
                "file-path-not-text",
                &[("name", display_name(path))],
                OpError::invalid,
            )),
        };
        match result {
            Ok(change) => attached.files.push(change),
            Err(error) => attached.failed.push(AttachFailure {
                name: display_name(path),
                error,
            }),
        }
    }
    attached
}

/// Files the person chose to attach, kept in Rust like a drop: the page
/// hears only their names and attaches them with [`attach_drop`], after
/// asking about names attached already.
#[derive(Debug, Serialize)]
pub(crate) struct Chosen {
    /// The ID to attach them by.
    id: u64,
    names: Vec<String>,
}

/// Lets the person choose files to attach. Choosing nothing gives nothing.
#[tauri::command]
pub(crate) async fn choose_files(
    window: WebviewWindow,
    drops: State<'_, Drops>,
) -> Result<Option<Chosen>, OpError> {
    let paths = dialog::choose(&window, dialog::Mode::Open).await?;
    if paths.is_empty() {
        return Ok(None);
    }
    let names = paths.iter().map(|p| display_name(p)).collect();
    let id = drops.keep(window.label(), paths);
    Ok(Some(Chosen { id, names }))
}

/// Lets the person choose one file and uploads it as the new version of
/// attached file `attachment`. Returns the engine's answer
/// (`FileVersionChange`), or nothing when nothing was chosen.
#[tauri::command]
pub(crate) async fn upload_version(
    window: WebviewWindow,
    workspace: State<'_, Arc<Workspace>>,
    attachment: String,
) -> Result<Option<Value>, OpError> {
    let chosen = dialog::choose(&window, dialog::Mode::Version).await?;
    let Some(path) = chosen.into_iter().next() else {
        return Ok(None);
    };
    let workspace = Arc::clone(&workspace);
    blocking(move || {
        let text = path.to_str().ok_or_else(|| {
            crate::messages::error(
                "file-path-not-text",
                &[("name", display_name(&path))],
                OpError::invalid,
            )
        })?;
        workspace
            .call(
                "file.upload_version",
                json!({ "attachment": attachment, "path": text }),
                None,
            )
            .map(Some)
    })
    .await
}

pub(crate) async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, OpError> + Send + 'static,
) -> Result<T, OpError> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|e| {
            crate::messages::error(
                "command-stopped",
                &[("error", e.to_string())],
                OpError::storage,
            )
        })?
}

// ---------- drops from the desktop ----------

/// What the page hears about files dragged over its window. Positions are
/// in CSS pixels; paths never reach the page, only names.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub(crate) enum DropEvent {
    Enter {
        count: usize,
        x: f64,
        y: f64,
    },
    Over {
        x: f64,
        y: f64,
    },
    Leave,
    Drop {
        id: u64,
        names: Vec<String>,
        x: f64,
        y: f64,
    },
}

/// The windows' drop channels and the dropped files waiting to be attached.
#[derive(Default)]
pub(crate) struct Drops(Mutex<DropsInner>);

#[derive(Default)]
struct DropsInner {
    next: u64,
    channels: HashMap<String, Channel<DropEvent>>,
    /// Dropped paths by drop ID, with the window they were dropped on.
    pending: Vec<(u64, String, Vec<PathBuf>)>,
}

impl std::fmt::Debug for Drops {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Drops").finish_non_exhaustive()
    }
}

impl Drops {
    fn lock(&self) -> MutexGuard<'_, DropsInner> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Keeps the paths of a drop on `window` and returns its ID.
    fn keep(&self, window: &str, paths: Vec<PathBuf>) -> u64 {
        let mut inner = self.lock();
        inner.next += 1;
        let id = inner.next;
        inner.pending.push((id, window.to_owned(), paths));
        let mine = inner.pending.iter().filter(|(_, w, _)| w == window).count();
        if mine > KEPT_DROPS
            && let Some(oldest) = inner.pending.iter().position(|(_, w, _)| w == window)
        {
            inner.pending.remove(oldest);
        }
        id
    }

    /// Takes the paths of drop `id`, if it was made on `window`.
    fn take(&self, window: &str, id: u64) -> Option<Vec<PathBuf>> {
        let mut inner = self.lock();
        let at = inner
            .pending
            .iter()
            .position(|(i, w, _)| *i == id && w == window)?;
        Some(inner.pending.remove(at).2)
    }

    fn send(&self, window: &str, event: DropEvent) {
        let mut inner = self.lock();
        if let Some(channel) = inner.channels.get(window)
            && channel.send(event).is_err()
        {
            inner.channels.remove(window);
        }
    }

    /// Forgets a closed window.
    pub(crate) fn forget(&self, window: &str) {
        let mut inner = self.lock();
        inner.channels.remove(window);
        inner.pending.retain(|(_, w, _)| w != window);
    }
}

/// Hands over the channel for this window's drop events; a reload replaces
/// it.
#[tauri::command]
pub(crate) fn watch_drops<R: Runtime>(
    window: WebviewWindow<R>,
    drops: State<'_, Drops>,
    channel: Channel<DropEvent>,
) {
    drops
        .lock()
        .channels
        .insert(window.label().to_owned(), channel);
}

/// Attaches the files of drop `drop` (or of files chosen with
/// [`choose_files`]) to `task` or to wiki page `page`; with
/// `as_version`, files of names attached there already become their new
/// versions. A drop can be attached once, only by the window it was made
/// on.
#[tauri::command]
pub(crate) async fn attach_drop(
    window: WebviewWindow,
    drops: State<'_, Drops>,
    workspace: State<'_, Arc<Workspace>>,
    drop: u64,
    task: Option<String>,
    page: Option<String>,
    as_version: Option<bool>,
) -> Result<Attached, OpError> {
    let owner = owner(task, page)?;
    let paths = drops.take(window.label(), drop).ok_or_else(|| {
        crate::messages::hint(
            crate::messages::error("file-drop-unknown", &[], |m| OpError::not_found(m, &[])),
            "file-drop-unknown-hint",
            &[],
        )
    })?;
    let workspace = Arc::clone(&workspace);
    let as_version = as_version.unwrap_or(false);
    blocking(move || Ok(attach_paths(&workspace, &owner, &paths, as_version))).await
}

/// Tauri's drop handler, for every window: tells the page, keeping the
/// paths in Rust.
pub(crate) fn on_drag_drop<R: Runtime>(window: &Window<R>, event: &DragDropEvent) {
    use tauri::Manager;

    let Some(drops) = window.try_state::<Drops>() else {
        return;
    };
    let scale = window.scale_factor().unwrap_or(1.0);
    let at = |p: &tauri::PhysicalPosition<f64>| (p.x / scale, p.y / scale);
    let label = window.label();
    let event = match event {
        DragDropEvent::Enter { paths, position } => {
            let (x, y) = at(position);
            DropEvent::Enter {
                count: paths.len(),
                x,
                y,
            }
        }
        DragDropEvent::Over { position } => {
            let (x, y) = at(position);
            DropEvent::Over { x, y }
        }
        DragDropEvent::Drop { paths, position } => {
            let (x, y) = at(position);
            let names = paths.iter().map(|p| display_name(p)).collect();
            let id = drops.keep(label, paths.clone());
            DropEvent::Drop { id, names, x, y }
        }
        _ => DropEvent::Leave,
    };
    drops.send(label, event);
}

// ---------- opening and saving ----------

/// The last part of a stored file name, safe as a file name of its own on
/// every system, the same on each (see [`gk_core::portable_file_name`]).
pub(crate) fn safe_name(name: &str) -> String {
    let last = name.rsplit(['/', '\\']).next().unwrap_or_default();
    gk_core::portable_file_name(last)
}

/// Types that Windows runs, installs, mounts or lets change the system when
/// opened, beyond the programs and scripts the engine already marks as
/// such.
const WINDOWS_RISKY: &[&str] = &[
    "ade",
    "adp",
    "appref-ms",
    "application",
    "appx",
    "appxbundle",
    "chm",
    "cpl",
    "crt",
    "dll",
    "diagcab",
    "drv",
    "gadget",
    "hlp",
    "hta",
    "img",
    "inf",
    "iso",
    "mde",
    "msc",
    "msh",
    "mshxml",
    "msix",
    "msixbundle",
    "msp",
    "mst",
    "ocx",
    "pif",
    "ps1xml",
    "ps2",
    "psc1",
    "psd1",
    "psm1",
    "pyc",
    "pyw",
    "reg",
    "scf",
    "searchconnector-ms",
    "settingcontent-ms",
    "library-ms",
    "sys",
    "url",
    "vbe",
    "vhd",
    "vhdx",
    "website",
    "ws",
    "wsc",
    "wsh",
    "xbap",
    "xll",
];

/// Whether Windows would run or install file `name` (a name from
/// [`safe_name`]) rather than show it.
fn windows_risky(name: &str) -> bool {
    name.rsplit_once('.').is_some_and(|(_, extension)| {
        WINDOWS_RISKY.contains(&extension.to_ascii_lowercase().as_str())
    })
}

/// Whether file `name` of type `mime` may be opened in its default program
/// here: never what the engine marked as a program or script when it was
/// attached, nor what it would mark as one today (the list of risky types
/// grows; a file attached before keeps its old kind), and on Windows also
/// none of the types Windows runs or installs.
fn may_open(name: &str, mime: &str, kind: &str) -> bool {
    kind != "executable"
        && gk_core::kind_of(mime, name) != gk_core::FileKind::Executable
        && !(cfg!(windows) && windows_risky(&safe_name(name)))
}

/// Opens an attached file (its `version`, or its current version) in the
/// desktop's default app, from a copy in the workspace's cache. Executables
/// and scripts are refused: save them instead.
#[tauri::command]
pub(crate) async fn open_file(
    app: AppHandle,
    workspace: State<'_, Arc<Workspace>>,
    attachment: String,
    version: Option<u32>,
) -> Result<(), OpError> {
    let workspace = Arc::clone(&workspace);
    let copy = blocking(move || {
        let info = version_info(&workspace, &attachment, version)?;
        if !may_open(&info.name, &info.mime, &info.kind) {
            return Err(crate::messages::hint(
                crate::messages::error(
                    "file-runs-programs",
                    &[("name", info.name.clone())],
                    OpError::forbidden,
                ),
                "file-runs-programs-hint",
                &[],
            )
            .with_detail("kind", info.kind));
        }
        stored_path(&workspace, &info)?;
        let layout = workspace
            .layout()
            .ok_or_else(|| crate::messages::error("workspace-closed", &[], OpError::storage))?;
        let copy_failed = |e: std::io::Error| {
            crate::messages::error(
                "file-copy-failed",
                &[("name", info.name.clone()), ("error", e.to_string())],
                OpError::storage,
            )
        };
        // Each version opens from a folder of its own.
        let place = match version {
            Some(n) => format!("{}-{n}", info.id),
            None => info.id.clone(),
        };
        let folder = if gk_store::workspace_seals(&layout).is_some()
            || gk_store::file_path(&layout, &info.sha256)
                .is_some_and(|p| gk_store::looks_sealed(&p).unwrap_or(false))
        {
            private_copies::folder().map_err(copy_failed)?.join(&place)
        } else {
            layout.cache_dir().join("open").join(&place)
        };
        let target = folder.join(safe_name(&info.name));
        std::fs::create_dir_all(&folder)
            .and_then(|()| {
                let _ = std::fs::remove_file(&target);
                gk_store::copy_out(&layout, &info.sha256, &target)
            })
            .map_err(copy_failed)?;
        Ok(target)
    })
    .await?;
    system::open(&app, &copy).await
}

/// Saves a copy of an attached file (its `version`, or its current
/// version) where the person chooses. Returns whether it was saved.
#[tauri::command]
pub(crate) async fn save_file(
    window: WebviewWindow,
    workspace: State<'_, Arc<Workspace>>,
    attachment: String,
    version: Option<u32>,
) -> Result<bool, OpError> {
    let workspace = Arc::clone(&workspace);
    let info_workspace = Arc::clone(&workspace);
    let id = attachment.clone();
    let info = blocking(move || version_info(&info_workspace, &id, version)).await?;
    let chosen = dialog::choose(&window, dialog::Mode::Save(safe_name(&info.name))).await?;
    let Some(target) = chosen.into_iter().next() else {
        return Ok(false);
    };
    blocking(move || {
        stored_path(&workspace, &info)?;
        let layout = workspace
            .layout()
            .ok_or_else(|| crate::messages::error("workspace-closed", &[], OpError::storage))?;
        gk_store::copy_out(&layout, &info.sha256, &target)
            .map(|_| true)
            .map_err(|e| {
                crate::messages::error(
                    "file-save-failed",
                    &[("name", info.name.clone()), ("error", e.to_string())],
                    OpError::storage,
                )
            })
    })
    .await
}

/// The private folder for plain copies of an encrypted workspace's files
/// opened in other apps.
pub(crate) mod private_copies {
    use std::fs;
    use std::io;
    use std::path::{Path, PathBuf};
    use std::sync::{Mutex, PoisonError};

    /// The start of each folder's name; the process ID and a stamp follow.
    const PREFIX: &str = "glyphkeel-open-";

    static FOLDER: Mutex<Option<PathBuf>> = Mutex::new(None);

    /// Where the folders go: the per-user runtime folder when there is one
    /// (in memory, only this user may enter it), else the temporary folder.
    fn base() -> PathBuf {
        std::env::var_os("XDG_RUNTIME_DIR")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute() && p.is_dir())
            .unwrap_or_else(std::env::temp_dir)
    }

    /// Makes `path`, which must not exist yet, as a folder only this user
    /// may enter.
    fn make_private(path: &Path) -> io::Result<()> {
        let builder = fs::DirBuilder::new();
        #[cfg(unix)]
        let builder = {
            use std::os::unix::fs::DirBuilderExt as _;
            let mut builder = builder;
            builder.mode(0o700);
            builder
        };
        builder.create(path)
    }

    /// This run's folder, made when first needed. A new name each time it
    /// is made, and never one that exists already, so nobody else can have
    /// prepared it.
    pub(crate) fn folder() -> io::Result<PathBuf> {
        let mut kept = FOLDER.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(path) = kept.as_ref()
            && path.is_dir()
        {
            return Ok(path.clone());
        }
        let base = base();
        let mut last = None;
        for attempt in 0..16u32 {
            let stamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos());
            let path = base.join(format!("{PREFIX}{}-{stamp:x}{attempt}", std::process::id()));
            match make_private(&path) {
                Ok(()) => {
                    *kept = Some(path.clone());
                    return Ok(path);
                }
                Err(e) => last = Some(e),
            }
        }
        Err(last.unwrap_or_else(|| io::Error::other("no private folder")))
    }

    /// Removes this run's folder and the copies in it. Another app that
    /// has a copy open keeps reading it until it closes it (Linux, macOS).
    pub(crate) fn clean() {
        let taken = FOLDER.lock().unwrap_or_else(PoisonError::into_inner).take();
        if let Some(path) = taken {
            let _ = fs::remove_dir_all(path);
        }
    }

    /// Removes the folders that runs which have ended left behind: those
    /// whose process is gone, where that can be told, else those older
    /// than a day.
    pub(crate) fn sweep() {
        sweep_in(&base());
    }

    pub(super) fn sweep_in(base: &Path) {
        let Ok(list) = fs::read_dir(base) else {
            return;
        };
        let own = std::process::id();
        for item in list.flatten() {
            let name = item.file_name().to_string_lossy().into_owned();
            let Some(rest) = name.strip_prefix(PREFIX) else {
                continue;
            };
            let Some(pid) = rest.split('-').next().and_then(|p| p.parse::<u32>().ok()) else {
                continue;
            };
            if pid == own || !item.file_type().is_ok_and(|t| t.is_dir()) {
                continue;
            }
            if ended(pid, &item.path()) {
                let _ = fs::remove_dir_all(item.path());
            }
        }
    }

    fn ended(pid: u32, path: &Path) -> bool {
        if cfg!(target_os = "linux") && Path::new("/proc/self").is_dir() {
            return !Path::new("/proc").join(pid.to_string()).exists();
        }
        fs::metadata(path)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.elapsed().ok())
            .is_some_and(|age| age.as_secs() > 24 * 60 * 60)
    }
}

/// The largest export the page may hand over to be saved.
const EXPORT_MAX_BYTES: usize = 256 * 1024 * 1024;

/// Saves an export the page made (the list's tasks as CSV or JSON, a
/// report as CSV, the Gantt chart as a PNG picture) where the person
/// chooses, starting with `name`. A picture comes as base64 text
/// (`base64: true`). As with archive exports, an encrypted workspace seals
/// it unless `encrypt` is `false`, which the page sends only when the
/// person turned "Encrypt this export" off; a plain workspace writes it as
/// it is. Returns whether it was saved.
#[tauri::command]
pub(crate) async fn save_export(
    window: WebviewWindow,
    workspace: State<'_, Arc<Workspace>>,
    name: String,
    contents: String,
    base64: Option<bool>,
    encrypt: Option<bool>,
) -> Result<bool, OpError> {
    if contents.len() > EXPORT_MAX_BYTES {
        return Err(crate::messages::error(
            "export-too-large",
            &[],
            OpError::invalid,
        ));
    }
    let bytes = if base64 == Some(true) {
        decode_base64(&contents)
            .ok_or_else(|| crate::messages::error("export-unreadable", &[], OpError::invalid))?
    } else {
        contents.into_bytes()
    };
    let layout = workspace
        .layout()
        .ok_or_else(|| crate::messages::error("workspace-closed", &[], OpError::storage))?;
    // An encrypted export's name says so (`list.csv.encrypted`).
    let suggested = if gk_engine::transfer::single_file::seals(&layout, encrypt) {
        gk_engine::transfer::single_file::encrypted_name(Path::new(&safe_name(&name)))
            .to_string_lossy()
            .into_owned()
    } else {
        safe_name(&name)
    };
    let chosen = dialog::choose(&window, dialog::Mode::Save(suggested)).await?;
    let Some(target) = chosen.into_iter().next() else {
        return Ok(false);
    };
    blocking(move || write_export(&layout, &target, &bytes, encrypt).map(|_| true)).await
}

/// Writes a page's export to `target` by the rule of engine exports: an
/// encrypted one gets `.encrypted` added to its name.
pub(crate) fn write_export(
    layout: &gk_store::WorkspaceLayout,
    target: &Path,
    bytes: &[u8],
    encrypt: Option<bool>,
) -> Result<gk_engine::transfer::single_file::Written, OpError> {
    gk_engine::transfer::single_file::write(layout, target, bytes, encrypt)
}

/// Standard base64 with padding, as the page's `btoa` writes it; `None`
/// for anything else.
fn decode_base64(text: &str) -> Option<Vec<u8>> {
    const fn value(c: u8) -> Option<u32> {
        match c {
            b'A'..=b'Z' => Some((c - b'A') as u32),
            b'a'..=b'z' => Some((c - b'a') as u32 + 26),
            b'0'..=b'9' => Some((c - b'0') as u32 + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }
    let bytes = text.as_bytes();
    if !bytes.len().is_multiple_of(4) {
        return None;
    }
    let mut out = Vec::with_capacity(bytes.len() / 4 * 3);
    let quads = bytes.len() / 4;
    for (i, quad) in bytes.as_chunks::<4>().0.iter().enumerate() {
        let last = i + 1 == quads;
        let pad = if last {
            quad.iter().rev().take_while(|&&c| c == b'=').count()
        } else {
            0
        };
        if pad > 2 {
            return None;
        }
        let mut n = 0u32;
        for &c in &quad[..4 - pad] {
            n = (n << 6) | value(c)?;
        }
        n <<= 6 * pad as u32;
        let three = [(n >> 16) as u8, (n >> 8) as u8, n as u8];
        out.extend_from_slice(&three[..3 - pad]);
    }
    Some(out)
}

// ---------- the platform's dialogs and launcher ----------

/// What the person chooses in a file chooser.
pub(crate) enum Mode {
    /// Choose files to read.
    Open,
    /// Choose one file to upload as a new version of an attached file.
    Version,
    /// Choose where to write, starting with this name.
    Save(String),
    /// Choose where to write an export archive (a `.zip` file, or a new
    /// folder when `folder`), starting with this name.
    Export { name: String, folder: bool },
    /// Choose an archive to import: a `.zip` file, or a folder.
    Import { folder: bool },
    /// Choose the folder backups go to.
    BackupFolder,
    /// A git repository to link to a project.
    Repository,
    /// Choose a folder of Markdown files to import into the wiki.
    WikiFolder,
    /// Choose the folder a wiki is mirrored to.
    MirrorFolder,
    /// Choose a CSV file to import tasks from.
    Csv,
    /// Choose an iCalendar file of holidays.
    Holidays,
    /// Choose another tool's export to import: a file, or a folder of
    /// Markdown notes when `folder`.
    Tool { folder: bool },
    /// Choose a folder agents may use.
    AgentFolder,
    /// Choose the folder a calendar feed's file goes to.
    CalendarFolder,
}

/// What kind of chooser a [`Mode`] shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Choose {
    /// Several files to read.
    Files,
    /// One file to read.
    File,
    /// Where to write a file, asking before it replaces one.
    Save,
    /// A folder.
    Folder,
}

/// A file chooser as every platform shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Spec {
    pub(crate) choose: Choose,
    /// Message IDs of the title and of the confirming button.
    pub(crate) title: &'static str,
    /// (The system's chooser on Windows names its own button.)
    pub(crate) accept: &'static str,
    /// The name to start with, when saving.
    pub(crate) name: Option<String>,
    /// Whether only `.zip` archives are shown.
    pub(crate) zip_only: bool,
}

impl Mode {
    pub(crate) fn spec(self) -> Spec {
        let spec = |choose, title, accept| Spec {
            choose,
            title,
            accept,
            name: None,
            zip_only: false,
        };
        match self {
            Mode::Open => spec(Choose::Files, "chooser-attach-title", "chooser-attach"),
            Mode::Version => spec(Choose::File, "chooser-version-title", "chooser-version"),
            Mode::Save(name) => Spec {
                name: Some(name),
                ..spec(Choose::Save, "chooser-save-title", "chooser-save")
            },
            Mode::Export {
                name,
                folder: false,
            } => Spec {
                name: Some(name),
                zip_only: true,
                ..spec(Choose::Save, "chooser-export-title", "chooser-export")
            },
            // A new folder is named like a file; the export creates it.
            Mode::Export { name, folder: true } => Spec {
                name: Some(name),
                ..spec(
                    Choose::Save,
                    "chooser-export-folder-title",
                    "chooser-export",
                )
            },
            Mode::Import { folder: false } => Spec {
                zip_only: true,
                ..spec(Choose::File, "chooser-import-title", "chooser-import")
            },
            Mode::Import { folder: true } => spec(
                Choose::Folder,
                "chooser-import-folder-title",
                "chooser-import",
            ),
            Mode::BackupFolder => spec(
                Choose::Folder,
                "chooser-backup-folder-title",
                "chooser-backup-folder",
            ),
            Mode::WikiFolder => spec(
                Choose::Folder,
                "chooser-wiki-folder-title",
                "chooser-import",
            ),
            Mode::MirrorFolder => spec(
                Choose::Folder,
                "chooser-mirror-folder-title",
                "chooser-backup-folder",
            ),
            Mode::Csv => spec(Choose::File, "chooser-csv-title", "chooser-import"),
            Mode::Holidays => spec(Choose::File, "chooser-holidays-title", "chooser-import"),
            Mode::Tool { folder: false } => {
                spec(Choose::File, "chooser-tool-title", "chooser-import")
            }
            Mode::Tool { folder: true } => spec(
                Choose::Folder,
                "chooser-tool-folder-title",
                "chooser-import",
            ),
            Mode::AgentFolder => spec(
                Choose::Folder,
                "chooser-agent-folder-title",
                "chooser-backup-folder",
            ),
            Mode::CalendarFolder => spec(
                Choose::Folder,
                "chooser-calendar-folder-title",
                "chooser-backup-folder",
            ),
            Mode::Repository => spec(
                Choose::Folder,
                "chooser-repository-title",
                "chooser-backup-folder",
            ),
        }
    }
}

#[cfg(target_os = "linux")]
pub(crate) mod dialog {
    use std::cell::RefCell;
    use std::path::PathBuf;

    use gk_api::OpError;
    use gtk::prelude::*;
    use gtk::{FileChooserAction, FileChooserNative, ResponseType};
    use tauri::WebviewWindow;

    pub(crate) use super::Mode;
    use super::{Choose, Spec};
    use crate::messages::text;

    /// Shows GTK's native file chooser (the desktop portal's, where there is
    /// one) over `window`, and waits for the answer. Cancel gives no paths.
    pub(crate) async fn choose(
        window: &WebviewWindow,
        mode: Mode,
    ) -> Result<Vec<PathBuf>, OpError> {
        let (answer, answered) = std::sync::mpsc::channel();
        let target = window.clone();
        window
            .run_on_main_thread(move || show(&target, mode, answer))
            .map_err(|e| {
                crate::messages::error(
                    "chooser-failed",
                    &[("error", e.to_string())],
                    OpError::storage,
                )
            })?;
        super::blocking(move || Ok(answered.recv().unwrap_or_default())).await
    }

    fn show(window: &WebviewWindow, mode: Mode, answer: std::sync::mpsc::Sender<Vec<PathBuf>>) {
        let parent = window.gtk_window().ok();
        let Spec {
            choose,
            title,
            accept,
            name,
            zip_only,
        } = mode.spec();
        let action = match choose {
            Choose::Files | Choose::File => FileChooserAction::Open,
            Choose::Save => FileChooserAction::Save,
            Choose::Folder => FileChooserAction::SelectFolder,
        };
        let dialog = FileChooserNative::new(
            Some(&text(title, &[])),
            parent.as_ref(),
            action,
            Some(&text(accept, &[])),
            Some(&text("chooser-cancel", &[])),
        );
        dialog.set_modal(true);
        if choose == Choose::Files {
            dialog.set_select_multiple(true);
        }
        if let Some(name) = name {
            dialog.set_current_name(&name);
        }
        if zip_only {
            let filter = gtk::FileFilter::new();
            filter.set_name(Some(&text("chooser-zip-filter", &[])));
            filter.add_pattern("*.zip");
            filter.add_mime_type("application/zip");
            dialog.add_filter(filter);
        }
        if choose == Choose::Save {
            dialog.set_do_overwrite_confirmation(true);
        }
        // The dialog lives until it answers; then the answer is sent once.
        let keep = RefCell::new(Some((dialog.clone(), answer)));
        dialog.connect_response(move |dialog, response| {
            let paths = if response == ResponseType::Accept {
                dialog.filenames()
            } else {
                Vec::new()
            };
            if let Some((_, answer)) = keep.borrow_mut().take() {
                let _ = answer.send(paths);
            }
        });
        dialog.show();
    }
}

#[cfg(windows)]
pub(crate) mod dialog {
    pub(crate) use super::Mode;
    pub(crate) use crate::platform::windows::choose;
}

#[cfg(not(any(target_os = "linux", windows)))]
pub(crate) mod dialog {
    use std::path::PathBuf;

    use gk_api::OpError;
    use tauri::WebviewWindow;

    pub(crate) use super::Mode;

    pub(crate) async fn choose(
        _window: &WebviewWindow,
        _mode: Mode,
    ) -> Result<Vec<PathBuf>, OpError> {
        Err(crate::messages::error(
            "chooser-unsupported",
            &[],
            OpError::forbidden,
        ))
    }
}

#[cfg(target_os = "linux")]
pub(crate) mod system {
    use std::path::Path;

    use gk_api::OpError;
    use gtk::gio;
    use tauri::AppHandle;

    /// Opens `path` in the desktop's default app for its type (through the
    /// portal inside a sandbox).
    pub(crate) async fn open(app: &AppHandle, path: &Path) -> Result<(), OpError> {
        let uri = gtk::glib::filename_to_uri(path, None)
            .map_err(|e| {
                crate::messages::error(
                    "file-open-name-failed",
                    &[("error", e.to_string())],
                    OpError::storage,
                )
            })?
            .to_string();
        let (answer, answered) = std::sync::mpsc::channel();
        app.run_on_main_thread(move || {
            let result = gio::AppInfo::launch_default_for_uri(
                &uri,
                Some(&crate::memory_env::launch_context()),
            )
            .map_err(|e| e.to_string());
            let _ = answer.send(result);
        })
        .map_err(|e| {
            crate::messages::error(
                "file-open-failed",
                &[("error", e.to_string())],
                OpError::storage,
            )
        })?;
        super::blocking(move || {
            answered
                .recv()
                .map_err(|_| crate::messages::error("app-quitting", &[], OpError::storage))?
                .map_err(|e| {
                    crate::messages::hint(
                        crate::messages::error("file-no-app", &[("error", e)], OpError::storage),
                        "file-no-app-hint",
                        &[],
                    )
                })
        })
        .await
    }
}

#[cfg(windows)]
pub(crate) mod system {
    use std::path::Path;

    use gk_api::OpError;
    use tauri::AppHandle;

    /// Opens `path` in the default program for its type. The copy is first
    /// marked as coming from elsewhere, so that Windows and the program
    /// treat it with the care they give a download.
    pub(crate) async fn open(_app: &AppHandle, path: &Path) -> Result<(), OpError> {
        let path = path.to_owned();
        super::blocking(move || {
            crate::platform::windows::mark_as_downloaded(&path);
            crate::platform::windows::open_path(&path).map_err(|e| {
                crate::messages::hint(
                    crate::messages::error(
                        "file-no-app",
                        &[("error", e.to_string())],
                        OpError::storage,
                    ),
                    "file-no-app-hint",
                    &[],
                )
            })
        })
        .await
    }
}

#[cfg(not(any(target_os = "linux", windows)))]
pub(crate) mod system {
    use std::path::Path;

    use gk_api::OpError;
    use tauri::AppHandle;

    pub(crate) async fn open(_app: &AppHandle, _path: &Path) -> Result<(), OpError> {
        Err(crate::messages::error(
            "file-open-unsupported",
            &[],
            OpError::forbidden,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gk_engine::{Confirmation, EngineConfig, Role};
    use gk_store::WorkspaceLayout;
    use tempfile::TempDir;

    #[test]
    fn base64_exports_decode_and_damaged_ones_are_refused() {
        assert_eq!(decode_base64("").unwrap(), b"");
        assert_eq!(decode_base64("Zg==").unwrap(), b"f");
        assert_eq!(decode_base64("Zm8=").unwrap(), b"fo");
        assert_eq!(decode_base64("Zm9v").unwrap(), b"foo");
        assert_eq!(decode_base64("iVBORw0KGgo=").unwrap(), b"\x89PNG\r\n\x1a\n");
        assert!(decode_base64("Zm9").is_none());
        assert!(decode_base64("Zm=v").is_none());
        assert!(decode_base64("Z===").is_none());
        assert!(decode_base64("Zm9v!A==").is_none());
    }

    /// The smallest PNG: one transparent pixel.
    const PNG: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==";

    fn workspace(dir: &TempDir) -> Workspace {
        let ws = Workspace::open(
            &WorkspaceLayout::new(dir.path().join("Personal")),
            EngineConfig::new(Role::App),
            Confirmation::Refuse,
        );
        ws.call(
            "project.create",
            json!({ "name": "Demo", "key": "GS" }),
            None,
        )
        .unwrap();
        ws.call(
            "task.create",
            json!({ "project": "GS", "title": "One" }),
            None,
        )
        .unwrap();
        ws
    }

    fn attach(ws: &Workspace, name: &str, base64: &str) -> String {
        let change = ws
            .call(
                "file.attach",
                json!({ "task": "GS-1", "name": name, "data_base64": base64 }),
                None,
            )
            .unwrap();
        change["file"]["id"].as_str().unwrap().to_owned()
    }

    #[test]
    fn only_an_attachment_id_or_its_thumbnail_is_a_path() {
        let id = "01a208d6-2413-7095-976e-c39bc5e073ec";
        assert_eq!(attachment_in(&format!("/{id}")), Some((id, Wanted::Image)));
        assert_eq!(
            attachment_in(&format!("/{id}/thumb")),
            Some((id, Wanted::Thumbnail))
        );
        for path in [
            "/",
            "",
            id,
            "/../workspace.db",
            "/01A208D6-2413-7095-976E-C39BC5E073EC",
            "/01a208d6-2413-7095-976e-c39bc5e073ec/thumb/",
            "/01a208d6-2413-7095-976e-c39bc5e073ec/full",
            "/01a208d6-2413-7095-976e-c39bc5e073ec/../thumb",
            "/thumb",
            "/01a208d6x2413-7095-976e-c39bc5e073ec",
        ] {
            assert_eq!(attachment_in(path), None, "{path}");
        }
    }

    #[test]
    fn images_are_served_with_their_sniffed_type_and_nosniff() {
        let dir = TempDir::new().unwrap();
        let ws = workspace(&dir);
        // The name says text; the content is a PNG.
        let id = attach(&ws, "picture.txt", PNG);
        let response = respond(&ws, "GET", &format!("/{id}"));
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()[header::CONTENT_TYPE], "image/png");
        assert_eq!(response.headers()["X-Content-Type-Options"], "nosniff");
        assert!(
            response.headers()[header::CONTENT_SECURITY_POLICY]
                .to_str()
                .unwrap()
                .contains("sandbox")
        );
        assert!(response.body().starts_with(b"\x89PNG"));
        ws.close();
    }

    #[test]
    fn thumbnails_are_served_as_png_and_rebuilt_when_the_cache_lost_them() {
        let dir = TempDir::new().unwrap();
        let ws = workspace(&dir);
        let id = attach(&ws, "dot.png", PNG);
        let response = respond(&ws, "GET", &format!("/{id}/thumb"));
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers()[header::CONTENT_TYPE], "image/png");
        assert_eq!(response.headers()["X-Content-Type-Options"], "nosniff");
        assert!(response.body().starts_with(b"\x89PNG"));
        // The cache is rebuildable: without it the thumbnail is made again.
        std::fs::remove_dir_all(WorkspaceLayout::new(dir.path().join("Personal")).thumbs_dir())
            .unwrap();
        let again = respond(&ws, "GET", &format!("/{id}/thumb"));
        assert_eq!(again.status(), StatusCode::OK);
        assert!(again.body().starts_with(b"\x89PNG"));
        ws.close();
    }

    #[test]
    fn an_encrypted_workspace_serves_its_sealed_images_from_memory() {
        if !gk_store::encryption_available() {
            return;
        }
        let _turn = crate::PASSPHRASE_TESTS
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let dir = TempDir::new().unwrap();
        let layout = WorkspaceLayout::new(dir.path().join("Personal"));
        let ws = workspace(&dir);
        ws.close();
        gk_engine::encryption::change(
            &layout,
            None,
            &gk_engine::encryption::Change::Encrypt(
                gk_store::Passphrase::new("protocol test passphrase").unwrap(),
            ),
            1,
            "test",
        )
        .unwrap();
        let ws = Workspace::open(&layout, EngineConfig::new(Role::App), Confirmation::Refuse);
        let id = attach(&ws, "dot.png", PNG);
        let info = file_info(&ws, &id).unwrap();
        // On disk the file and its thumbnail are sealed …
        let stored = gk_store::file_path(&layout, &info.sha256).unwrap();
        assert!(gk_store::looks_sealed(&stored).unwrap());
        let response = respond(&ws, "GET", &format!("/{id}"));
        assert_eq!(response.status(), StatusCode::OK);
        assert!(response.body().starts_with(b"\x89PNG"));
        // Without the content in the address it is asked for again.
        let bare = respond_to(&ws, "GET", &format!("/{id}"), None);
        assert_eq!(bare.headers()[header::CACHE_CONTROL], "private, no-cache");
        let keyed = respond_to(&ws, "GET", &format!("/{id}"), Some("v=2"));
        assert!(
            keyed.headers()[header::CACHE_CONTROL]
                .to_str()
                .unwrap()
                .contains("immutable")
        );
        let thumb = respond(&ws, "GET", &format!("/{id}/thumb"));
        assert_eq!(thumb.status(), StatusCode::OK);
        assert!(thumb.body().starts_with(b"\x89PNG"));
        let cached = gk_store::thumb_path(&layout, &info.sha256).unwrap();
        assert!(gk_store::looks_sealed(&cached).unwrap());
        // … and nothing plain was written next to them.
        let mut stack = vec![layout.root().to_path_buf()];
        while let Some(folder) = stack.pop() {
            for item in std::fs::read_dir(&folder).unwrap().flatten() {
                let path = item.path();
                if path.is_dir() {
                    stack.push(path);
                } else if let Ok(bytes) = std::fs::read(&path) {
                    assert!(
                        !bytes.starts_with(b"\x89PNG"),
                        "plain image at {}",
                        path.display()
                    );
                }
            }
        }
        ws.close();
    }

    #[test]
    fn a_page_export_follows_the_rule_of_engine_exports() {
        use std::io::Read as _;
        let secret: &[u8] = b"key,title\nTM-1,Quarterly salary review\n";
        let has_secret = |path: &Path| {
            std::fs::read(path)
                .unwrap()
                .windows(6)
                .any(|w| w == b"salary")
        };
        let out = TempDir::new().unwrap();
        // A plain workspace: as before, a plain file, and no way to seal.
        let dir = TempDir::new().unwrap();
        let layout = WorkspaceLayout::new(dir.path().join("Personal"));
        let ws = workspace(&dir);
        let plain = out.path().join("plain.csv");
        assert!(
            !write_export(&layout, &plain, secret, None)
                .unwrap()
                .encrypted
        );
        assert!(has_secret(&plain));
        assert!(write_export(&layout, &plain, secret, Some(true)).is_err());
        ws.close();
        if !gk_store::encryption_available() {
            return;
        }
        let _turn = crate::PASSPHRASE_TESTS
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        gk_engine::encryption::change(
            &layout,
            None,
            &gk_engine::encryption::Change::Encrypt(
                gk_store::Passphrase::new("page export test passphrase").unwrap(),
            ),
            1,
            "test",
        )
        .unwrap();
        let ws = Workspace::open(&layout, EngineConfig::new(Role::App), Confirmation::Refuse);
        // Sealed by default, with the passphrase, so it opens elsewhere.
        let sealed = out.path().join("tasks.csv");
        let picture = out.path().join("gantt.png");
        let written = write_export(&layout, &sealed, secret, None).unwrap();
        assert!(written.encrypted);
        // Its name says it is encrypted; nothing has the chosen name.
        assert_eq!(written.path, out.path().join("tasks.csv.encrypted"));
        assert!(!sealed.exists());
        let sealed = written.path;
        let png = decode_base64(PNG).unwrap();
        let written = write_export(&layout, &picture, &png, None).unwrap();
        assert_eq!(written.path, out.path().join("gantt.png.encrypted"));
        let mut file = std::fs::File::open(&sealed).unwrap();
        let header = gk_store::SealHeader::read(&mut file).unwrap().unwrap();
        assert_eq!(header.kind(), gk_store::SealKind::Passphrase);
        let mut back = Vec::new();
        gk_engine::transfer::single_file::open(&sealed)
            .unwrap()
            .read_to_end(&mut back)
            .unwrap();
        assert_eq!(back, secret);
        // Nothing in the folder is readable: no title, no picture.
        for item in std::fs::read_dir(out.path()).unwrap().flatten() {
            let path = item.path();
            if path != plain {
                assert!(!has_secret(&path), "plain text in {}", path.display());
                assert!(!std::fs::read(&path).unwrap().starts_with(b"\x89PNG"));
            }
        }
        // Turned off for this export: a plain file.
        let chosen = out.path().join("chosen-plain.csv");
        let written = write_export(&layout, &chosen, secret, Some(false)).unwrap();
        assert!(!written.encrypted);
        assert_eq!(written.path, chosen);
        assert!(has_secret(&chosen));
        ws.close();
    }

    #[test]
    fn plain_copies_go_to_a_private_folder_that_is_removed() {
        let first = private_copies::folder().unwrap();
        assert_eq!(private_copies::folder().unwrap(), first);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            let mode = std::fs::metadata(&first).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o700);
        }
        std::fs::write(first.join("copy.txt"), "plain").unwrap();
        private_copies::clean();
        assert!(!first.exists());
        // A folder of a run that ended is swept; others are left.
        let base = TempDir::new().unwrap();
        let ended = base.path().join("glyphkeel-open-4194303999-0");
        let own = base
            .path()
            .join(format!("glyphkeel-open-{}-0", std::process::id()));
        let other = base.path().join("unrelated");
        for folder in [&ended, &own, &other] {
            std::fs::create_dir(folder).unwrap();
        }
        private_copies::sweep_in(base.path());
        assert!(!ended.exists() || !cfg!(target_os = "linux"));
        assert!(own.exists());
        assert!(other.exists());
    }

    #[test]
    fn thumbnails_of_other_files_unknown_ids_and_other_methods_are_refused() {
        let dir = TempDir::new().unwrap();
        let ws = workspace(&dir);
        let text = attach(&ws, "notes.txt", "aGVsbG8K");
        let image = attach(&ws, "dot.png", PNG);
        assert_eq!(
            respond(&ws, "GET", &format!("/{text}/thumb")).status(),
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            respond(&ws, "GET", "/01a208d6-2413-7095-976e-c39bc5e073ec/thumb").status(),
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            respond(&ws, "POST", &format!("/{image}/thumb")).status(),
            StatusCode::METHOD_NOT_ALLOWED
        );
        ws.close();
    }

    #[test]
    fn other_files_unknown_ids_and_other_methods_are_refused() {
        let dir = TempDir::new().unwrap();
        let ws = workspace(&dir);
        // "<script>alert(1)</script>" as an HTML file.
        let html = attach(&ws, "page.html", "PHNjcmlwdD5hbGVydCgxKTwvc2NyaXB0Pg==");
        let text = attach(&ws, "notes.txt", "aGVsbG8K");
        let image = attach(&ws, "dot.png", PNG);
        assert_eq!(
            respond(&ws, "GET", &format!("/{html}")).status(),
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            respond(&ws, "GET", &format!("/{text}")).status(),
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            respond(&ws, "GET", "/01a208d6-2413-7095-976e-c39bc5e073ec").status(),
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            respond(&ws, "GET", "/workspace.db").status(),
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            respond(&ws, "POST", &format!("/{image}")).status(),
            StatusCode::METHOD_NOT_ALLOWED
        );
        ws.close();
    }

    #[test]
    fn dropped_paths_are_taken_once_by_their_own_window() {
        let drops = Drops::default();
        let id = drops.keep("main", vec![PathBuf::from("/tmp/a.txt")]);
        assert_eq!(drops.take("task-GS-1", id), None);
        assert_eq!(
            drops.take("main", id),
            Some(vec![PathBuf::from("/tmp/a.txt")])
        );
        assert_eq!(drops.take("main", id), None);
        for _ in 0..=KEPT_DROPS {
            drops.keep("main", Vec::new());
        }
        assert_eq!(drops.lock().pending.len(), KEPT_DROPS);
    }

    #[test]
    fn attaching_paths_reports_each_failure_by_name() {
        let dir = TempDir::new().unwrap();
        let ws = workspace(&dir);
        let file = dir.path().join("notes.txt");
        std::fs::write(&file, "hello\n").unwrap();
        let task = owner(Some("GS-1".into()), None).unwrap();
        let attached = attach_paths(
            &ws,
            &task,
            &[file.clone(), dir.path().join("missing.txt")],
            false,
        );
        assert_eq!(attached.files.len(), 1);
        assert_eq!(attached.failed.len(), 1);
        assert_eq!(attached.failed[0].name, "missing.txt");
        // A wiki page takes files the same way.
        let page = ws
            .call(
                "wiki.create",
                json!({ "project": "GS", "title": "Notes" }),
                None,
            )
            .unwrap()["page"]["id"]
            .clone();
        let page = owner(None, Some(page.as_str().unwrap().to_owned())).unwrap();
        let attached = attach_paths(&ws, &page, std::slice::from_ref(&file), false);
        assert_eq!(attached.files.len(), 1, "{:?}", attached.failed);
        assert!(attached.files[0]["file"]["page"].is_string());
        // As a version, a file of the same name gets a new version, which
        // opens and saves by its number.
        std::fs::write(&file, "hello again\n").unwrap();
        let again = attach_paths(&ws, &task, std::slice::from_ref(&file), true);
        assert_eq!(again.files[0]["new_version"], true, "{:?}", again.failed);
        let id = again.files[0]["file"]["id"].as_str().unwrap().to_owned();
        let first = version_info(&ws, &id, Some(1)).unwrap();
        let current = version_info(&ws, &id, None).unwrap();
        assert_ne!(first.sha256, current.sha256);
        assert_eq!(first.size, 6);
        assert!(version_info(&ws, &id, Some(9)).is_err());
        assert!(owner(None, None).is_err());
        assert!(owner(Some("GS-1".into()), Some("x".into())).is_err());
        ws.close();
    }

    #[test]
    fn saved_and_opened_copies_get_a_plain_file_name() {
        assert_eq!(safe_name("report.pdf"), "report.pdf");
        assert_eq!(safe_name("../../etc/passwd"), "passwd");
        assert_eq!(safe_name("C:\\Users\\me\\a.txt"), "a.txt");
        assert_eq!(safe_name(".."), "file");
        assert_eq!(safe_name("..."), "file");
        assert_eq!(safe_name("a\u{7}b.txt"), "a_b.txt");
    }

    #[test]
    fn copies_follow_windows_file_name_rules_everywhere() {
        // A colon would name a stream of `a.txt`; the others aren't allowed.
        assert_eq!(safe_name("a.txt:evil.exe"), "a.txt_evil.exe");
        assert_eq!(safe_name("what?<x>|\"*\".md"), "what__x_____.md");
        // Windows drops trailing dots and spaces, so they go first.
        assert_eq!(safe_name("run.exe. . "), "run.exe");
        assert_eq!(safe_name("CON.txt"), "_CON.txt");
        assert_eq!(safe_name("lpt1"), "_lpt1");
        assert_eq!(safe_name("console.txt"), "console.txt");
    }

    #[test]
    fn types_that_windows_runs_or_installs_are_never_opened_there() {
        for name in [
            "x.hta",
            "x.msc",
            "x.CPL",
            "x.reg",
            "x.url",
            "x.iso",
            "x.vhdx",
            "x.chm",
            "x.settingcontent-ms",
            "x.appref-ms",
            "x.psm1",
            "x.msix",
            "x.library-ms",
        ] {
            assert!(windows_risky(name), "{name}");
        }
        // The trailing dot is gone by the time the copy is named.
        assert!(windows_risky(&safe_name("x.hta.")));
        for name in ["x.pdf", "x.png", "x.docx", "notes.txt", "hta", "x.url.txt"] {
            assert!(!windows_risky(name), "{name}");
        }
        assert!(!may_open(
            "run.exe",
            "application/octet-stream",
            "executable"
        ));
        assert!(may_open("report.pdf", "application/pdf", "document"));
        assert_eq!(
            may_open("x.hta", "application/octet-stream", "document"),
            !cfg!(windows)
        );
        // Attached before its type counted as risky: still not opened.
        assert!(!may_open("start.desktop", "text/plain", "text"));
        assert!(!may_open("page.html", "text/html", "text"));
    }

    #[test]
    fn every_chooser_has_its_kind_title_and_filter() {
        let spec = Mode::Open.spec();
        assert_eq!(
            (
                spec.choose,
                spec.title,
                spec.accept,
                spec.name,
                spec.zip_only
            ),
            (
                Choose::Files,
                "chooser-attach-title",
                "chooser-attach",
                None,
                false
            )
        );
        let spec = Mode::Save("a.pdf".into()).spec();
        assert_eq!(
            (spec.choose, spec.name.as_deref(), spec.zip_only),
            (Choose::Save, Some("a.pdf"), false)
        );
        let spec = Mode::Export {
            name: "x.zip".into(),
            folder: false,
        }
        .spec();
        assert_eq!(
            (spec.choose, spec.title, spec.zip_only),
            (Choose::Save, "chooser-export-title", true)
        );
        let spec = Mode::Export {
            name: "x".into(),
            folder: true,
        }
        .spec();
        assert_eq!(
            (spec.choose, spec.title, spec.zip_only),
            (Choose::Save, "chooser-export-folder-title", false)
        );
        let spec = Mode::Import { folder: false }.spec();
        assert_eq!((spec.choose, spec.zip_only), (Choose::File, true));
        for (mode, title) in [
            (Mode::Import { folder: true }, "chooser-import-folder-title"),
            (Mode::BackupFolder, "chooser-backup-folder-title"),
            (Mode::WikiFolder, "chooser-wiki-folder-title"),
            (Mode::MirrorFolder, "chooser-mirror-folder-title"),
            (Mode::AgentFolder, "chooser-agent-folder-title"),
            (Mode::CalendarFolder, "chooser-calendar-folder-title"),
            (Mode::Repository, "chooser-repository-title"),
        ] {
            let spec = mode.spec();
            assert_eq!(
                (spec.choose, spec.title, spec.zip_only),
                (Choose::Folder, title, false)
            );
        }
        // Every title, button and filter has its message.
        let spec = Mode::Version.spec();
        assert_eq!(
            (spec.choose, spec.title, spec.zip_only),
            (Choose::File, "chooser-version-title", false)
        );
        for mode in [
            Mode::Open,
            Mode::Version,
            Mode::Save(String::new()),
            Mode::Export {
                name: String::new(),
                folder: false,
            },
            Mode::Export {
                name: String::new(),
                folder: true,
            },
            Mode::Import { folder: false },
            Mode::Import { folder: true },
            Mode::BackupFolder,
            Mode::WikiFolder,
            Mode::MirrorFolder,
            Mode::Csv,
            Mode::Tool { folder: false },
            Mode::Tool { folder: true },
            Mode::AgentFolder,
            Mode::CalendarFolder,
            Mode::Repository,
        ] {
            let spec = mode.spec();
            for id in [
                spec.title,
                spec.accept,
                "chooser-zip-filter",
                "chooser-cancel",
            ] {
                assert_ne!(crate::messages::text(id, &[]), id);
            }
        }
    }
}
