// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Working-day calendars and automatic scheduling over a real workspace:
//! a chain of dependent tasks moving by working days over a weekend and a
//! holiday, one Undo taking it all back, tasks scheduled by hand refusing
//! a move, a Sunday-to-Thursday week, holidays imported from an iCalendar
//! file, Reschedule all, the critical path on the calendar, and the
//! schedule of several projects on one timeline.

#![allow(clippy::unwrap_used)]

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::Instant;

use gk_api::ErrorCode;
use gk_api::ops::common::Via;
use gk_engine::{Context, Engine, EngineConfig, Role};
use gk_store::WorkspaceLayout;
use serde_json::{Value, json};
use tempfile::TempDir;

/// Monday 23 November 2026, 10:00 UTC.
const NOW: i64 = 1_795_428_000_000;

fn open(dir: &Path, name: &str) -> Engine {
    let mut config = EngineConfig::new(Role::App);
    let clock = Arc::new(AtomicI64::new(NOW));
    config.clock = Arc::new(move || clock.fetch_add(1000, Ordering::SeqCst));
    config.time_zone = Some("UTC".to_owned());
    Engine::open(&WorkspaceLayout::new(dir.join(name)), config).unwrap()
}

fn call(e: &Engine, op: &str, input: Value) -> Value {
    e.call(&Context::user(Via::App), op, input)
        .unwrap_or_else(|err| panic!("{op}: {err:?}"))
}

fn fail(e: &Engine, op: &str, input: Value) -> gk_api::OpError {
    e.call(&Context::user(Via::App), op, input).expect_err(op)
}

fn task(e: &Engine, project: &str, title: &str, start: &str, due: &str) -> String {
    call(
        e,
        "task.create",
        json!({ "project": project, "title": title, "start_date": start, "due_date": due }),
    )["task"]["key"]
        .as_str()
        .unwrap()
        .to_owned()
}

fn blocks(e: &Engine, from: &str, to: &str, lag: i64) {
    let mut input = json!({ "key": from, "kind": "blocks", "other": to });
    if lag > 0 {
        input["lag_days"] = json!(lag);
    }
    call(e, "relation.add", input);
}

fn dates(e: &Engine, key: &str) -> (String, String) {
    let t = &call(e, "task.get", json!({ "keys": [key] }))["items"][0];
    (
        t["start_date"].as_str().unwrap_or("").to_owned(),
        t["due_date"].as_str().unwrap_or("").to_owned(),
    )
}

fn span(start: &str, due: &str) -> (String, String) {
    (start.to_owned(), due.to_owned())
}

/// Project TM scheduling automatically, Christmas (Friday 25 December
/// 2026) a workspace holiday, and A → B (lag one working day) → C.
fn chain(e: &Engine) -> [String; 3] {
    call(e, "project.create", json!({ "name": "Plan", "key": "TM" }));
    call(
        e,
        "project.update",
        json!({ "project": "TM", "schedule_automatically": true }),
    );
    call(
        e,
        "holiday.add",
        json!({ "day": "2026-12-25", "name": "Christmas" }),
    );
    let a = task(e, "TM", "A", "2026-12-14", "2026-12-18");
    let b = task(e, "TM", "B", "2026-12-22", "2026-12-23");
    let c = task(e, "TM", "C", "2026-12-24", "2026-12-24");
    blocks(e, &a, &b, 1);
    blocks(e, &b, &c, 0);
    [a, b, c]
}

#[test]
fn a_chain_moves_by_working_days_over_the_weekend_and_a_holiday_and_one_undo_restores_it() {
    let dir = TempDir::new().unwrap();
    let e = open(dir.path(), "W");
    let [a, b, c] = chain(&e);

    // A now ends on Tuesday 22 instead of Friday 18.
    let change = call(
        &e,
        "task.update",
        json!({ "key": a, "start_date": "2026-12-16", "due_date": "2026-12-22" }),
    );
    // B begins one working day after: Thursday 24; two working days long,
    // it ends on Monday 28 over Christmas and the weekend. C follows on
    // Tuesday 29.
    assert_eq!(dates(&e, &b), span("2026-12-24", "2026-12-28"));
    assert_eq!(dates(&e, &c), span("2026-12-29", "2026-12-29"));
    let moved: Vec<&str> = change["moved"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["key"].as_str().unwrap())
        .collect();
    assert_eq!(moved, [b.as_str(), c.as_str()]);

    // The moves are in A's change, as the person, marked as scheduling's.
    let group = change["group"].as_str().unwrap().to_owned();
    let feed = call(&e, "history.feed", json!({ "group": group }));
    let items = feed["items"].as_array().unwrap();
    assert_eq!(items.len(), 3, "{feed}");
    for item in items {
        assert_eq!(item["actor"]["kind"], "user");
        let moved = item.get("moved_by_scheduling").is_some();
        assert_eq!(moved, item["task"]["key"] != a.as_str(), "{item}");
    }

    // One Undo takes all three back.
    call(&e, "history.undo", json!({}));
    assert_eq!(dates(&e, &a), span("2026-12-14", "2026-12-18"));
    assert_eq!(dates(&e, &b), span("2026-12-22", "2026-12-23"));
    assert_eq!(dates(&e, &c), span("2026-12-24", "2026-12-24"));
    // And Redo brings them again.
    call(&e, "history.redo", json!({}));
    assert_eq!(dates(&e, &c), span("2026-12-29", "2026-12-29"));
}

