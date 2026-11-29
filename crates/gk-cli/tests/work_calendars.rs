// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Working-day calendars and automatic scheduling from the command line: a
//! changed due date moves the tasks after it on working days, holidays are
//! added and imported from a local file, and Reschedule all previews before
//! it moves anything.

#![allow(clippy::unwrap_used)]

mod common;

use common::Workspace;

fn dates(ws: &Workspace, key: &str) -> (String, String) {
    let t = ws.json(&["task", "show", key]);
    let t = &t["items"][0];
    (
        t["start_date"].as_str().unwrap_or("").to_owned(),
        t["due_date"].as_str().unwrap_or("").to_owned(),
    )
}

/// GK schedules automatically: Design (14 to 18 December 2026) blocks
/// Build (21 and 22 December), and Christmas is a holiday.
fn plan() -> Workspace {
    let ws = Workspace::new();
    ws.ok(&["project", "create", "--name", "Glyphkeel", "--key", "GK"]);
    ws.ok(&[
        "-q",
        "project",
        "edit",
        "GK",
        "--schedule-automatically",
        "true",
    ]);
    ws.ok(&[
        "-q",
        "holiday",
        "add",
        "--day",
        "2026-12-25",
        "--name",
        "Christmas",
    ]);
    for (title, start, due) in [
        ("Design", "2026-12-14", "2026-12-18"),
        ("Build", "2026-12-21", "2026-12-22"),
    ] {
        ws.ok(&[
            "-q",
            "task",
            "create",
            "--project",
            "GK",
            "--title",
            title,
            "--start-date",
            start,
            "--due-date",
            due,
        ]);
    }
    ws.ok(&[
        "-q", "task", "link", "GK-1", "--kind", "blocks", "--other", "GK-2",
    ]);
    ws
}

#[test]
fn a_new_due_date_moves_the_dependents_on_working_days() {
    let ws = plan();
    let change = ws.json(&["task", "edit", "GK-1", "--due-date", "2026-12-23"]);
    assert_eq!(change["moved"][0]["key"], "GK-2", "{change}");
    // Thursday 24, then Monday 28 after Christmas and the weekend.
    assert_eq!(
        dates(&ws, "GK-2"),
        ("2026-12-24".to_owned(), "2026-12-28".to_owned())
    );
    let feed = ws.json(&["activity", "--task", "GK-2"]);
    assert_eq!(feed["items"][0]["moved_by_scheduling"], true, "{feed}");
    let group = change["group"].as_str().unwrap().to_owned();
    ws.ok(&["-q", "revert", &group]);
    assert_eq!(
        dates(&ws, "GK-2"),
        ("2026-12-21".to_owned(), "2026-12-22".to_owned())
    );

    // A pinned task refuses the move.
    ws.ok(&["-q", "task", "edit", "GK-2", "--pinned", "true"]);
    let refused = ws.fails(3, &["task", "edit", "GK-1", "--due-date", "2026-12-23"]);
    assert!(refused.contains("GK-2"), "{refused}");
}

#[test]
fn holidays_and_reschedule_all() {
    let ws = plan();
    let ics = ws.home().join("days.ics");
    std::fs::write(
        &ics,
        "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nDTSTART;VALUE=DATE:20261231\r\nSUMMARY:Year end\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n",
    )
    .unwrap();
    let imported = ws.json(&[
        "holiday",
        "import",
        "--project",
        "GK",
        "--path",
        ics.to_str().unwrap(),
    ]);
    assert_eq!(imported["holidays"][0]["day"], "2026-12-31");
    let cal = ws.json(&["workdays", "--project", "GK"]);
    assert_eq!(cal["holidays"].as_array().unwrap().len(), 2, "{cal}");
    assert_eq!(cal["schedule_automatically"], true);

    // Build starts too early after the switch is off and Design moves.
    ws.ok(&[
        "-q",
        "project",
        "edit",
        "GK",
        "--schedule-automatically",
        "false",
    ]);
    ws.ok(&["-q", "task", "edit", "GK-1", "--due-date", "2026-12-23"]);
    let preview = ws.json(&["reschedule", "GK", "--dry-run"]);
    assert_eq!(preview["moved"][0]["start_date"], "2026-12-24", "{preview}");
    assert_eq!(
        dates(&ws, "GK-2"),
        ("2026-12-21".to_owned(), "2026-12-22".to_owned())
    );
    ws.ok(&["-q", "reschedule", "GK"]);
    assert_eq!(
        dates(&ws, "GK-2"),
        ("2026-12-24".to_owned(), "2026-12-28".to_owned())
    );
}
