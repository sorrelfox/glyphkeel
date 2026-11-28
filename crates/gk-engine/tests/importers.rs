// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Importing the files other tools export: a Trello board, a Todoist
//! backup, GitHub issues and Markdown notes. Each is checked first, then
//! imported as one change that Undo takes back.

#![allow(clippy::unwrap_used)]

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

use gk_api::ErrorCode;
use gk_api::ops::common::Via;
use gk_engine::{Context, Engine, EngineConfig, Role};
use gk_store::WorkspaceLayout;
use serde_json::{Value, json};
use tempfile::TempDir;

/// 2026-11-02T06:00:00Z, a Monday.
const MONDAY: i64 = 1_793_599_200_000;

fn open(dir: &TempDir) -> Engine {
    let clock = Arc::new(AtomicI64::new(MONDAY));
    let tick = Arc::clone(&clock);
    let mut config = EngineConfig::new(Role::App);
    config.clock = Arc::new(move || tick.load(Ordering::SeqCst));
    config.time_zone = Some("UTC".into());
    let e = Engine::open(&WorkspaceLayout::new(dir.path().join("Personal")), config).unwrap();
    call(
        &e,
        "project.create",
        json!({ "name": "Acme", "key": "ACM" }),
    );
    e
}

fn call(e: &Engine, op: &str, input: Value) -> Value {
    e.call(&Context::user(Via::Cli), op, input)
        .unwrap_or_else(|err| panic!("{op}: {err:?}"))
}

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/import")
        .join(name)
}