#[test]
fn a_date_an_automation_rule_sets_moves_the_dependents_too() {
    let dir = TempDir::new().unwrap();
    let e = open(dir.path(), "W");
    let [a, b, c] = chain(&e);
    call(
        &e,
        "automation.create",
        json!({
            "project": "TM",
            "name": "Started late",
            "trigger": { "on": "moved_to_status", "status": "In progress" },
            "actions": [{ "kind": "set_fields", "fields": { "due_date": "2026-12-22" } }],
        }),
    );
    call(
        &e,
        "task.move",
        json!({ "key": a, "status": "In progress" }),
    );
    assert_eq!(dates(&e, &a).1, "2026-12-22");
    assert_eq!(dates(&e, &b), span("2026-12-24", "2026-12-28"));
    assert_eq!(dates(&e, &c), span("2026-12-29", "2026-12-29"));
}

#[test]
fn a_pinned_task_refuses_the_whole_change_and_closed_tasks_stay() {
    let dir = TempDir::new().unwrap();
    let e = open(dir.path(), "W");
    let [a, b, c] = chain(&e);
    let pinned = call(&e, "task.update", json!({ "key": c, "pinned": true }));
    assert_eq!(pinned["task"]["pinned"], true);
    let err = fail(
        &e,
        "task.update",
        json!({ "key": a, "due_date": "2026-12-22" }),
    );
    assert_eq!(err.code, ErrorCode::Conflict, "{err:?}");
    assert!(err.message.contains(&c), "{}", err.message);
    assert!(err.message.contains("2026-12-29"), "{}", err.message);
    assert_eq!(dates(&e, &a), span("2026-12-14", "2026-12-18"));
    assert_eq!(dates(&e, &b), span("2026-12-22", "2026-12-23"));

    // Unpinned, it moves; a closed task stays and the rest follow its
    // dates.
    call(&e, "task.update", json!({ "key": c, "pinned": false }));
    call(&e, "task.move", json!({ "key": b, "status": "Done" }));
    call(
        &e,
        "task.update",
        json!({ "key": a, "due_date": "2026-12-22" }),
    );
    assert_eq!(dates(&e, &b), span("2026-12-22", "2026-12-23"));
    assert_eq!(dates(&e, &c), span("2026-12-24", "2026-12-24"));
}

#[test]
fn without_the_setting_nothing_moves_and_the_switch_can_be_undone() {
    let dir = TempDir::new().unwrap();
    let e = open(dir.path(), "W");
    let [a, b, _] = chain(&e);
    call(
        &e,
        "project.update",
        json!({ "project": "TM", "schedule_automatically": false }),
    );
    call(
        &e,
        "task.update",
        json!({ "key": a, "due_date": "2026-12-22" }),
    );
    assert_eq!(dates(&e, &b), span("2026-12-22", "2026-12-23"));
    call(&e, "history.undo", json!({}));
    call(&e, "history.undo", json!({}));
    let p = call(&e, "project.get", json!({ "project": "TM" }));
    assert_eq!(p["schedule_automatically"], true, "{p}");
}

