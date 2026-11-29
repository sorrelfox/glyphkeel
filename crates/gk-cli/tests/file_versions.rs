// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Versions of attached files from the command line and from agents:
//! uploading a version, listing, reading and restoring versions, and
//! deleting one for good.

#![allow(clippy::unwrap_used)]

mod common;

use std::fs;

use common::{Agent, Workspace};
use serde_json::json;

#[test]
fn the_person_uploads_lists_restores_and_deletes_versions() {
    let ws = Workspace::new();
    ws.ok(&["project", "create", "--name", "Glyphkeel", "--key", "GK"]);
    ws.ok(&["task", "create", "--project", "GK", "--title", "Ship"]);
    let dir = ws.home().join("Documents");
    fs::create_dir_all(&dir).unwrap();
    let first = dir.join("plan.txt");
    fs::write(&first, "First plan.\n").unwrap();
    let attached = ws.json(&[
        "file",
        "attach",
        "--task",
        "GK-1",
        "--path",
        &first.to_string_lossy(),
    ]);
    let id = attached["file"]["id"].as_str().unwrap().to_owned();

    let second = dir.join("plan-2.txt");
    fs::write(&second, "Second plan.\n").unwrap();
    let up = ws.json(&[
        "file",
        "upload-version",
        &id,
        "--path",
        &second.to_string_lossy(),
    ]);
    assert_eq!(up["version"]["number"], 2, "{up}");
    // The file keeps its name.
    assert_eq!(up["file"]["name"], "plan.txt");

    // The same content again changes nothing.
    let same = ws.json(&[
        "file",
        "upload-version",
        &id,
        "--path",
        &second.to_string_lossy(),
    ]);
    assert_eq!(same["unchanged"], true, "{same}");

    let listed = ws.json(&["file", "versions", &id]);
    let numbers: Vec<u64> = listed["versions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["number"].as_u64().unwrap())
        .collect();
    assert_eq!(numbers, [2, 1], "{listed}");
    assert_eq!(listed["keep"], 10);
    // For people, a line per version.
    let people = ws.ok(&["file", "versions", &id]);
    assert!(people.contains("plan.txt"), "{people}");

    let old = ws.json(&["file", "cat", &id, "--version", "1"]);
    assert_eq!(old["text"], "First plan.\n", "{old}");

    let restored = ws.json(&["file", "restore-version", &id, "1"]);
    assert_eq!(restored["version"]["number"], 3, "{restored}");
    assert_eq!(ws.json(&["file", "cat", &id])["text"], "First plan.\n");

    // Attaching a same-named file as a version.
    let renamed = dir.join("again").join("plan.txt");
    fs::create_dir_all(renamed.parent().unwrap()).unwrap();
    fs::write(&renamed, "Fourth plan.\n").unwrap();
    let again = ws.json(&[
        "file",
        "attach",
        "--task",
        "GK-1",
        "--path",
        &renamed.to_string_lossy(),
        "--as-version",
        "true",
    ]);
    assert_eq!(again["new_version"], true, "{again}");
    assert_eq!(again["file"]["version"], 4);

    // Deleting a version is for good; never the current one.
    ws.fails(3, &["file", "delete-version", &id, "4", "--yes"]);
    let gone = ws.json(&["file", "delete-version", &id, "2", "--yes"]);
    assert_eq!(gone["version"]["number"], 2, "{gone}");
    let listed = ws.json(&["file", "versions", &id]);
    assert_eq!(listed["versions"].as_array().unwrap().len(), 3, "{listed}");
}

#[test]
fn agents_attach_as_a_version_read_any_version_and_restore() {
    let ws = Workspace::new();
    ws.ok(&["project", "create", "--name", "Glyphkeel", "--key", "GK"]);
    ws.ok(&["task", "create", "--project", "GK", "--title", "Ship"]);
    let exports = ws.path().join("exports");
    fs::create_dir_all(&exports).unwrap();
    fs::write(exports.join("notes.txt"), "Notes one.\n").unwrap();

    let mut agent = Agent::start(ws.home(), &ws.path(), "Versioner");
    let first = agent.ok(
        "attach_file",
        json!({ "task": "GK-1", "path": "notes.txt" }),
    );
    let id = first["file"]["id"].as_str().unwrap().to_owned();
    fs::write(exports.join("notes.txt"), "Notes two.\n").unwrap();
    let second = agent.ok(
        "attach_file",
        json!({ "task": "GK-1", "path": "notes.txt", "as_version": true }),
    );
    assert_eq!(second["new_version"], true, "{second}");
    assert_eq!(second["file"]["id"], id.as_str());
    assert_eq!(second["file"]["version"], 2);
    let same = agent.ok(
        "attach_file",
        json!({ "task": "GK-1", "path": "notes.txt", "as_version": true }),
    );
    assert_eq!(same["unchanged"], true, "{same}");

    // read_attachment reads the current version and lists them all.
    let current = agent.ok("read_attachment", json!({ "attachment": id }));
    assert_eq!(current["text"], "Notes two.\n", "{current}");
    assert_eq!(
        current["versions"].as_array().unwrap().len(),
        2,
        "{current}"
    );
    let old = agent.ok("read_attachment", json!({ "attachment": id, "version": 1 }));
    assert_eq!(old["text"], "Notes one.\n", "{old}");

    let restored = agent.ok(
        "restore_file_version",
        json!({ "attachment": id, "version": 1 }),
    );
    assert_eq!(restored["version"]["number"], 3, "{restored}");
    // Only the person changes how many versions are kept.
    let refused = agent.call("update_settings", json!({ "file_versions_max": 3 }));
    assert_eq!(refused["isError"], true, "{refused}");
    // An agent with the standard profile can't delete a version for good.
    let refused = agent.call(
        "delete_file_version",
        json!({ "attachment": id, "version": 2 }),
    );
    assert_eq!(refused["isError"], true, "{refused}");
    agent.finish();
    let listed = ws.json(&["file", "versions", &id]);
    assert_eq!(listed["versions"].as_array().unwrap().len(), 3, "{listed}");
}
