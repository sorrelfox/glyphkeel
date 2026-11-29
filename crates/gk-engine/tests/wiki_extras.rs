// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! The wiki's extras over a real workspace: the tasks related to a page,
//! templates for new pages, and mirroring a wiki into a folder of Markdown
//! files, one way and two ways, with its safety rules.

#![allow(clippy::unwrap_used)]

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

use gk_api::ops::common::Via;
use gk_api::{ErrorCode, OpError, Profile};
use gk_engine::{Confirmation, Context, Engine, EngineConfig, Role, SessionStart};
use gk_store::WorkspaceLayout;
use serde_json::{Value, json};
use tempfile::TempDir;

const START: i64 = 1_795_000_000_000;

struct Ws {
    engine: Engine,
    dir: TempDir,
}

fn config(clock: &Arc<AtomicI64>) -> EngineConfig {
    let tick = Arc::clone(clock);
    let mut config = EngineConfig::new(Role::App);
    config.clock = Arc::new(move || tick.fetch_add(1, Ordering::SeqCst));
    config
}

fn open() -> Ws {
    let dir = tempfile::tempdir().unwrap();
    let layout = WorkspaceLayout::new(dir.path().join("Personal"));
    let clock = Arc::new(AtomicI64::new(START));
    let engine = Engine::open(&layout, config(&clock)).unwrap();
    let ws = Ws { engine, dir };
    ws.call(
        "project.create",
        json!({ "name": "Task Manager", "key": "TM" }),
    );
    ws
}

fn me() -> Context {
    Context::user(Via::App).with_confirmation(Confirmation::Given)
}

impl Ws {
    fn call(&self, op: &str, input: Value) -> Value {
        self.engine
            .call(&me(), op, input)
            .unwrap_or_else(|e| panic!("{op}: {e:?}"))
    }

    fn fail(&self, op: &str, input: Value) -> OpError {
        self.engine.call(&me(), op, input).unwrap_err()
    }

    fn page(&self, title: &str, body: &str) -> Value {
        self.call(
            "wiki.create",
            json!({ "project": "TM", "title": title, "body": body }),
        )["page"]
            .clone()
    }

    fn get(&self, page: &str) -> Value {
        self.call("wiki.get", json!({ "project": "TM", "page": page }))
    }

    fn folder(&self, name: &str) -> std::path::PathBuf {
        let path = self.dir.path().join(name);
        std::fs::create_dir_all(&path).unwrap();
        path
    }
}