#[test]
fn a_sunday_to_thursday_week_of_the_project_s_own() {
    let dir = TempDir::new().unwrap();
    let e = open(dir.path(), "W");
    call(&e, "project.create", json!({ "name": "Gulf", "key": "ZZ" }));
    call(
        &e,
        "project.update",
        json!({ "project": "ZZ", "schedule_automatically": true,
                "work_days": ["thu", "sun", "mon", "tue", "wed"] }),
    );
    let cal = call(&e, "workdays.get", json!({ "project": "ZZ" }));
    assert_eq!(cal["work_days"], json!(["mon", "tue", "wed", "thu", "sun"]));
    assert_eq!(cal["own_work_days"], true);
    assert_eq!(cal["schedule_automatically"], true);
    // The workspace keeps Monday to Friday.
    let ws = call(&e, "workdays.get", json!({}));
    assert_eq!(ws["work_days"], json!(["mon", "tue", "wed", "thu", "fri"]));

    // Tuesday 24 to Wednesday 25 November, then B for two working days.
    let a = task(&e, "ZZ", "A", "2026-11-24", "2026-11-25");
    let b = task(&e, "ZZ", "B", "2026-11-26", "2026-11-29");
    blocks(&e, &a, &b, 0);
    call(
        &e,
        "task.update",
        json!({ "key": a, "due_date": "2026-11-26" }),
    );
    // A now ends on Thursday 26. Friday and Saturday are off: B begins on
    // Sunday 29 and ends Monday 30.
    assert_eq!(dates(&e, &b), span("2026-11-29", "2026-11-30"));

    // The critical path counts the same week.
    let s = call(&e, "schedule.get", json!({ "project": "ZZ" }));
    assert_eq!(s["critical_path"]["finish"], "2026-11-30", "{s}");
    assert_eq!(
        s["calendar"]["work_days"],
        json!(["mon", "tue", "wed", "thu", "sun"])
    );
    let none = fail(
        &e,
        "project.update",
        json!({ "project": "ZZ", "work_days": [] }),
    );
    assert_eq!(none.code, ErrorCode::Invalid);
    call(
        &e,
        "project.update",
        json!({ "project": "ZZ", "clear": ["work_days"] }),
    );
    let cal = call(&e, "workdays.get", json!({ "project": "ZZ" }));
    assert!(cal.get("own_work_days").is_none());

    // The workspace's week is a setting too.
    call(
        &e,
        "settings.update",
        json!({ "work_days": ["sun", "mon", "tue", "wed", "thu"] }),
    );
    let ws = call(&e, "workdays.get", json!({}));
    assert_eq!(ws["work_days"], json!(["mon", "tue", "wed", "thu", "sun"]));
}

