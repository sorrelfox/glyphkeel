// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Versions of attached files: uploading a new version keeps the earlier
//! ones, the same content makes none, restoring adds an earlier version
//! again as the newest, the oldest beyond the workspace's limit go to the
//! trash, Undo takes an upload back, deleting a version is for good, and
//! the cover, search, archives and encrypted workspaces follow along.

#![allow(clippy::unwrap_used)]

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::{Duration, Instant};

use gk_api::ErrorCode;
use gk_api::ops::common::Via;
use gk_engine::{Confirmation, Context, Engine, EngineConfig, Role};
use gk_store::WorkspaceLayout;
use serde_json::{Value, json};
use tempfile::TempDir;

/// Monday 23 November 2026, 10:00 UTC.
const NOW: i64 = 1_795_428_000_000;

fn config() -> EngineConfig {
    let clock = Arc::new(AtomicI64::new(NOW));
    let mut config = EngineConfig::new(Role::App);
    config.clock = Arc::new(move || clock.fetch_add(1000, Ordering::SeqCst));
    config.time_zone = Some("UTC".to_owned());
    config
}

fn me() -> Context {
    Context::user(Via::App).with_confirmation(Confirmation::Given)
}

fn call(e: &Engine, op: &str, input: Value) -> Value {
    e.call(&me(), op, input)
        .unwrap_or_else(|err| panic!("{op}: {err:?}"))
}

fn fails(e: &Engine, op: &str, input: Value) -> gk_api::OpError {
    e.call(&me(), op, input).unwrap_err()
}

fn b64(text: &str) -> String {
    gk_core::base64_encode(text.as_bytes())
}

fn workspace(dir: &Path) -> Engine {
    let e = Engine::open(&WorkspaceLayout::new(dir.join("Personal")), config()).unwrap();
    call(
        &e,
        "project.create",
        json!({ "name": "Files", "key": "ZZ" }),
    );
    for title in ["Report", "Other"] {
        call(
            &e,
            "task.create",
            json!({ "project": "ZZ", "title": title }),
        );
    }
    e
}

fn attach(e: &Engine, name: &str, text: &str) -> Value {
    call(
        e,
        "file.attach",
        json!({ "task": "ZZ-1", "name": name, "data_base64": b64(text) }),
    )["file"]
        .clone()
}

fn upload(e: &Engine, id: &str, text: &str) -> Value {
    call(
        e,
        "file.upload_version",
        json!({ "attachment": id, "data_base64": b64(text) }),
    )
}

fn versions(e: &Engine, id: &str) -> Vec<Value> {
    call(e, "file.versions", json!({ "attachment": id }))["versions"]
        .as_array()
        .unwrap()
        .clone()
}

fn numbers(e: &Engine, id: &str) -> Vec<u64> {
    versions(e, id)
        .iter()
        .map(|v| v["number"].as_u64().unwrap())
        .collect()
}

fn text_of(e: &Engine, id: &str, version: Option<u32>) -> String {
    let mut input = json!({ "attachment": id });
    if let Some(v) = version {
        input["version"] = json!(v);
    }
    call(e, "file.read", input)["text"]
        .as_str()
        .unwrap()
        .to_owned()
}

fn read_all(e: &Engine) {
    let started = Instant::now();
    loop {
        let turn = e.index_files(Duration::from_secs(2)).unwrap();
        if turn.waiting == 0 {
            return;
        }
        assert!(started.elapsed() < Duration::from_secs(60), "{turn:?}");
    }
}

fn found(e: &Engine, word: &str) -> usize {
    call(e, "search.query", json!({ "text": word }))["items"]
        .as_array()
        .unwrap()
        .len()
}

fn sha(text: &str) -> String {
    gk_store::sha256_hex(text.as_bytes())
}

fn stored(e: &Engine, text: &str) -> bool {
    gk_store::file_path(e.store().layout(), &sha(text)).is_some()
}