fn keys(group: &Value) -> Vec<String> {
    group["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["key"].as_str().unwrap().to_owned())
        .collect()
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

// ---------------------------------------------------------------------
// Related tasks

#[test]
fn related_tasks_come_from_links_mentions_and_macros() {
    let ws = open();
    ws.page(
        "Release plan",
        "# Plan\n\n## Dates\n\nSee TM-3 and TM-9.\n\n{{tasks title:macro}}\n",
    );
    ws.call(
        "task.create",
        json!({ "project": "TM", "title": "Links the page", "description": "Read [[Release plan]]." }),
    );
    ws.call(
        "task.create",
        json!({ "project": "TM", "title": "Links a heading", "description": "See [[release plan#Dates]]." }),
    );
    ws.call(
        "task.create",
        json!({ "project": "TM", "title": "Mentioned", "priority": "high", "due_date": "2026-12-01" }),
    );
    ws.call(
        "task.create",
        json!({ "project": "TM", "title": "A macro task" }),
    );
    ws.call(
        "task.create",
        json!({ "project": "TM", "title": "Another macro one" }),
    );

    let related = ws.call(
        "wiki.related_tasks",
        json!({ "project": "TM", "page": "Release plan" }),
    );
    assert_eq!(keys(&related["link_here"]), ["TM-1", "TM-2"], "{related}");
    assert_eq!(
        related["link_here"]["items"][1]["heading"], "Dates",
        "the heading its link names"
    );
    // TM-9 names no task, so it isn't listed.
    assert_eq!(keys(&related["mentioned"]), ["TM-3"]);
    let mentioned = &related["mentioned"]["items"][0];
    assert_eq!(mentioned["priority"], "high");
    assert_eq!(mentioned["due_date"], "2026-12-01");
    assert_eq!(mentioned["status"]["category"], "todo");
    assert_eq!(keys(&related["from_macros"]), ["TM-4", "TM-5"]);
    assert_eq!(related["from_macros"]["total"], 2);

    // Closed tasks are counted, and listed only when asked for.
    ws.call("task.move", json!({ "key": "TM-2", "status": "Done" }));
    let related = ws.call(
        "wiki.related_tasks",
        json!({ "project": "TM", "page": "Release plan" }),
    );
    assert_eq!(keys(&related["link_here"]), ["TM-1"]);
    assert_eq!(related["link_here"]["total"], 2);
    assert_eq!(related["link_here"]["closed"], 1);
    let all = ws.call(
        "wiki.related_tasks",
        json!({ "project": "TM", "page": "Release plan", "closed": true }),
    );
    assert_eq!(keys(&all["link_here"]), ["TM-1", "TM-2"]);
    assert_eq!(all["link_here"]["items"][1]["closed"], true);

    // Removing the link removes the row.
    ws.call(
        "task.update",
        json!({ "key": "TM-1", "description": "Nothing here." }),
    );
    let related = ws.call(
        "wiki.related_tasks",
        json!({ "project": "TM", "page": "Release plan", "closed": true }),
    );
    assert_eq!(keys(&related["link_here"]), ["TM-2"]);

    // wiki.get adds them on request, closed ones included.
    let page = ws.call(
        "wiki.get",
        json!({ "project": "TM", "page": "Release plan", "include": ["related_tasks"] }),
    );
    assert_eq!(keys(&page["related_tasks"]["link_here"]), ["TM-2"]);
    assert_eq!(keys(&page["related_tasks"]["mentioned"]), ["TM-3"]);
    assert!(ws.get("Release plan").get("related_tasks").is_none());
}

// ---------------------------------------------------------------------
// Templates

#[test]
fn new_pages_start_from_templates_with_their_placeholders_filled() {
    let ws = open();
    ws.call(
        "version.create",
        json!({ "project": "TM", "name": "1.4", "due_date": "2026-12-20" }),
    );
    let template = ws.page(
        "Weekly",
        "# {{title}}\n\n{{date}} in {{project}} for {{version}}\n\n{{toc}}\n\n{{weather}}\n",
    );
    ws.call(
        "wiki.update",
        json!({ "page": template["id"], "template": true }),
    );
    let made = ws.call(
        "wiki.create",
        json!({ "project": "TM", "title": "Week 48", "template": "Weekly" }),
    )["page"]
        .clone();
    let day = made["created_at"].as_str().unwrap()[..10].to_owned();
    assert_eq!(
        made["body"],
        format!("# Week 48\n\n{day} in Task Manager for 1.4\n\n{{{{toc}}}}\n\n{{{{weather}}}}\n")
    );

    // The templates that come with the program, by name.
    let notes = ws.call(
        "wiki.create",
        json!({ "project": "TM", "title": "Kick-off", "template": "meeting-notes" }),
    )["page"]
        .clone();
    let body = notes["body"].as_str().unwrap();
    assert!(
        body.starts_with(&format!("{day} · Task Manager\n\n## ")),
        "{body}"
    );
    assert!(body.contains("- [ ] "), "{body}");
    let retro = ws.call(
        "wiki.create",
        json!({ "project": "TM", "title": "Retro 1", "template": "retro" }),
    )["page"]["body"]
        .clone();
    assert!(retro.as_str().unwrap().contains("· 1.4"), "{retro}");
    let missing = ws.fail(
        "wiki.create",
        json!({ "project": "TM", "title": "X", "template": "weather" }),
    );
    assert_eq!(missing.code, ErrorCode::NotFound);

    // The list: the project's templates, then the built-in ones.
    let list = ws.call("wiki.templates", json!({ "project": "TM" }));
    let names: Vec<&str> = list["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        names,
        [
            template["id"].as_str().unwrap(),
            "meeting-notes",
            "decision",
            "runbook",
            "retro"
        ]
    );
    assert_eq!(list["items"][0]["title"], "Weekly");
    assert!(
        list["items"][0]["body"]
            .as_str()
            .unwrap()
            .contains("{{date}}")
    );
    assert_eq!(list["items"][1]["built_in"], true);
    assert_eq!(list["items"][1]["title"], "Meeting notes");
    assert!(
        list["items"][2]["body"]
            .as_str()
            .unwrap()
            .contains("{{version}}")
    );
}

#[test]
fn templates_stay_out_of_lists_and_searches_unless_asked_for() {
    let ws = open();
    let template = ws.page("Runbook shape", "Steps to follow");
    ws.call(
        "wiki.create",
        json!({ "project": "TM", "title": "Inside the template", "parent": template["id"] }),
    );
    ws.page("Ordinary page", "Steps of the release");
    ws.call(
        "wiki.update",
        json!({ "page": template["id"], "template": true }),
    );
    let titles = |v: &Value, at: &str| -> Vec<String> {
        v["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| i.pointer(at).unwrap().as_str().unwrap().to_owned())
            .collect()
    };
    let list = ws.call("wiki.list", json!({ "project": "TM" }));
    assert_eq!(titles(&list, "/title"), ["Ordinary page"]);
    let all = ws.call("wiki.list", json!({ "project": "TM", "templates": true }));
    assert_eq!(all["total"], 3);
    let found = ws.call("wiki.search", json!({ "project": "TM", "text": "steps" }));
    assert_eq!(titles(&found, "/page/title"), ["Ordinary page"]);
    let found = ws.call(
        "wiki.search",
        json!({ "project": "TM", "text": "steps", "templates": true }),
    );
    assert_eq!(found["total"], 2);
    let found = ws.call("wiki.search", json!({ "project": "TM", "text": "inside" }));
    assert_eq!(
        found["total"], 0,
        "pages inside a template are left out too"
    );
}

// ---------------------------------------------------------------------
// Mirroring

fn mirror(ws: &Ws, folder: &Path, two_way: bool) -> Value {
    ws.call(
        "wiki.mirror.update",
        json!({ "project": "TM", "to": folder.to_string_lossy(), "two_way": two_way }),
    )
}

/// A small tree: Guide holds Setup, which links back with a heading.
fn tree(ws: &Ws) -> (Value, Value, Value) {
    let guide = ws.page(
        "Guide",
        "# Guide\n\nStart with [[Setup]], then [[Setup#Install|install it]].\n",
    );
    let setup = ws.call(
        "wiki.create",
        json!({ "project": "TM", "title": "Setup", "parent": guide["id"],
                "body": "## Install\n\nBack to [[Guide]] and [[#Install]].\n" }),
    )["page"]
        .clone();
    let notes = ws.page("Notes", "Plain text.\n");
    (guide, setup, notes)
}

#[test]
fn a_mirror_writes_the_tree_with_front_matter_and_relative_links() {
    let ws = open();
    let (guide, setup, _) = tree(&ws);
    let folder = ws.folder("docs");
    let done = mirror(&ws, &folder, false);
    assert_eq!(done["written"], 3, "{done}");
    assert_eq!(done["mirror"]["files"], 3);
    let text = read(&folder.join("guide.md"));
    assert!(
        text.starts_with(&format!(
            "---\ntitle: \"Guide\"\nid: {}\nupdated: ",
            guide["id"].as_str().unwrap()
        )),
        "{text}"
    );
    assert!(
        text.ends_with("---\n\n# Guide\n\nStart with [Setup](guide/setup.md), then [install it](guide/setup.md#install).\n"),
        "{text}"
    );
    let text = read(&folder.join("guide/setup.md"));
    assert!(
        text.contains(&format!("parent: {}\n", guide["id"].as_str().unwrap())),
        "{text}"
    );
    assert!(
        text.contains("Back to [Guide](../guide.md) and [Install](#install)."),
        "{text}"
    );
    assert!(folder.join("notes.md").is_file());

    // A page change writes again: a renamed page renames its file, and
    // the links to it follow.
    ws.call(
        "wiki.update",
        json!({ "page": setup["id"], "title": "Getting started" }),
    );
    assert!(!folder.join("guide/setup.md").exists());
    let text = read(&folder.join("guide/getting-started.md"));
    assert!(text.contains("title: \"Getting started\""));
    let text = read(&folder.join("guide.md"));
    assert!(
        text.contains("Start with [Setup](guide/getting-started.md), then [install it](guide/getting-started.md#install)."),
        "{text}"
    );
    // A page in the trash takes its file with it.
    ws.call("wiki.delete", json!({ "project": "TM", "page": "Notes" }));
    assert!(!folder.join("notes.md").exists());

    let status = ws.call("wiki.mirror.get", json!({ "project": "TM" }));
    assert_eq!(
        status["folder"],
        std::fs::canonicalize(&folder)
            .unwrap()
            .to_string_lossy()
            .as_ref()
    );
    assert!(status["synced_at"].is_string());
    assert_eq!(status["files"], 2);

    // Stopping leaves the files.
    ws.call("wiki.mirror.remove", json!({ "project": "TM" }));
    ws.call(
        "wiki.update",
        json!({ "page": guide["id"], "title": "Handbook" }),
    );
    assert!(folder.join("guide.md").exists(), "no longer written");
    assert!(!folder.join("handbook.md").exists());
    assert!(
        ws.call("wiki.mirror.get", json!({ "project": "TM" }))
            .get("folder")
            .is_none()
    );
}

#[test]
fn files_the_mirror_did_not_write_are_left_alone() {
    let ws = open();
    ws.page("Guide", "Text\n");
    let folder = ws.folder("docs");
    std::fs::write(folder.join("guide.md"), "the person's own file\n").unwrap();
    std::fs::write(folder.join("README.md"), "keep me\n").unwrap();
    let done = mirror(&ws, &folder, false);
    assert_eq!(done["blocked"], json!(["guide.md"]), "{done}");
    assert_eq!(read(&folder.join("guide.md")), "the person's own file\n");
    ws.call(
        "wiki.update",
        json!({ "project": "TM", "page": "Guide", "title": "Other" }),
    );
    assert_eq!(read(&folder.join("README.md")), "keep me\n");
    assert_eq!(read(&folder.join("guide.md")), "the person's own file\n");
    assert!(folder.join("other.md").is_file());
}

#[cfg(unix)]
#[test]
fn a_mirror_never_writes_through_a_link() {
    let ws = open();
    let guide = ws.page("Guide", "Text\n");
    ws.call(
        "wiki.create",
        json!({ "project": "TM", "title": "Setup", "parent": guide["id"], "body": "x" }),
    );
    let folder = ws.folder("docs");
    let outside = ws.folder("outside");
    std::os::unix::fs::symlink(&outside, folder.join("guide")).unwrap();
    let err = ws.fail(
        "wiki.mirror.update",
        json!({ "project": "TM", "to": folder.to_string_lossy() }),
    );
    assert_eq!(err.code, ErrorCode::Storage, "{err:?}");
    assert_eq!(std::fs::read_dir(&outside).unwrap().count(), 0);
    let status = ws.call("wiki.mirror.get", json!({ "project": "TM" }));
    assert!(status["error"].is_string(), "{status}");
}

#[test]
fn the_folder_is_the_persons_choice() {
    let ws = open();
    ws.page("Guide", "Text\n");
    // Not inside the workspace.
    let inside = ws.dir.path().join("Personal").join("docs");
    let err = ws.fail(
        "wiki.mirror.update",
        json!({ "project": "TM", "to": inside.to_string_lossy() }),
    );
    assert_eq!(err.code, ErrorCode::Invalid);
    // Not for agents, nor scripts that name the folder of an agent.
    let session = ws
        .engine
        .start_session(&SessionStart {
            name: "helper".into(),
            client_id: None,
            client_version: None,
            profile: Profile::Full,
        })
        .unwrap();
    let agent = Context::agent("helper", session, Profile::Full);
    let folder = ws.folder("docs");
    for (op, input) in [
        (
            "wiki.mirror.update",
            json!({ "project": "TM", "to": folder.to_string_lossy() }),
        ),
        ("wiki.sync", json!({ "project": "TM" })),
        ("wiki.mirror.get", json!({ "project": "TM" })),
        ("wiki.mirror.remove", json!({ "project": "TM" })),
    ] {
        let err = ws.engine.call(&agent, op, input).unwrap_err();
        assert_eq!(err.code, ErrorCode::Forbidden, "{op}: {err:?}");
    }
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 0);
    let err = ws.fail("wiki.sync", json!({ "project": "TM" }));
    assert_eq!(err.code, ErrorCode::NotFound);
}

#[test]
fn two_way_edits_to_files_become_revisions() {
    let ws = open();
    let (guide, setup, _) = tree(&ws);
    let folder = ws.folder("docs");
    mirror(&ws, &folder, true);
    let file = folder.join("guide.md");
    let text = read(&file);
    std::fs::write(&file, text.replace("# Guide\n", "# Guide\n\nA new line.\n")).unwrap();
    let done = ws.call("wiki.sync", json!({ "project": "TM" }));
    assert_eq!(done["imported"][0]["id"], guide["id"], "{done}");
    let page = ws.get("Guide");
    // The relative links came back as wiki links.
    assert_eq!(
        page["body"],
        "# Guide\n\nA new line.\n\nStart with [[Setup]], then [[Setup#Install|install it]].\n"
    );
    let history = ws.call("wiki.history", json!({ "project": "TM", "page": "Guide" }));
    assert_eq!(
        history["items"][0]["message"],
        "Edited outside Glyphkeel, in the mirrored folder"
    );
    // The file is in step again, and a second sync does nothing.
    let again = ws.call("wiki.sync", json!({ "project": "TM" }));
    assert_eq!(again["written"], 0, "{again}");
    assert!(again.get("imported").is_none());

    // A heading link inside the page and a link back survive an edit.
    let file = folder.join("guide/setup.md");
    std::fs::write(&file, read(&file).replace("Back to", "Go back to")).unwrap();
    ws.call("wiki.sync", json!({ "project": "TM" }));
    assert_eq!(
        ws.call("wiki.get", json!({ "page": setup["id"] }))["body"],
        "## Install\n\nGo back to [[Guide]] and [[#Install]].\n"
    );

    // A new file is a new page, inside the page of its folder.
    std::fs::write(
        folder.join("guide/faq.md"),
        "Questions; see [the guide](../guide.md).\n",
    )
    .unwrap();
    let done = ws.call("wiki.sync", json!({ "project": "TM" }));
    assert_eq!(done["created"][0]["title"], "faq", "{done}");
    let faq = ws.get("faq");
    assert_eq!(faq["parent"]["id"], guide["id"]);
    assert_eq!(faq["body"], "Questions; see [[Guide|the guide]].\n");
    // It now has front matter of its own.
    assert!(read(&folder.join("guide/faq.md")).starts_with("---\ntitle: \"faq\""));
}

#[test]
fn two_way_conflicts_keep_the_file_as_a_conflict_copy() {
    let ws = open();
    let page = ws.page("Plan", "one\ntwo\nthree\n");
    let folder = ws.folder("docs");
    mirror(&ws, &folder, true);
    let file = folder.join("plan.md");
    let written = read(&file);
    // The file and the page change the same line.
    std::fs::write(&file, written.replace("two", "two from the file")).unwrap();
    let rev = ws.get("Plan")["revision"].clone();
    // Saving in the app first reads the folder, so the clash is found then.
    ws.call(
        "wiki.update",
        json!({ "page": page["id"], "body": "one\ntwo from the app\nthree\n", "base_revision": rev }),
    );
    // The app's save is the page's text; the file's edit is the conflict copy.
    let got = ws.get("Plan");
    assert_eq!(got["body"], "one\ntwo from the app\nthree\n");
    assert_eq!(got["conflict_copies"], 1, "{got}");
    let status = ws.call("wiki.mirror.get", json!({ "project": "TM" }));
    assert_eq!(status["conflicts"][0]["id"], page["id"], "{status}");
    // The file is left as the person wrote it until the conflict is resolved.
    assert!(read(&file).contains("two from the file"));
}

#[test]
fn two_way_a_conflict_from_both_sides() {
    let ws = open();
    let page = ws.page("Plan", "one\ntwo\nthree\n");
    let folder = ws.folder("docs");
    mirror(&ws, &folder, true);
    // Stop writing for a moment, change the page, then the file.
    ws.call("wiki.mirror.remove", json!({ "project": "TM" }));
    let rev = ws.get("Plan")["revision"].clone();
    ws.call(
        "wiki.update",
        json!({ "page": page["id"], "body": "one\ntwo from the app\nthree\n", "base_revision": rev }),
    );
    let file = folder.join("plan.md");
    std::fs::write(&file, read(&file).replace("two", "two from the file")).unwrap();
    ws.call(
        "wiki.mirror.update",
        json!({ "project": "TM", "to": folder.to_string_lossy(), "two_way": true }),
    );
    let got = ws.get("Plan");
    assert_eq!(got["body"], "one\ntwo from the app\nthree\n");
    assert_eq!(got["conflict_copies"], 1, "{got}");
    let status = ws.call("wiki.mirror.get", json!({ "project": "TM" }));
    assert_eq!(status["conflicts"][0]["id"], page["id"], "{status}");
    assert!(read(&file).contains("two from the file"), "left alone");
}

#[test]
fn two_way_a_deleted_file_waits_for_the_person() {
    let ws = open();
    let (_, _, notes) = tree(&ws);
    let folder = ws.folder("docs");
    mirror(&ws, &folder, true);
    std::fs::remove_file(folder.join("notes.md")).unwrap();
    let done = ws.call("wiki.sync", json!({ "project": "TM" }));
    assert_eq!(done["mirror"]["missing"][0]["id"], notes["id"], "{done}");
    assert!(!folder.join("notes.md").exists(), "not written again");
    assert_eq!(ws.get("Notes")["id"], notes["id"], "the page stays");
    // Other changes don't bring it back either.
    ws.call("wiki.update", json!({ "project": "TM", "page": "Guide", "edits": [{ "old_text": "Start", "new_text": "Begin" }] }));
    assert!(!folder.join("notes.md").exists());

    // Kept: the file is written again.
    ws.call(
        "wiki.sync",
        json!({ "project": "TM", "restore_missing": true }),
    );
    assert!(folder.join("notes.md").is_file());
    // Confirmed: the page goes to the trash.
    std::fs::remove_file(folder.join("notes.md")).unwrap();
    ws.call("wiki.sync", json!({ "project": "TM" }));
    let done = ws.call(
        "wiki.sync",
        json!({ "project": "TM", "delete_missing": true }),
    );
    assert_eq!(done["trashed"][0]["id"], notes["id"], "{done}");
    assert_eq!(
        ws.fail("wiki.get", json!({ "project": "TM", "page": "Notes" }))
            .code,
        ErrorCode::NotFound
    );
    assert!(done["mirror"].get("missing").is_none());
}

#[test]
fn a_missing_folder_changes_nothing() {
    let ws = open();
    tree(&ws);
    let folder = ws.folder("docs");
    mirror(&ws, &folder, true);
    std::fs::remove_dir_all(&folder).unwrap();
    let err = ws.fail("wiki.sync", json!({ "project": "TM" }));
    assert_eq!(err.code, ErrorCode::Storage);
    assert_eq!(ws.call("wiki.list", json!({ "project": "TM" }))["total"], 3);
    assert!(!folder.exists(), "not made again behind the person's back");
}

#[test]
fn a_mirrored_folder_imports_into_a_new_project_as_the_same_pages() {
    let ws = open();
    let (_, _, _) = tree(&ws);
    ws.call(
        "file.attach",
        json!({ "page": "Notes", "project": "TM", "name": "dot.txt", "data_base64": "aGVsbG8=" }),
    );
    let notes = ws.get("Notes");
    let file_id = ws.call(
        "wiki.get",
        json!({ "project": "TM", "page": "Notes", "include": ["files"] }),
    )["files"][0]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    ws.call(
        "wiki.update",
        json!({ "project": "TM", "page": "Notes", "body": format!("See [the file](gk-file://{file_id}).\n"),
                "base_revision": notes["revision"] }),
    );
    let folder = ws.folder("docs");
    mirror(&ws, &folder, false);
    assert_eq!(read(&folder.join("files/dot.txt")), "hello");
    assert!(read(&folder.join("notes.md")).ends_with("See [the file](files/dot.txt).\n"));

    ws.call("project.create", json!({ "name": "Copy", "key": "CP" }));
    let made = ws.call(
        "wiki.import",
        json!({ "project": "CP", "path": folder.to_string_lossy() }),
    );
    assert_eq!(made["pages"], 3, "{made}");
    assert_eq!(made["attachments"], 1);
    let list = ws.call("wiki.list", json!({ "project": "CP" }));
    let titles: Vec<(&str, u64)> = list["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| (p["title"].as_str().unwrap(), p["depth"].as_u64().unwrap()))
        .collect();
    assert_eq!(titles, [("Guide", 0), ("Setup", 1), ("Notes", 0)]);
    for title in ["Guide", "Setup"] {
        let a = ws.call("wiki.get", json!({ "project": "TM", "page": title }))["body"].clone();
        let b = ws.call("wiki.get", json!({ "project": "CP", "page": title }))["body"].clone();
        assert_eq!(a, b, "{title}");
    }
    let copied = ws.call("wiki.get", json!({ "project": "CP", "page": "Notes" }))["body"].clone();
    assert!(
        copied
            .as_str()
            .unwrap()
            .starts_with("See [the file](gk-file://"),
        "{copied}"
    );
}

#[test]
fn an_encrypted_workspace_mirrors_only_when_the_person_confirms_plain_files() {
    if !gk_store::encryption_available() {
        return;
    }
    let dir = TempDir::new().unwrap();
    let layout = WorkspaceLayout::new(dir.path().join("Personal"));
    let clock = Arc::new(AtomicI64::new(START));
    {
        let engine = Engine::open(&layout, config(&clock)).unwrap();
        engine
            .call(
                &me(),
                "project.create",
                json!({ "name": "Secret", "key": "ZZ" }),
            )
            .unwrap();
        engine
            .call(
                &me(),
                "wiki.create",
                json!({ "project": "ZZ", "title": "Plans", "body": "secret\n" }),
            )
            .unwrap();
        engine.close();
    }
    gk_engine::encryption::change(
        &layout,
        None,
        &gk_engine::encryption::Change::Encrypt(
            gk_store::Passphrase::new("mirror test passphrase").unwrap(),
        ),
        START + 10_000,
        "t",
    )
    .unwrap();
    let engine = Engine::open(&layout, config(&clock)).unwrap();
    let folder = dir.path().join("docs");
    let refused = engine
        .call(
            &me(),
            "wiki.mirror.update",
            json!({ "project": "ZZ", "to": folder.to_string_lossy() }),
        )
        .unwrap_err();
    assert_eq!(refused.code, ErrorCode::Invalid, "{refused:?}");
    assert!(!folder.join("plans.md").exists());
    engine
        .call(
            &me(),
            "wiki.mirror.update",
            json!({ "project": "ZZ", "to": folder.to_string_lossy(), "plain_files": true }),
        )
        .unwrap();
    assert!(read(&folder.join("plans.md")).ends_with("secret\n"));
}

#[test]
fn the_folder_belongs_to_this_computer_not_to_the_workspace() {
    let dir = TempDir::new().unwrap();
    let clock = Arc::new(AtomicI64::new(START));
    let settings = dir.path().join("config").join("settings.json");
    let layout = WorkspaceLayout::new(dir.path().join("Personal"));
    let with_settings = |file: Option<&Path>| {
        let mut c = config(&clock);
        if let Some(f) = file {
            c.wiki_mirrors = gk_engine::MirrorSettings::File(f.to_path_buf());
        }
        c
    };
    let call = |e: &Engine, op: &str, input: Value| {
        e.call(&me(), op, input)
            .unwrap_or_else(|err| panic!("{op}: {err:?}"))
    };
    let folder = dir.path().join("docs");
    let archive = dir.path().join("copy.zip");
    {
        let engine = Engine::open(&layout, with_settings(Some(&settings))).unwrap();
        call(
            &engine,
            "project.create",
            json!({ "name": "Task Manager", "key": "TM" }),
        );
        call(
            &engine,
            "wiki.create",
            json!({ "project": "TM", "title": "Guide", "body": "one\n" }),
        );
        call(
            &engine,
            "wiki.mirror.update",
            json!({ "project": "TM", "to": folder.to_string_lossy(), "two_way": true }),
        );
        // The choice is in the person's settings file, not the workspace.
        let kept = gk_store::UserSettings::load(&settings);
        assert_eq!(kept.wiki_mirrors.len(), 1);
        assert!(kept.wiki_mirrors[0].two_way);
        call(
            &engine,
            "transfer.export",
            json!({ "path": archive.to_string_lossy() }),
        );
        engine.close();
    }
    let written = read(&folder.join("guide.md"));

    // Another computer opens the same workspace: it has no such setting, so
    // changing the page writes nothing to the first computer's folder.
    {
        let engine = Engine::open(&layout, with_settings(None)).unwrap();
        call(
            &engine,
            "wiki.update",
            json!({ "project": "TM", "page": "Guide", "edits": [{ "old_text": "one", "new_text": "two" }] }),
        );
        assert_eq!(read(&folder.join("guide.md")), written);
        assert!(
            call(&engine, "wiki.mirror.get", json!({ "project": "TM" }))
                .get("folder")
                .is_none()
        );
        assert_eq!(
            engine
                .call(&me(), "wiki.sync", json!({ "project": "TM" }))
                .unwrap_err()
                .code,
            ErrorCode::NotFound
        );
        engine.close();
    }

    // A copy imported into another workspace, on this computer: still
    // nothing, the setting names this workspace only.
    let other = WorkspaceLayout::new(dir.path().join("Other"));
    let engine = Engine::open(&other, with_settings(Some(&settings))).unwrap();
    call(
        &engine,
        "transfer.import",
        json!({ "path": archive.to_string_lossy() }),
    );
    call(
        &engine,
        "wiki.update",
        json!({ "project": "TM", "page": "Guide", "edits": [{ "old_text": "one", "new_text": "three" }] }),
    );
    assert_eq!(read(&folder.join("guide.md")), written);
    assert!(
        call(&engine, "wiki.mirror.get", json!({ "project": "TM" }))
            .get("folder")
            .is_none()
    );
    engine.close();

    // Back on the first computer, the mirror is there and catches up.
    let engine = Engine::open(&layout, with_settings(Some(&settings))).unwrap();
    call(&engine, "wiki.sync", json!({ "project": "TM" }));
    assert!(read(&folder.join("guide.md")).ends_with("two\n"));
    call(&engine, "wiki.mirror.remove", json!({ "project": "TM" }));
    assert!(
        gk_store::UserSettings::load(&settings)
            .wiki_mirrors
            .is_empty()
    );
}

/// Data set L: run with
/// `cargo test -p gk-engine --release --test wiki_extras -- --ignored --nocapture`.
#[test]
#[ignore = "a timing run on the large data set"]
fn data_set_l_related_tasks_and_a_mirror_write_in_reasonable_time() {
    use std::time::Instant;
    let dir = TempDir::new().unwrap();
    let archive = dir.path().join("seed-L");
    gk_seed::generate(gk_seed::DataSet::Large, 1)
        .unwrap()
        .write_to(&archive)
        .unwrap();
    let layout = WorkspaceLayout::new(dir.path().join("L"));
    let e = Engine::open(&layout, EngineConfig::new(Role::Cli)).unwrap();
    let call = |op: &str, input: Value| {
        e.call(&me(), op, input)
            .unwrap_or_else(|err| panic!("{op}: {err:?}"))
    };
    call(
        "transfer.import",
        json!({ "path": archive.to_string_lossy() }),
    );
    let pages = call("wiki.list", json!({ "project": "BULK", "templates": true }));
    let home = pages["items"][0]["id"].as_str().unwrap().to_owned();
    // 1,000 tasks link to the page, it names 200 by key and lists open ones.
    let mut keys = Vec::new();
    for n in 1..=1_000 {
        let key = format!("BULK-{n}");
        call(
            "task.update",
            json!({ "key": key, "description": format!("See [[{home}]] and [[{home}#Notes]].") }),
        );
        if n <= 200 {
            keys.push(key);
        }
    }
    let page = call("wiki.get", json!({ "page": home }));
    call(
        "wiki.update",
        json!({ "page": home, "base_revision": page["revision"],
                "body": format!("{}\n\n{}\n\n{{{{tasks is:open}}}}\n", page["body"].as_str().unwrap(), keys.join(" ")) }),
    );
    for closed in [false, true] {
        let mut took = Vec::new();
        let mut out = Value::Null;
        for _ in 0..5 {
            let started = Instant::now();
            out = call(
                "wiki.related_tasks",
                json!({ "page": home, "closed": closed }),
            );
            took.push(started.elapsed());
        }
        took.sort();
        println!(
            "related tasks (closed: {closed}): median {:.1?}, groups {}/{}/{}",
            took[2],
            out["link_here"]["total"],
            out["mentioned"]["total"],
            out["from_macros"]["total"]
        );
    }
    let folder = dir.path().join("docs");
    let started = Instant::now();
    let done = call(
        "wiki.mirror.update",
        json!({ "project": "BULK", "to": folder.to_string_lossy() }),
    );
    println!(
        "first mirror write: {:.1?}, {} files written",
        started.elapsed(),
        done["written"]
    );
    let started = Instant::now();
    call(
        "wiki.update",
        json!({ "page": home, "edits": [{ "old_text": "{{tasks is:open}}", "new_text": "{{tasks is:open sort:priority}}" }] }),
    );
    println!(
        "one page change with the mirror written after it: {:.1?}",
        started.elapsed()
    );
    let started = Instant::now();
    let again = call("wiki.sync", json!({ "project": "BULK" }));
    println!(
        "a sync with nothing to write: {:.1?} ({} written)",
        started.elapsed(),
        again["written"]
    );
}
