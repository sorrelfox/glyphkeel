// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! `glyphkeel import trello|todoist|github|markdown`: a dry run, the
//! import, and keeping or leaving the other tool's dates.

#![allow(clippy::unwrap_used)]

mod common;

use std::path::Path;

use common::Workspace;

fn fixture(name: &str) -> String {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../gk-engine/tests/import")
        .join(name)
        .to_string_lossy()
        .into_owned()
}

#[test]
fn other_tools_files_are_checked_and_imported() {
    let ws = Workspace::new();
    ws.ok(&["project", "create", "--name", "Garden", "--key", "GDN"]);
    let board = fixture("trello-board.json");
    let check = ws.json(&["import", "trello", &board, "--project", "GDN", "--dry-run"]);
    assert_eq!(check["dry_run"], true);
    assert_eq!(check["counts"]["created"], 19);
    assert_eq!(check["counts"]["skipped"], 1);
    let none = ws.json(&["task", "list", "--query", "project:GDN"]);
    assert_eq!(none["total"], 0, "{none}");
    let text = ws.ok(&["import", "trello", &board, "--project", "GDN"]);
    assert!(!text.is_empty());
    let first = ws.json(&["task", "show", "GDN-1"]);
    assert_eq!(first["items"][0]["title"], "Order seed potatoes");
    assert_eq!(first["items"][0]["created_at"], "2026-10-01T08:00:00.000Z");

    ws.ok(&["project", "create", "--name", "Notes app", "--key", "NOTE"]);
    let issues = fixture("github-issues.json");
    let done = ws.json(&[
        "import",
        "github",
        &issues,
        "--project",
        "NOTE",
        "--keep-dates",
        "false",
    ]);
    assert_eq!(done["counts"]["created"], 30);
    assert_eq!(done["counts"]["dated"], 0);
    let again = ws.json(&["import", "github", &issues, "--project", "NOTE"]);
    assert_eq!(again["counts"]["unchanged"], 30, "{again}");

    let todoist = fixture("todoist/work.csv");
    let work = ws.json(&["import", "todoist", &todoist, "--new-key", "WRK"]);
    assert_eq!(work["new_projects"][0], "WRK");
    assert_eq!(work["counts"]["created"], 4);

    let note = fixture("markdown/outline.md");
    let tree = ws.json(&["import", "markdown", &note, "--project", "WRK", "--dry-run"]);
    assert_eq!(tree["counts"]["subtasks"], 3, "{tree}");
}