#[test]
fn uploads_make_versions_and_the_same_content_makes_none() {
    let dir = TempDir::new().unwrap();
    let e = workspace(dir.path());
    let file = attach(&e, "plan.txt", "first draft");
    let id = file["id"].as_str().unwrap().to_owned();
    // A file with one version says nothing about versions.
    assert!(file.get("version").is_none(), "{file}");
    assert!(file.get("versions").is_none(), "{file}");

    let change = upload(&e, &id, "second draft");
    assert_eq!(change["version"]["number"], 2, "{change}");
    assert_eq!(change["version"]["current"], true);
    assert_eq!(change["file"]["version"], 2);
    assert_eq!(change["file"]["versions"], 2);
    assert!(change["file"]["version_at"].is_string(), "{change}");
    assert_eq!(numbers(&e, &id), [2, 1]);
    assert_eq!(text_of(&e, &id, None), "second draft");
    assert_eq!(text_of(&e, &id, Some(1)), "first draft");
    // Reading a version shows that version's content; a file with versions
    // lists them.
    let old = call(&e, "file.read", json!({ "attachment": id, "version": 1 }));
    assert!(old["file"].get("version").is_none(), "{old}");
    assert_eq!(old["file"]["sha256"], sha("first draft"));
    assert_eq!(old["versions"].as_array().unwrap().len(), 2);
    // The same content as the current version makes no version.
    let same = upload(&e, &id, "second draft");
    assert_eq!(same["unchanged"], true, "{same}");
    assert!(same.get("version").is_none());
    assert!(same.get("group").is_none());
    assert_eq!(numbers(&e, &id), [2, 1]);
    // The task still has one file.
    let task = call(
        &e,
        "task.get",
        json!({ "keys": ["ZZ-1"], "include": ["files"] }),
    );
    assert_eq!(
        task["items"][0]["files"].as_array().unwrap().len(),
        1,
        "{task}"
    );

    // Attaching a file of the same name with as_version makes a version.
    let again = call(
        &e,
        "file.attach",
        json!({ "task": "ZZ-1", "name": "plan.txt", "data_base64": b64("third draft"),
                "as_version": true }),
    );
    assert_eq!(again["new_version"], true, "{again}");
    assert_eq!(again["file"]["id"], id.as_str());
    assert_eq!(again["file"]["version"], 3);
    let same = call(
        &e,
        "file.attach",
        json!({ "task": "ZZ-1", "name": "plan.txt", "data_base64": b64("third draft"),
                "as_version": true }),
    );
    assert_eq!(same["unchanged"], true, "{same}");
    // Without it, or with another name, it is a second file.
    let second = attach(&e, "plan.txt", "a separate copy");
    assert_ne!(second["id"], id.as_str());
    let other = call(
        &e,
        "file.attach",
        json!({ "task": "ZZ-1", "name": "other.txt", "data_base64": b64("x"), "as_version": true }),
    );
    assert!(other.get("new_version").is_none(), "{other}");
    let task = call(
        &e,
        "task.get",
        json!({ "keys": ["ZZ-1"], "include": ["files"] }),
    );
    assert_eq!(
        task["items"][0]["files"].as_array().unwrap().len(),
        3,
        "{task}"
    );

    // An unknown version is refused.
    let err = fails(&e, "file.read", json!({ "attachment": id, "version": 9 }));
    assert_eq!(err.code, ErrorCode::NotFound, "{err:?}");
}

