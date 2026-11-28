// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! A calendar from the command line, printed as iCalendar text ready to
//! save, and the automatic backup run by a timer with `--scheduled`.

#![allow(clippy::unwrap_used)]

mod common;

use common::{Workspace, code, stderr};

#[test]
fn calendar_export_prints_just_the_calendar() {
    let ws = Workspace::new();
    ws.ok(&["project", "create", "--name", "Garden", "--key", "TM"]);
    ws.ok(&[
        "task",
        "create",
        "--project",
        "TM",
        "--title",
        "Mow, then rest",
    ]);
    ws.ok(&["task", "edit", "TM-1", "--due-date", "2026-12-24"]);
    ws.ok(&["task", "create", "--project", "TM", "--title", "Undated"]);
    let text = ws.ok(&["calendar", "export", "--query", "is:open has:due"]);
    assert!(text.starts_with("BEGIN:VCALENDAR\r\n"), "{text}");
    assert!(text.ends_with("END:VCALENDAR\r\n"), "{text}");
    assert!(text.contains("SUMMARY:TM-1 Mow\\, then rest\r\n"), "{text}");
    assert!(text.contains("DTSTART;VALUE=DATE:20261224\r\n"));
    assert!(!text.contains("Undated"));
    let hidden = ws.ok(&["calendar", "export", "--hide-titles"]);
    assert!(hidden.contains("SUMMARY:Task TM-1 due\r\n"), "{hidden}");
    assert!(!hidden.contains("Mow"));
    // With --json, the output as the catalog describes it.
    let json = ws.json(&["calendar", "export", "--json"]);
    assert_eq!(json["events"], 1);
    // A query with a mistake exits 1.
    let out = ws.run(&["calendar", "export", "--query", "status:"]);
    assert_eq!(code(&out), 1, "{}", stderr(&out));
}

#[test]
fn backup_run_scheduled_backs_up_only_when_due() {
    let ws = Workspace::new();
    let first = ws.json(&["backup", "run", "--scheduled"]);
    // The first command already made the day's backup on the side, or
    // this one does: either way one is there, and the next is not due.
    let list = ws.json(&["backup", "list"]);
    let automatic = list["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|b| b["kind"] == "daily")
        .count();
    assert_eq!(automatic, 1, "{first} {list}");
    let again = ws.json(&["backup", "run", "--scheduled"]);
    assert!(again.get("backup").is_none(), "{again}");
    assert!(again["next_backup_at"].is_string(), "{again}");
    // Without --scheduled, one is made now.
    let now = ws.json(&["backup", "run"]);
    assert_eq!(now["backup"]["kind"], "daily", "{now}");
    // The schedule is the person's, in the app.
    let help = ws.ok(&["backup", "--help"]);
    assert!(help.contains("run"), "{help}");
    let commands = help
        .lines()
        .find(|l| l.starts_with("Commands:"))
        .unwrap_or_default();
    assert!(!commands.contains("schedule"), "{help}");
}