fn path(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

fn task(e: &Engine, key: &str) -> Value {
    call(
        e,
        "task.get",
        json!({ "keys": [key], "include": ["comments", "subtasks", "checklist"] }),
    )["items"][0]
        .clone()
}

fn search(e: &Engine, query: &str) -> Vec<Value> {
    call(e, "task.search", json!({ "query": query, "limit": 200 }))["items"]
        .as_array()
        .unwrap()
        .clone()
}

fn by_title(e: &Engine, project: &str, title: &str) -> Value {
    let found = search(e, &format!("project:{project}"));
    let t = found
        .iter()
        .find(|t| t["title"] == title)
        .unwrap_or_else(|| panic!("no task {title:?} in {project}"));
    task(e, t["key"].as_str().unwrap())
}

fn label_names(t: &Value) -> Vec<String> {
    let mut v: Vec<String> = t["labels"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| l["name"].as_str().unwrap().to_owned())
        .collect();
    v.sort();
    v
}

fn field(t: &Value, name: &str) -> Value {
    t["fields"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["name"] == name)
        .map_or(Value::Null, |f| f["value"].clone())
}

fn codes(items: &Value) -> Vec<String> {
    let mut out = Vec::new();
    for i in items.as_array().unwrap() {
        if let Some(ps) = i["problems"].as_array() {
            for p in ps {
                out.push(p["code"].as_str().unwrap().to_owned());
            }
        }
    }
    out.sort();
    out
}

#[test]
fn a_trello_board_is_checked_then_imported_as_one_change() {
    let dir = TempDir::new().unwrap();
    let e = open(&dir);
    let file = path(&fixture("trello-board.json"));
    let checked = call(
        &e,
        "transfer.import_trello",
        json!({ "project": "ACM", "path": file, "dry_run": true }),
    );
    assert_eq!(checked["dry_run"], true);
    assert_eq!(checked["counts"]["items"], 20, "{checked}");
    assert_eq!(checked["counts"]["created"], 19);
    assert_eq!(checked["counts"]["skipped"], 1);
    assert_eq!(checked["counts"]["comments"], 3);
    assert_eq!(codes(&checked["items"]), ["archived"]);
    let statuses = checked["statuses"].as_array().unwrap();
    let mapped: Vec<(String, String, bool)> = statuses
        .iter()
        .map(|s| {
            (
                s["source"].as_str().unwrap().to_owned(),
                s["category"].as_str().unwrap().to_owned(),
                s["new"].as_bool().unwrap_or(false),
            )
        })
        .collect();
    assert_eq!(
        mapped,
        [
            ("To Do".to_owned(), "todo".to_owned(), false),
            ("Doing".to_owned(), "in_progress".to_owned(), true),
            ("Done".to_owned(), "done".to_owned(), false),
        ]
    );
    assert!(
        search(&e, "project:ACM").is_empty(),
        "a dry run makes nothing"
    );

    let done = call(
        &e,
        "transfer.import_trello",
        json!({ "project": "ACM", "path": file, "members": true }),
    );
    assert_eq!(done["counts"]["created"], 19);
    assert_eq!(done["counts"]["closed"], 7);
    assert_eq!(done["counts"]["dated"], 19);
    assert_eq!(search(&e, "project:ACM").len(), 19);

    let seeds = by_title(&e, "ACM", "Order seed potatoes");
    assert_eq!(seeds["status"]["name"], "To do");
    assert_eq!(seeds["due_date"], "2026-11-20");
    assert_eq!(seeds["start_date"], "2026-11-10");
    assert_eq!(seeds["created_at"], "2026-10-01T08:00:00.000Z");
    let text = seeds["description"].as_str().unwrap();
    assert!(text.starts_with("Two sacks of **Charlotte**"), "{text}");
    assert!(
        text.contains("- [Seed list](https://example.org/seeds.pdf)"),
        "{text}"
    );
    assert_eq!(label_names(&seeds), ["Planting"]);
    assert_eq!(field(&seeds, "Trello people"), json!(["Robin Example"]));

    let beds = by_title(&e, "ACM", "Plan the spring beds");
    assert_eq!(beds["checklist"]["done"], 2);
    assert_eq!(beds["checklist"]["total"], 3);
    assert!(beds["description"].as_str().unwrap().contains("### Beds"));
    assert_eq!(label_names(&beds), ["Urgent", "sky"]);
    assert_eq!(beds["comments"].as_array().unwrap().len(), 1);

    let door = by_title(&e, "ACM", "Fix the shed door");
    let comments = door["comments"].as_array().unwrap();
    assert_eq!(comments.len(), 2);
    let bodies: Vec<&str> = comments
        .iter()
        .map(|c| c["body"].as_str().unwrap())
        .collect();
    assert!(
        bodies.contains(
            &"> Robin Example wrote on Oct 6, 2026:\n\nThe hinge is rusted through; I bought a new one."
        ),
        "{bodies:?}"
    );
    assert!(
        bodies
            .iter()
            .any(|b| b.starts_with("> sam_gardens wrote on Oct 7, 2026:"))
    );

    let labels = call(&e, "project.get", json!({ "project": "ACM" }));
    let hue = |name: &str| {
        labels["labels"]
            .as_array()
            .unwrap()
            .iter()
            .find(|l| l["name"] == name)
            .map(|l| l["hue"].as_str().unwrap().to_owned())
    };
    assert_eq!(hue("Planting").as_deref(), Some("green"));
    assert_eq!(hue("Tools").as_deref(), Some("orange"));
    assert_eq!(hue("Urgent").as_deref(), Some("red"));
    assert_eq!(hue("sky").as_deref(), Some("teal"));

    // A card in Done keeps when it got there.
    let finished = by_title(&e, "ACM", "Mend the compost lid");
    assert_eq!(finished["status"]["name"], "Done");
    assert_eq!(finished["closed_at"], "2026-10-09T20:00:00.000Z");

    // One Undo takes the whole import back.
    let group = done["group"].as_str().unwrap();
    let undone = call(&e, "history.revert", json!({ "groups": [group] }));
    assert_eq!(undone["reverted"].as_array().unwrap().len(), 1, "{undone}");
    assert!(search(&e, "project:ACM").is_empty());
}

#[test]
fn a_trello_board_can_go_to_a_new_project_with_archived_cards_closed() {
    let dir = TempDir::new().unwrap();
    let e = open(&dir);
    let done = call(
        &e,
        "transfer.import_trello",
        json!({
            "path": path(&fixture("trello-board.json")),
            "archived": true,
            "statuses": { "Doing": "In progress" },
        }),
    );
    assert_eq!(done["new_projects"], json!(["CG"]));
    assert_eq!(done["counts"]["created"], 20);
    assert_eq!(done["counts"]["statuses"], 0, "Doing went to In progress");
    let project = call(&e, "project.get", json!({ "project": "CG" }));
    assert_eq!(project["name"], "Community Garden");
    let hose = by_title(&e, "CG", "Replace the hose fitting");
    assert!(hose["closed_at"].is_string());
    let rack = by_title(&e, "CG", "Sort the tool rack");
    assert_eq!(rack["status"]["name"], "In progress");
}

fn zip_of(dir: &TempDir, files: &[(&str, &str)]) -> PathBuf {
    let out = dir.path().join("todoist-backup.zip");
    let mut zip = zip::ZipWriter::new(std::fs::File::create(&out).unwrap());
    for (name, fixture_name) in files {
        zip.start_file(*name, zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(&std::fs::read(fixture(fixture_name)).unwrap())
            .unwrap();
    }
    zip.finish().unwrap();
    out
}

#[test]
fn a_todoist_backup_becomes_sub_projects_with_nesting_priorities_and_notes() {
    let dir = TempDir::new().unwrap();
    let e = open(&dir);
    let backup = zip_of(
        &dir,
        &[
            ("Home [2203306141].csv", "todoist/home.csv"),
            ("Work [2203306142].csv", "todoist/work.csv"),
        ],
    );
    let checked = call(
        &e,
        "transfer.import_todoist",
        json!({ "project": "ACM", "path": path(&backup), "dry_run": true }),
    );
    assert_eq!(checked["counts"]["items"], 12, "{checked}");
    assert_eq!(
        codes(&checked["items"]),
        ["unread_date", "unread_recurrence"],
        "{checked}"
    );
    let gutters = checked["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["title"] == "Clean the gutters")
        .unwrap();
    assert_eq!(gutters["problems"][0]["args"]["value"], "every blue moon");
    let done = call(
        &e,
        "transfer.import_todoist",
        json!({ "project": "ACM", "path": path(&backup) }),
    );
    assert_eq!(done["new_projects"], json!(["HOME", "WORK"]));
    assert_eq!(done["counts"]["created"], 12);
    assert_eq!(done["counts"]["subtasks"], 3);
    assert_eq!(done["counts"]["comments"], 3);
    assert_eq!(done["counts"]["recurring"], 2);
    let home = call(&e, "project.get", json!({ "project": "HOME" }));
    assert_eq!(home["parent"], "ACM", "{home}");

    // Todoist's 1 is the highest priority.
    for (title, priority) in [
        ("Rake the leaves", "urgent"),
        ("Plan the week's meals", "high"),
        ("Descale the kettle", "normal"),
        ("Water the tomatoes", "none"),
    ] {
        let t = by_title(&e, "HOME", title);
        assert_eq!(t["priority"], priority, "{title}");
    }
    let kettle = by_title(&e, "HOME", "Descale the kettle");
    assert_eq!(kettle["status"]["name"], "Kitchen");
    assert_eq!(kettle["due_date"], "2026-12-01");
    assert_eq!(label_names(&kettle), ["chores"]);
    let note = kettle["comments"][0]["body"].as_str().unwrap();
    assert!(note.starts_with("> Alex Sample wrote:"), "{note}");
    assert!(note.ends_with("The white vinegar works too."));

    // Nesting by INDENT.
    let list = by_title(&e, "HOME", "Make the shopping list");
    let meals = by_title(&e, "HOME", "Plan the week's meals");
    assert_eq!(list["parent"], meals["key"]);
    let pantry = by_title(&e, "HOME", "Check the pantry");
    assert_eq!(pantry["parent"], list["key"]);
    assert!(
        meals["recurrence"].is_object() || meals["recurring"] == true,
        "{meals}"
    );

    let boiler = by_title(&e, "HOME", "Book the boiler service");
    assert!(
        boiler["description"]
            .as_str()
            .unwrap()
            .contains("sometime soonish")
    );
    let slides = by_title(&e, "WORK", "Collect the screenshots");
    assert_eq!(
        slides["parent"],
        by_title(&e, "WORK", "Prepare the slides")["key"]
    );

    let group = done["group"].as_str().unwrap();
    let undone = call(&e, "history.revert", json!({ "groups": [group] }));
    assert_eq!(undone["reverted"].as_array().unwrap().len(), 1, "{undone}");
    assert!(search(&e, "project:ACM").is_empty());
}

#[test]
fn todoist_sections_can_be_labels_and_one_csv_goes_into_the_project() {
    let dir = TempDir::new().unwrap();
    let e = open(&dir);
    let done = call(
        &e,
        "transfer.import_todoist",
        json!({
            "project": "ACM",
            "path": path(&fixture("todoist/home.csv")),
            "sections_as": "labels",
        }),
    );
    assert_eq!(done["projects"], json!(["ACM"]));
    assert!(done["new_projects"].as_array().is_none_or(Vec::is_empty));
    let rake = by_title(&e, "ACM", "Rake the leaves");
    assert_eq!(label_names(&rake), ["Garden", "chores", "outdoors"]);
}

#[test]
fn github_issues_import_and_a_second_import_updates_instead_of_duplicating() {
    let dir = TempDir::new().unwrap();
    let e = open(&dir);
    let file = path(&fixture("github-issues.json"));
    let done = call(
        &e,
        "transfer.import_github",
        json!({ "project": "ACM", "path": file }),
    );
    assert_eq!(done["counts"]["created"], 30, "{done}");
    assert_eq!(done["counts"]["closed"], 10);
    assert_eq!(done["counts"]["versions"], 2);
    assert_eq!(done["counts"]["dated"], 30);

    let crash = by_title(&e, "ACM", "Crash when the list is empty");
    assert_eq!(crash["key"], "ACM-1", "oldest issue first");
    assert_eq!(field(&crash, "GitHub #"), 1);
    assert_eq!(crash["created_at"], "2026-09-01T09:00:00.000Z");
    assert_eq!(crash["closed_at"], "2026-09-05T11:00:00.000Z");
    assert_eq!(crash["status"]["name"], "Done");
    assert!(
        crash["description"]
            .as_str()
            .unwrap()
            .starts_with("[GitHub issue #1](https://github.com/example-org/notekeeper/issues/1)")
    );
    assert_eq!(label_names(&crash), ["bug"]);
    assert_eq!(crash["fix_version"]["name"], "v1.2");
    assert_eq!(crash["comments"].as_array().unwrap().len(), 2);
    let open_one = by_title(&e, "ACM", "Typo in the install guide");
    assert_eq!(open_one["status"]["name"], "Backlog");
    assert_eq!(
        label_names(&open_one),
        ["documentation", "good first issue"]
    );
    let version = call(
        &e,
        "version.get",
        json!({ "version": "v1.2", "project": "ACM" }),
    );
    assert_eq!(version["due_date"], "2026-10-15", "{version}");
    assert_eq!(search(&e, "project:ACM cf.github>25").len(), 5);

    // The same file again: nothing changes.
    let again = call(
        &e,
        "transfer.import_github",
        json!({ "project": "ACM", "path": file }),
    );
    assert_eq!(again["counts"]["unchanged"], 30, "{again}");
    assert_eq!(again["counts"]["created"], 0);
    assert_eq!(search(&e, "project:ACM").len(), 30);

    // An edited file: only the changed issues are updated.
    let mut issues: Vec<Value> =
        serde_json::from_slice(&std::fs::read(fixture("github-issues.json")).unwrap()).unwrap();
    for i in &mut issues {
        if i["number"] == 2 {
            i["title"] = json!("Typo in the installation guide");
        }
        if i["number"] == 3 {
            i["state"] = json!("CLOSED");
            i["closedAt"] = json!("2026-10-20T10:00:00Z");
        }
    }
    issues.push(json!({
        "number": 31, "title": "Draft: faster search", "body": "", "state": "OPEN",
        "labels": [], "milestone": null, "createdAt": "2026-10-30T10:00:00Z", "closedAt": null,
        "comments": [], "assignees": [],
        "url": "https://github.com/example-org/notekeeper/pull/31"
    }));
    let edited = dir.path().join("issues.json");
    std::fs::write(&edited, serde_json::to_vec(&issues).unwrap()).unwrap();
    let changed = call(
        &e,
        "transfer.import_github",
        json!({ "project": "ACM", "path": path(&edited) }),
    );
    assert_eq!(changed["counts"]["updated"], 2, "{changed}");
    assert_eq!(changed["counts"]["unchanged"], 28);
    assert_eq!(changed["counts"]["skipped"], 1, "the pull request");
    assert_eq!(task(&e, "ACM-2")["title"], "Typo in the installation guide");
    assert!(task(&e, "ACM-3")["closed_at"].is_string());
}

#[test]
fn markdown_notes_in_three_styles_give_tasks_subtasks_labels_and_dates() {
    let dir = TempDir::new().unwrap();
    let e = open(&dir);
    let checked = call(
        &e,
        "transfer.import_markdown",
        json!({
            "project": "ACM",
            "path": path(&fixture("markdown/plain.md")),
            "priorities": "bangs",
            "dry_run": true,
        }),
    );
    let tree: Vec<(String, u64, bool)> = checked["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| {
            (
                i["title"].as_str().unwrap().to_owned(),
                i["depth"].as_u64().unwrap(),
                i["closed"].as_bool().unwrap_or(false),
            )
        })
        .collect();
    assert_eq!(
        tree,
        [
            ("Book the van".to_owned(), 0, false),
            ("Tell the landlord".to_owned(), 0, true),
            ("Pack the kitchen".to_owned(), 0, false),
            ("Forward the post".to_owned(), 0, false),
            ("Change the address at the bank".to_owned(), 0, false),
            ("Cancel the gym".to_owned(), 0, false),
        ]
    );
    call(
        &e,
        "transfer.import_markdown",
        json!({
            "project": "ACM",
            "path": path(&fixture("markdown/plain.md")),
            "priorities": "bangs",
        }),
    );
    call(
        &e,
        "transfer.import_markdown",
        json!({ "project": "ACM", "path": path(&fixture("markdown/obsidian.md")) }),
    );
    call(
        &e,
        "transfer.import_markdown",
        json!({ "project": "ACM", "path": path(&fixture("markdown/outline.md")), "headings_as": "nothing" }),
    );

    struct Case {
        title: &'static str,
        labels: &'static [&'static str],
        due: Option<&'static str>,
        priority: &'static str,
        closed: bool,
        parent: Option<&'static str>,
    }
    let cases = [
        Case {
            title: "Book the van",
            labels: &["Move house", "move"],
            due: None,
            priority: "none",
            closed: false,
            parent: None,
        },
        Case {
            title: "Tell the landlord",
            labels: &["Move house"],
            due: None,
            priority: "none",
            closed: true,
            parent: None,
        },
        Case {
            title: "Pack the kitchen",
            labels: &["Move house"],
            due: Some("2026-12-10"),
            priority: "none",
            closed: false,
            parent: None,
        },
        Case {
            title: "Forward the post",
            labels: &["Move house"],
            due: None,
            priority: "high",
            closed: false,
            parent: None,
        },
        Case {
            title: "Change the address at the bank",
            labels: &["Paperwork", "money"],
            due: None,
            priority: "none",
            closed: false,
            parent: None,
        },
        Case {
            title: "Cancel the gym",
            labels: &["Paperwork"],
            due: Some("2026-11-03"),
            priority: "none",
            closed: false,
            parent: None,
        },
        Case {
            title: "Renew the passport",
            labels: &["Errands"],
            due: Some("2027-01-15"),
            priority: "high",
            closed: false,
            parent: None,
        },
        Case {
            title: "Return the library books",
            labels: &["Errands"],
            due: None,
            priority: "none",
            closed: true,
            parent: None,
        },
        Case {
            title: "Buy a birthday card",
            labels: &["Errands", "family"],
            due: None,
            priority: "low",
            closed: false,
            parent: None,
        },
        Case {
            title: "Write the card",
            labels: &["Errands"],
            due: Some("2026-12-02"),
            priority: "none",
            closed: false,
            parent: Some("Buy a birthday card"),
        },
        Case {
            title: "Write the abstract",
            labels: &[],
            due: None,
            priority: "none",
            closed: false,
            parent: None,
        },
        Case {
            title: "Collect the diagrams",
            labels: &[],
            due: None,
            priority: "none",
            closed: false,
            parent: Some("Build the slides"),
        },
        Case {
            title: "Script the demo",
            labels: &[],
            due: None,
            priority: "none",
            closed: false,
            parent: Some("Record the demo"),
        },
    ];
    for c in cases {
        let t = by_title(&e, "ACM", c.title);
        assert_eq!(label_names(&t), c.labels, "{}", c.title);
        assert_eq!(t["due_date"].as_str(), c.due, "{}", c.title);
        assert_eq!(t["priority"], c.priority, "{}", c.title);
        assert_eq!(t["closed_at"].is_string(), c.closed, "{}", c.title);
        let parent = c.parent.map(|p| by_title(&e, "ACM", p)["key"].clone());
        assert_eq!(t.get("parent").cloned(), parent, "{}", c.title);
    }
    let kitchen = by_title(&e, "ACM", "Pack the kitchen");
    assert_eq!(
        kitchen["description"],
        "Wrap the glasses in newspaper.\nLabel every box."
    );
    let books = by_title(&e, "ACM", "Return the library books");
    assert_eq!(books["created_at"], "2026-10-01T12:00:00.000Z");
    assert_eq!(books["closed_at"], "2026-10-20T12:00:00.000Z");
    let rehearse = by_title(&e, "ACM", "Rehearse with the team");
    assert_eq!(rehearse["description"], "Book the small meeting room.");
    assert!(
        search(&e, "project:ACM")
            .iter()
            .all(|t| t["title"] != "not a task, inside code")
    );
}

#[test]
fn pasted_markdown_and_write_back() {
    let dir = TempDir::new().unwrap();
    let e = open(&dir);
    let pasted = call(
        &e,
        "transfer.import_markdown",
        json!({ "project": "ACM", "text": "- [ ] Book the hall #event\n- [ ] Send invitations", "dry_run": true }),
    );
    assert_eq!(pasted["counts"]["created"], 2);
    assert_eq!(pasted["items"][0]["key"], "ACM-1");
    let err = e
        .call(
            &Context::user(Via::Cli),
            "transfer.import_markdown",
            json!({ "project": "ACM", "text": "- [ ] x", "write_back": true }),
        )
        .unwrap_err();
    assert_eq!(err.code, ErrorCode::Invalid);

    // Off by default: the file stays as it was.
    let note = dir.path().join("todo.md");
    let original =
        "# Week\n\n- [ ] Call the plumber\n  - [x] Find the number\n- [ ] Pay the bill\n";
    std::fs::write(&note, original).unwrap();
    call(
        &e,
        "transfer.import_markdown",
        json!({ "project": "ACM", "path": path(&note) }),
    );
    assert_eq!(std::fs::read_to_string(&note).unwrap(), original);

    let other = dir.path().join("other.md");
    std::fs::write(&other, original).unwrap();
    let done = call(
        &e,
        "transfer.import_markdown",
        json!({ "project": "ACM", "path": path(&other), "write_back": true }),
    );
    let backup = PathBuf::from(done["backup"].as_str().unwrap());
    assert_eq!(std::fs::read_to_string(&backup).unwrap(), original);
    assert_eq!(
        std::fs::read_to_string(&other).unwrap(),
        "# Week\n\n- [ ] ACM-4 Call the plumber\n  - [x] ACM-5 Find the number\n- [ ] ACM-6 Pay the bill\n"
    );
    // Imported again, the written-back items are left out.
    let again = call(
        &e,
        "transfer.import_markdown",
        json!({ "project": "ACM", "path": path(&other), "dry_run": true }),
    );
    assert_eq!(again["counts"]["created"], 0, "{again}");
    assert_eq!(again["counts"]["skipped"], 3);
}

#[test]
fn hostile_files_are_refused_with_a_message() {
    let dir = TempDir::new().unwrap();
    let e = open(&dir);
    for (op, bytes) in [
        ("transfer.import_trello", &b"{\"lists\": 5}"[..]),
        ("transfer.import_trello", b"{}"),
        ("transfer.import_github", b"[{\"number\": \"x\"}]"),
        ("transfer.import_github", b"\xff\xfe\x00"),
        ("transfer.import_todoist", b"PK\x03\x04broken"),
        ("transfer.import_todoist", b"a,b\n1,2\n"),
    ] {
        let p = dir.path().join("bad");
        std::fs::write(&p, bytes).unwrap();
        let err = e
            .call(
                &Context::user(Via::Cli),
                op,
                json!({ "project": "ACM", "path": path(&p), "dry_run": true }),
            )
            .unwrap_err();
        assert_eq!(err.code, ErrorCode::Invalid, "{op}: {err:?}");
        assert!(!err.message.is_empty());
    }
    let err = e
        .call(
            &Context::user(Via::Cli),
            "transfer.import_trello",
            json!({ "project": "ACM" }),
        )
        .unwrap_err();
    assert_eq!(err.code, ErrorCode::Invalid);
}

#[test]
fn cut_and_changed_files_never_panic() {
    let dir = TempDir::new().unwrap();
    let e = open(&dir);
    let p = dir.path().join("input");
    let mut seen = 0;
    for (op, file) in [
        ("transfer.import_trello", "trello-board.json"),
        ("transfer.import_github", "github-issues.json"),
        ("transfer.import_todoist", "todoist/home.csv"),
        ("transfer.import_markdown", "markdown/obsidian.md"),
    ] {
        let bytes = std::fs::read(fixture(file)).unwrap();
        let step = (bytes.len() / 40).max(1);
        for cut in (0..bytes.len()).step_by(step) {
            let mut changed = bytes[..cut].to_vec();
            if let Some(b) = changed.last_mut() {
                *b = b.wrapping_add(17);
            }
            std::fs::write(&p, &changed).unwrap();
            let result = e.call(
                &Context::user(Via::Cli),
                op,
                json!({ "project": "ACM", "path": path(&p), "dry_run": true }),
            );
            if let Err(err) = result {
                assert!(!err.message.is_empty(), "{op} at {cut}");
            }
            seen += 1;
        }
    }
    assert!(seen > 100);
    assert!(search(&e, "project:ACM").is_empty());
}