#[test]
fn restoring_adds_an_earlier_version_again_and_undo_takes_changes_back() {
    let dir = TempDir::new().unwrap();
    let e = workspace(dir.path());
    let id = attach(&e, "plan.txt", "one")["id"]
        .as_str()
        .unwrap()
        .to_owned();
    upload(&e, &id, "two");

    // Restore version 1: a new version 3 with its content, sharing its file.
    let restored = call(
        &e,
        "file.restore_version",
        json!({ "attachment": id, "version": 1 }),
    );
    assert_eq!(restored["version"]["number"], 3, "{restored}");
    assert_eq!(restored["version"]["sha256"], sha("one"));
    assert_eq!(text_of(&e, &id, None), "one");
    assert_eq!(numbers(&e, &id), [3, 2, 1]);
    // Restoring the current version changes nothing.
    let same = call(
        &e,
        "file.restore_version",
        json!({ "attachment": id, "version": 3 }),
    );
    assert_eq!(same["unchanged"], true);

    // Undo of the restore: version 2 is current again, 3 is in the trash.
    call(&e, "history.undo", json!({}));
    assert_eq!(text_of(&e, &id, None), "two");
    assert_eq!(numbers(&e, &id), [2, 1]);
    // Undo of the upload: back to version 1.
    call(&e, "history.undo", json!({}));
    assert_eq!(text_of(&e, &id, None), "one");
    assert_eq!(numbers(&e, &id), [1]);
    let file = call(&e, "file.get", json!({ "attachment": id }));
    assert!(file.get("version").is_none(), "{file}");
    // Redo brings the upload back.
    call(&e, "history.redo", json!({}));
    assert_eq!(text_of(&e, &id, None), "two");
    assert_eq!(numbers(&e, &id), [2, 1]);

    // The history shows the change of version on the file.
    let log = call(&e, "history.feed", json!({ "project": "ZZ" }));
    assert!(
        log["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["entity"] == "attachment" && r["fields"]["version"].is_object()),
        "{log}"
    );
}

#[test]
fn the_oldest_versions_go_to_the_trash_and_purging_removes_their_files() {
    let dir = TempDir::new().unwrap();
    let e = workspace(dir.path());
    call(&e, "settings.update", json!({ "file_versions_max": 2 }));
    let err = fails(&e, "settings.update", json!({ "file_versions_max": 0 }));
    assert_eq!(err.code, ErrorCode::Invalid);
    let id = attach(&e, "plan.txt", "v one")["id"]
        .as_str()
        .unwrap()
        .to_owned();
    // Another file shares version 1's content.
    let twin = call(
        &e,
        "file.attach",
        json!({ "task": "ZZ-2", "name": "twin.txt", "data_base64": b64("v one") }),
    );
    upload(&e, &id, "v two");
    let change = upload(&e, &id, "v three");
    let pruned = change["pruned"].as_array().unwrap();
    assert_eq!(pruned.len(), 1, "{change}");
    assert_eq!(pruned[0]["number"], 1);
    assert_eq!(numbers(&e, &id), [3, 2]);
    assert_eq!(change["file"]["versions"], 2);

    // The pruned version is in the trash, with its file's name and number.
    let trash = call(&e, "trash.list", json!({ "kinds": ["file_version"] }));
    let entry = &trash["items"][0];
    assert_eq!(entry["kind"], "file_version", "{trash}");
    assert_eq!(entry["title"], "plan.txt");
    assert_eq!(entry["version"], 1);
    assert_eq!(entry["task"], "ZZ-1");
    let vid = entry["id"].as_str().unwrap().to_owned();

    // It comes back out of the trash as an earlier version.
    call(&e, "trash.restore", json!({ "items": [vid] }));
    assert_eq!(numbers(&e, &id), [3, 2, 1]);
    // The next upload prunes the two oldest beyond the limit.
    let change = upload(&e, &id, "v four");
    assert_eq!(change["pruned"].as_array().unwrap().len(), 2, "{change}");
    assert_eq!(numbers(&e, &id), [4, 3]);

    // Purging the trash removes what nothing else uses: v two's file goes,
    // v one's stays for the twin.
    call(&e, "trash.purge", json!({ "all": true }));
    assert!(!stored(&e, "v two"));
    assert!(stored(&e, "v one"));
    assert_eq!(
        text_of(&e, twin["file"]["id"].as_str().unwrap(), None),
        "v one"
    );
    assert!(stored(&e, "v three"));

    // Undo of an upload whose pruned version was purged meanwhile still
    // works for what is left.
    let err = fails(&e, "file.read", json!({ "attachment": id, "version": 2 }));
    assert_eq!(err.code, ErrorCode::NotFound);
}

#[test]
fn deleting_a_version_is_for_good_and_never_the_current_one() {
    let dir = TempDir::new().unwrap();
    let e = workspace(dir.path());
    let id = attach(&e, "plan.txt", "alpha")["id"]
        .as_str()
        .unwrap()
        .to_owned();
    upload(&e, &id, "beta");
    let err = fails(
        &e,
        "file.delete_version",
        json!({ "attachment": id, "version": 2 }),
    );
    assert_eq!(err.code, ErrorCode::Conflict, "{err:?}");
    let gone = call(
        &e,
        "file.delete_version",
        json!({ "attachment": id, "version": 1 }),
    );
    assert_eq!(gone["version"]["number"], 1, "{gone}");
    assert_eq!(numbers(&e, &id), [2]);
    assert!(!stored(&e, "alpha"));
    let trash = call(&e, "trash.list", json!({}));
    assert_eq!(trash["total"], 0, "{trash}");
    // Undo can't bring it back; the upload of version 2 stays.
    let err = e.call(&me(), "history.undo", json!({})).unwrap_err();
    assert_ne!(err.code, ErrorCode::Storage, "{err:?}");
    assert_eq!(text_of(&e, &id, None), "beta");

    // A whole file purged from the trash takes all its versions' files.
    upload(&e, &id, "gamma");
    call(&e, "file.delete", json!({ "attachment": id }));
    call(&e, "trash.purge", json!({ "all": true }));
    assert!(!stored(&e, "beta"));
    assert!(!stored(&e, "gamma"));
}

#[test]
fn the_cover_and_search_follow_the_current_version() {
    let dir = TempDir::new().unwrap();
    let e = workspace(dir.path());
    let id = attach(&e, "notes.txt", "the wombat clause")["id"]
        .as_str()
        .unwrap()
        .to_owned();
    read_all(&e);
    assert_eq!(found(&e, "wombat"), 1);
    upload(&e, &id, "the platypus line");
    read_all(&e);
    // The new version's text replaces the old one in search.
    assert_eq!(found(&e, "platypus"), 1);
    assert_eq!(found(&e, "wombat"), 0);
    assert_eq!(
        call(&e, "task.search", json!({ "query": "in:files platypus" }))["items"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    // Restoring brings the old text back at once.
    call(
        &e,
        "file.restore_version",
        json!({ "attachment": id, "version": 1 }),
    );
    assert_eq!(found(&e, "wombat"), 1);
    assert_eq!(found(&e, "platypus"), 0);

    // The cover shows the current version's image.
    let image = |w: u32, h: u32| {
        let mut out = std::io::Cursor::new(Vec::new());
        image::RgbaImage::from_pixel(w, h, image::Rgba([10, 20, 30, 255]))
            .write_to(&mut out, image::ImageFormat::Png)
            .unwrap();
        gk_core::base64_encode(&out.into_inner())
    };
    let shot = call(
        &e,
        "file.attach",
        json!({ "task": "ZZ-1", "name": "shot.png", "data_base64": image(4, 3) }),
    )["file"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    call(
        &e,
        "file.cover",
        json!({ "task": "ZZ-1", "attachment": shot }),
    );
    call(
        &e,
        "layout.update",
        json!({ "project": "ZZ", "covers": "chosen" }),
    );
    let cover = || {
        let board = call(&e, "board.get", json!({ "project": "ZZ" }));
        board["columns"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|c| c["cards"].as_array().unwrap().clone())
            .find(|c| c["key"] == "ZZ-1")
            .unwrap()["cover"]
            .clone()
    };
    assert_eq!(cover()["width"], 4);
    call(
        &e,
        "file.upload_version",
        json!({ "attachment": shot, "data_base64": image(8, 6) }),
    );
    assert_eq!(cover()["width"], 8, "{}", cover());
    assert_eq!(cover()["attachment"], shot.as_str());
    let thumb = call(&e, "file.thumbnail", json!({ "attachment": shot }));
    assert_eq!(thumb["width"], 8, "{thumb}");
}

#[test]
fn an_archive_carries_every_version() {
    let dir = TempDir::new().unwrap();
    let e = workspace(dir.path());
    let id = attach(&e, "plan.txt", "draft A")["id"]
        .as_str()
        .unwrap()
        .to_owned();
    attach(&e, "single.txt", "only one");
    upload(&e, &id, "draft B");
    upload(&e, &id, "draft C");
    call(
        &e,
        "file.restore_version",
        json!({ "attachment": id, "version": 2 }),
    );
    call(&e, "settings.update", json!({ "file_versions_max": 3 }));
    upload(&e, &id, "draft D");
    let zip = dir.path().join("zz.zip");
    call(
        &e,
        "transfer.export",
        json!({ "path": zip.to_string_lossy() }),
    );

    let other = TempDir::new().unwrap();
    let b = Engine::open(
        &WorkspaceLayout::new(other.path().join("Personal")),
        config(),
    )
    .unwrap();
    call(
        &b,
        "transfer.import",
        json!({ "path": zip.to_string_lossy() }),
    );
    let task = call(
        &b,
        "task.get",
        json!({ "keys": ["ZZ-1"], "include": ["files"] }),
    );
    let files = task["items"][0]["files"].as_array().unwrap().clone();
    let plan = files.iter().find(|f| f["name"] == "plan.txt").unwrap();
    let single = files.iter().find(|f| f["name"] == "single.txt").unwrap();
    assert!(single.get("versions").is_none(), "{single}");
    let copy = plan["id"].as_str().unwrap().to_owned();
    assert_eq!(plan["version"], 5, "{plan}");
    assert_eq!(numbers(&b, &copy), [5, 4, 3]);
    assert_eq!(text_of(&b, &copy, None), "draft D");
    assert_eq!(text_of(&b, &copy, Some(4)), "draft B");
    assert_eq!(text_of(&b, &copy, Some(3)), "draft C");
    // The pruned versions came along in the trash, and come back.
    let trash = call(&b, "trash.list", json!({ "kinds": ["file_version"] }));
    assert_eq!(trash["total"], 2, "{trash}");
    let items: Vec<String> = trash["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["id"].as_str().unwrap().to_owned())
        .collect();
    call(&b, "trash.restore", json!({ "items": items }));
    assert_eq!(text_of(&b, &copy, Some(1)), "draft A");
    assert_eq!(numbers(&b, &copy), [5, 4, 3, 2, 1]);
}

#[test]
fn a_new_version_of_a_file_in_an_archived_project_or_on_a_trashed_task_is_refused() {
    let dir = TempDir::new().unwrap();
    let e = workspace(dir.path());
    let id = attach(&e, "plan.txt", "one")["id"]
        .as_str()
        .unwrap()
        .to_owned();
    call(
        &e,
        "project.update",
        json!({ "project": "ZZ", "archived": true }),
    );
    let err = e
        .call(
            &me(),
            "file.upload_version",
            json!({ "attachment": id, "data_base64": b64("two") }),
        )
        .unwrap_err();
    assert_ne!(err.code, ErrorCode::Storage, "{err:?}");
    call(
        &e,
        "project.update",
        json!({ "project": "ZZ", "archived": false }),
    );
    call(&e, "task.delete", json!({ "keys": ["ZZ-1"] }));
    let err = e
        .call(
            &me(),
            "file.upload_version",
            json!({ "attachment": id, "data_base64": b64("two") }),
        )
        .unwrap_err();
    assert_eq!(err.code, ErrorCode::NotFound, "{err:?}");
}

/// Every stored file in the content-addressed folder `dir`.
fn blobs(dir: &Path) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    for folder in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        if folder.file_name().len() != 2 {
            continue;
        }
        for file in std::fs::read_dir(folder.path()).unwrap().flatten() {
            out.push(file.path());
        }
    }
    out
}

/// The passphrases a process knows are shared by its threads, so the
/// encrypted workspace is one test.
#[test]
fn an_encrypted_workspace_seals_every_version() {
    if !gk_store::encryption_available() {
        return;
    }
    let dir = TempDir::new().unwrap();
    let layout = WorkspaceLayout::new(dir.path().join("Personal"));
    let e = workspace(dir.path());
    let id = attach(&e, "plan.txt", "plain first")["id"]
        .as_str()
        .unwrap()
        .to_owned();
    e.close();
    let pass = gk_store::Passphrase::new("file versions passphrase").unwrap();
    gk_engine::encryption::change(
        &layout,
        None,
        &gk_engine::encryption::Change::Encrypt(pass),
        NOW,
        "t",
    )
    .unwrap();
    let e = Engine::open(&layout, config()).unwrap();
    upload(&e, &id, "secret second");
    upload(&e, &id, "secret third");
    call(
        &e,
        "file.restore_version",
        json!({ "attachment": id, "version": 2 }),
    );
    assert_eq!(text_of(&e, &id, Some(1)), "plain first");
    assert_eq!(text_of(&e, &id, Some(3)), "secret third");
    assert_eq!(text_of(&e, &id, None), "secret second");
    let all = blobs(&layout.files_dir());
    assert_eq!(all.len(), 3, "{all:?}");
    for blob in &all {
        assert!(gk_store::looks_sealed(blob).unwrap(), "{blob:?}");
        let bytes = std::fs::read(blob).unwrap();
        for word in [&b"secret"[..], b"plain first"] {
            assert!(!bytes.windows(word.len()).any(|w| w == word), "{blob:?}");
        }
    }
    e.close();
}