#[test]
fn holidays_come_from_a_local_ics_file_and_undo() {
    let dir = TempDir::new().unwrap();
    let e = open(dir.path(), "W");
    call(&e, "project.create", json!({ "name": "Plan", "key": "TM" }));
    call(
        &e,
        "holiday.add",
        json!({ "day": "2026-12-25", "name": "Christmas" }),
    );
    let ics = dir.path().join("holidays.ics");
    std::fs::write(
        &ics,
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Example//Holidays//EN\r\n\
BEGIN:VEVENT\r\nUID:a\r\nDTSTART;VALUE=DATE:20261224\r\nDTEND;VALUE=DATE:20261227\r\n\
SUMMARY:Christmas holidays\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:b\r\nDTSTART;VALUE=DATE:20270101\r\nSUMMARY:New Year's Day\r\nEND:VEVENT\r\n\
END:VCALENDAR\r\n",
    )
    .unwrap();
    let path = ics.to_string_lossy().into_owned();
    let tried = call(
        &e,
        "holiday.import",
        json!({ "path": path, "dry_run": true }),
    );
    let days: Vec<&str> = tried["holidays"]
        .as_array()
        .unwrap()
        .iter()
        .map(|h| h["day"].as_str().unwrap())
        .collect();
    assert_eq!(days, ["2026-12-24", "2026-12-26", "2027-01-01"]);
    assert_eq!(tried["skipped"], 1);
    assert_eq!(
        call(&e, "workdays.get", json!({}))["holidays"]
            .as_array()
            .unwrap()
            .len(),
        1
    );

    let done = call(&e, "holiday.import", json!({ "path": path }));
    assert_eq!(done["holidays"].as_array().unwrap().len(), 3);
    let cal = call(&e, "workdays.get", json!({ "from": "2026-12-26" }));
    assert_eq!(cal["holidays"][0]["name"], "Christmas holidays");
    assert_eq!(cal["holidays"].as_array().unwrap().len(), 2);
    call(&e, "history.undo", json!({}));
    assert_eq!(
        call(&e, "workdays.get", json!({}))["holidays"]
            .as_array()
            .unwrap()
            .len(),
        1
    );

    // A project's own holiday adds to the workspace's for it alone.
    call(
        &e,
        "holiday.add",
        json!({ "project": "TM", "day": "2026-12-28", "name": "Office closed" }),
    );
    let tm = call(&e, "workdays.get", json!({ "project": "TM" }));
    assert_eq!(tm["holidays"].as_array().unwrap().len(), 2);
    assert_eq!(tm["holidays"][1]["project"], "TM");
    let taken = fail(
        &e,
        "holiday.add",
        json!({ "project": "TM", "day": "2026-12-28" }),
    );
    assert_eq!(taken.code, ErrorCode::Conflict);
    call(
        &e,
        "holiday.delete",
        json!({ "project": "TM", "holiday": "2026-12-28" }),
    );
    assert_eq!(
        call(&e, "workdays.get", json!({ "project": "TM" }))["holidays"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    call(&e, "history.undo", json!({}));
    assert_eq!(
        call(&e, "workdays.get", json!({ "project": "TM" }))["holidays"]
            .as_array()
            .unwrap()
            .len(),
        2
    );

    // A file without events, or none at all, is refused.
    std::fs::write(&ics, "BEGIN:VCALENDAR\r\nEND:VCALENDAR\r\n").unwrap();
    assert_eq!(
        fail(&e, "holiday.import", json!({ "path": path })).code,
        ErrorCode::Invalid
    );
    let missing = dir.path().join("none.ics").to_string_lossy().into_owned();
    assert_eq!(
        fail(&e, "holiday.import", json!({ "path": missing })).code,
        ErrorCode::Invalid
    );
}

#[test]
fn reschedule_all_previews_then_moves_later_or_also_earlier() {
    let dir = TempDir::new().unwrap();
    let e = open(dir.path(), "W");
    call(&e, "project.create", json!({ "name": "Plan", "key": "TM" }));
    let a = task(&e, "TM", "A", "2026-11-23", "2026-11-27");
    // B begins too early, C long after.
    let b = task(&e, "TM", "B", "2026-11-25", "2026-11-26");
    let c = task(&e, "TM", "C", "2026-12-14", "2026-12-14");
    blocks(&e, &a, &b, 0);
    blocks(&e, &b, &c, 0);
    let preview = call(
        &e,
        "schedule.reschedule",
        json!({ "project": "TM", "dry_run": true }),
    );
    assert_eq!(preview["dry_run"], true);
    assert_eq!(preview["moved"][0]["key"], b.as_str());
    assert_eq!(preview["moved"][0]["start_date"], "2026-11-30");
    assert_eq!(preview["moved"][0]["due_date"], "2026-12-01");
    assert_eq!(preview["moved"].as_array().unwrap().len(), 1);
    assert_eq!(dates(&e, &b), span("2026-11-25", "2026-11-26"));

    let done = call(
        &e,
        "schedule.reschedule",
        json!({ "project": "TM", "earlier": true }),
    );
    assert_eq!(dates(&e, &b), span("2026-11-30", "2026-12-01"));
    // C is pulled to the day after B.
    assert_eq!(dates(&e, &c), span("2026-12-02", "2026-12-02"));
    assert_eq!(done["moved"][1]["days"], -12);
    call(&e, "history.undo", json!({}));
    assert_eq!(dates(&e, &c), span("2026-12-14", "2026-12-14"));
}

#[test]
fn the_critical_path_counts_holidays() {
    let dir = TempDir::new().unwrap();
    let e = open(dir.path(), "W");
    call(&e, "project.create", json!({ "name": "Plan", "key": "TM" }));
    let a = call(
        &e,
        "task.create",
        json!({ "project": "TM", "title": "A", "start_date": "2026-12-21", "estimate": "1d" }),
    )["task"]["key"]
        .as_str()
        .unwrap()
        .to_owned();
    let b = call(
        &e,
        "task.create",
        json!({ "project": "TM", "title": "B", "estimate": "4d" }),
    )["task"]["key"]
        .as_str()
        .unwrap()
        .to_owned();
    blocks(&e, &a, &b, 0);
    let before = call(&e, "schedule.get", json!({ "project": "TM" }));
    // B: 22, 23, 24, 25 December.
    assert_eq!(before["critical_path"]["finish"], "2026-12-25");
    call(&e, "holiday.add", json!({ "day": "2026-12-25" }));
    let after = call(&e, "schedule.get", json!({ "project": "TM" }));
    assert_eq!(after["critical_path"]["finish"], "2026-12-28");
    assert_eq!(after["calendar"]["holidays"][0]["day"], "2026-12-25");
}

#[test]
fn the_schedule_of_several_projects_has_both_with_links_between_them() {
    let dir = TempDir::new().unwrap();
    let e = open(dir.path(), "W");
    call(
        &e,
        "project.create",
        json!({ "name": "Apps", "key": "AA", "hue": "green" }),
    );
    call(
        &e,
        "project.create",
        json!({ "name": "Backend", "key": "BB", "hue": "orange" }),
    );
    call(&e, "project.create", json!({ "name": "Else", "key": "CC" }));
    let x = task(&e, "AA", "Screen", "2026-12-07", "2026-12-11");
    let y = task(&e, "BB", "API", "2026-11-30", "2026-12-04");
    task(&e, "CC", "Other", "2026-11-30", "2026-12-04");
    blocks(&e, &y, &x, 0);

    let s = call(&e, "schedule.get", json!({ "projects": ["BB", "AA"] }));
    let projects: Vec<&str> = s["projects"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["key"].as_str().unwrap())
        .collect();
    assert_eq!(projects, ["BB", "AA"]);
    assert_eq!(s["projects"][1]["hue"], "green");
    let rows: Vec<&str> = s["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["key"].as_str().unwrap())
        .collect();
    assert_eq!(rows, [y.as_str(), x.as_str()]);
    assert_eq!(s["dependencies"][0]["from"], y.as_str());
    assert_eq!(s["dependencies"][0]["to"], x.as_str());

    // A folder's projects, and an agent limited to one of them.
    call(&e, "folder.create", json!({ "name": "Clients" }));
    for p in ["AA", "BB"] {
        call(
            &e,
            "folder.move",
            json!({ "project": p, "folder": "Clients" }),
        );
    }
    let s = call(&e, "schedule.get", json!({ "folder": "Clients" }));
    assert_eq!(s["projects"].as_array().unwrap().len(), 2);
    let mut ctx = Context::user(Via::Mcp);
    ctx.project_scope = Some("AA".to_owned());
    let limited = e
        .call(&ctx, "schedule.get", json!({ "folder": "Clients" }))
        .unwrap();
    let keys: Vec<&str> = limited["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["key"].as_str().unwrap())
        .collect();
    assert_eq!(keys, [x.as_str()]);
    assert!(limited["dependencies"].as_array().unwrap().is_empty());
    let refused = e
        .call(&ctx, "schedule.get", json!({ "projects": ["AA", "BB"] }))
        .expect_err("outside the limit");
    assert_eq!(refused.code, ErrorCode::NotFound);

    // Saved as a view of the workspace's chart.
    let view = call(
        &e,
        "view.create",
        json!({ "name": "Clients plan", "kind": "gantt", "query": "is:open",
                "projects": ["AA", "BB"] }),
    );
    assert_eq!(view["view"]["projects"], json!(["AA", "BB"]));
    let folder_view = call(
        &e,
        "view.create",
        json!({ "name": "Clients folder", "kind": "gantt", "query": "", "folder": "Clients" }),
    );
    assert_eq!(folder_view["view"]["folder"], "Clients");
    let refused = fail(
        &e,
        "view.create",
        json!({ "name": "Wrong", "kind": "gantt", "query": "", "project": "AA",
                "projects": ["BB"] }),
    );
    assert_eq!(refused.code, ErrorCode::Invalid);
}

#[test]
fn archives_carry_the_setting_the_week_pinned_tasks_and_project_holidays() {
    let dir = TempDir::new().unwrap();
    let a = open(dir.path(), "A");
    let [_, _, c] = chain(&a);
    call(
        &a,
        "project.update",
        json!({ "project": "TM", "work_days": ["sun", "mon", "tue", "wed", "thu"] }),
    );
    call(&a, "task.update", json!({ "key": c, "pinned": true }));
    call(
        &a,
        "holiday.add",
        json!({ "project": "TM", "day": "2026-12-31", "name": "Closed" }),
    );
    let zip = dir.path().join("all.zip");
    call(
        &a,
        "transfer.export",
        json!({ "path": zip.to_string_lossy() }),
    );
    let b = open(dir.path(), "B");
    call(
        &b,
        "transfer.import",
        json!({ "path": zip.to_string_lossy() }),
    );
    let cal = call(&b, "workdays.get", json!({ "project": "TM" }));
    assert_eq!(cal["schedule_automatically"], true);
    assert_eq!(cal["work_days"], json!(["mon", "tue", "wed", "thu", "sun"]));
    let own: Vec<&Value> = cal["holidays"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|h| h["project"] == "TM")
        .collect();
    assert_eq!(own.len(), 1);
    assert_eq!(own[0]["name"], "Closed");
    let t = call(&b, "task.get", json!({ "keys": [c] }));
    assert_eq!(t["items"][0]["pinned"], true);
}

/// Data set L with automatic scheduling: a change that moves dependents,
/// Reschedule all and the schedule of every project stay quick. Run with
/// `cargo test -p gk-engine --release --test work_calendars -- --ignored`.
#[test]
#[ignore = "a timing run on the large data set"]
fn data_set_l_schedules_automatically_in_reasonable_time() {
    let dir = TempDir::new().unwrap();
    let out = dir.path().join("seed-L");
    gk_seed::generate(gk_seed::DataSet::Large, 1)
        .unwrap()
        .write_to(&out)
        .unwrap();
    let e = open(dir.path(), "L");
    call(
        &e,
        "transfer.import",
        json!({ "path": out.to_string_lossy() }),
    );
    call(
        &e,
        "project.update",
        json!({ "project": "BULK", "schedule_automatically": true }),
    );
    for d in 0..50 {
        let day = format!("2027-01-{:02}", 1 + d % 28);
        let _ = e.call(
            &Context::user(Via::App),
            "holiday.add",
            json!({ "day": day, "project": if d < 28 { None } else { Some("BULK") } }),
        );
    }
    // A chain of 200 dated tasks among BULK's, and four more projects of
    // 100 tasks.
    let chain: Vec<String> = (0..200)
        .map(|i| {
            let day = gk_core::Day::new(2026, 12, 1)
                .unwrap()
                .add_days(i * 3)
                .unwrap();
            task(
                &e,
                "BULK",
                &format!("Step {i}"),
                &day.to_string(),
                &day.add_days(1).unwrap().to_string(),
            )
        })
        .collect();
    for pair in chain.windows(2) {
        blocks(&e, &pair[0], &pair[1], 0);
    }
    for p in 0..4 {
        let key = format!("ZQ{p}");
        call(
            &e,
            "project.create",
            json!({ "name": format!("Extra {p}"), "key": key }),
        );
        for i in 0..100 {
            let day = gk_core::Day::new(2026, 12, 1)
                .unwrap()
                .add_days(i % 40)
                .unwrap();
            task(
                &e,
                &key,
                &format!("Work {i}"),
                &day.to_string(),
                &day.add_days(2).unwrap().to_string(),
            );
        }
    }
    let at = Instant::now();
    let preview = call(
        &e,
        "schedule.reschedule",
        json!({ "project": "BULK", "dry_run": true }),
    );
    let reschedule_preview = at.elapsed();
    let at = Instant::now();
    call(&e, "schedule.reschedule", json!({ "project": "BULK" }));
    let reschedule = at.elapsed();
    let first = &chain[0];
    let (_, due) = dates(&e, first);
    let due: gk_core::Day = due.parse().unwrap();
    let at = Instant::now();
    let change = call(
        &e,
        "task.update",
        json!({ "key": first, "due_date": due.add_days(2000).unwrap().to_string() }),
    );
    let update = at.elapsed();
    let projects: Vec<String> = call(&e, "project.list", json!({}))["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["key"].as_str().unwrap().to_owned())
        .collect();
    let at = Instant::now();
    let all = call(&e, "schedule.get", json!({ "projects": projects }));
    let several = at.elapsed();
    let moved = change["moved"].as_array().map_or(0, Vec::len);
    println!(
        "data set L: reschedule preview {reschedule_preview:.2?} ({} would move), reschedule {reschedule:.2?}, update moving {moved} dependents {update:.2?}, schedule of {} projects {several:.2?} ({} rows)",
        preview["moved"].as_array().unwrap().len(),
        projects.len(),
        all["tasks"].as_array().unwrap().len(),
    );
    assert_eq!(moved, 199, "every task after it in the chain moves");
    assert!(reschedule.as_millis() < 1000, "{reschedule:?}");
    assert!(update.as_millis() < 500, "{update:?}");
    assert!(reschedule.as_millis() < 500, "{reschedule:?}");
    assert!(several.as_millis() < 2000, "{several:?}");
}
