// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! The workload per week over a real workspace, with the clock fixed on a
//! Monday: work spread over working days only, logged time taken off,
//! capacity from the settings, unscheduled and overdue work apart, weeks
//! over capacity, groups, and the dashboard widget that shows this week.
//! Every expected number is worked out by hand in the comments.

#![allow(clippy::unwrap_used)]

use std::sync::Arc;
use std::time::Instant;

use gk_api::ErrorCode;
use gk_api::ops::common::Via;
use gk_engine::{Context, Engine, EngineConfig, Role};
use gk_store::WorkspaceLayout;
use serde_json::{Value, json};
use tempfile::TempDir;

/// Monday 23 November 2026, 10:00 UTC.
const NOW: i64 = 1_795_428_000_000;

struct Ws {
    _dir: TempDir,
    e: Engine,
}

fn open(dir: &std::path::Path, name: &str) -> Engine {
    let mut config = EngineConfig::new(Role::App);
    config.clock = Arc::new(|| NOW);
    config.time_zone = Some("UTC".to_owned());
    Engine::open(&WorkspaceLayout::new(dir.join(name)), config).unwrap()
}

impl Ws {
    fn new() -> Self {
        let dir = TempDir::new().unwrap();
        let e = open(dir.path(), "W");
        let ws = Self { _dir: dir, e };
        ws.call("project.create", json!({ "name": "Team", "key": "TM" }));
        ws.call("project.create", json!({ "name": "Other", "key": "ZZ" }));
        ws
    }

    fn call(&self, op: &str, input: Value) -> Value {
        self.e
            .call(&Context::user(Via::App), op, input)
            .unwrap_or_else(|err| panic!("{op}: {err:?}"))
    }

    fn code(&self, op: &str, input: Value) -> ErrorCode {
        self.e
            .call(&Context::user(Via::App), op, input)
            .expect_err(op)
            .code
    }

    fn task(&self, project: &str, title: &str, extra: Value) -> String {
        let mut input = json!({ "project": project, "title": title });
        for (k, v) in extra.as_object().unwrap() {
            input[k] = v.clone();
        }
        self.call("task.create", input)["task"]["key"]
            .as_str()
            .unwrap()
            .to_owned()
    }

    fn workload(&self, input: Value) -> Value {
        self.call("report.workload", input)
    }
}

fn week<'a>(report: &'a Value, start: &str) -> &'a Value {
    report["weeks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|w| w["start"] == start)
        .unwrap_or_else(|| panic!("no week {start}: {report:#}"))
}

fn hours_of(week: &Value, key: &str) -> Option<f64> {
    week["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["key"] == key)
        .map(|t| t["hours"].as_f64().unwrap())
}

#[test]
fn work_is_spread_over_working_days_and_logged_time_comes_off() {
    let ws = Ws::new();
    // Friday 27 to Monday 30 November: two working days, 8 h on each.
    let a = ws.task(
        "TM",
        "Across the weekend",
        json!({ "start_date": "2026-11-27", "due_date": "2026-11-30", "estimate": "16h" }),
    );
    let r = ws.workload(json!({ "weeks": 2 }));
    assert_eq!(r["from"], "2026-11-23");
    assert_eq!(r["to"], "2026-12-06");
    assert_eq!(hours_of(week(&r, "2026-11-23"), &a), Some(8.0));
    assert_eq!(hours_of(week(&r, "2026-11-30"), &a), Some(8.0));
    assert_eq!(week(&r, "2026-11-23")["planned_hours"], 8.0);
    assert_eq!(r["planned_hours"], 16.0);

    // 4 h logged: 12 h remain, 6 h on each day.
    ws.call("time.log", json!({ "key": a, "duration": "4h" }));
    let r = ws.workload(json!({ "weeks": 2 }));
    let first = week(&r, "2026-11-23");
    assert_eq!(hours_of(first, &a), Some(6.0));
    assert_eq!(first["tasks"][0]["remaining_hours"], 12.0);
    assert_eq!(hours_of(week(&r, "2026-11-30"), &a), Some(6.0));

    // More logged than estimated: nothing remains, nothing is planned.
    ws.call("time.log", json!({ "key": a, "duration": "13h" }));
    let r = ws.workload(json!({ "weeks": 2 }));
    assert_eq!(r["planned_hours"], 0.0);
    assert_eq!(week(&r, "2026-11-23")["task_count"], 0);
}

#[test]
fn a_due_date_alone_fills_the_days_before_it_and_the_past_is_skipped() {
    let ws = Ws::new();
    // 20 h due Tuesday 1 December: Tuesday 8, Monday 8, Friday 27 the last 4.
    let due = ws.task(
        "TM",
        "Due only",
        json!({ "due_date": "2026-12-01", "estimate": "20h" }),
    );
    // Started two weeks ago, due Wednesday: its 6 h go on Monday to
    // Wednesday from today, 2 h each, none on the days already past.
    let late = ws.task(
        "TM",
        "Started earlier",
        json!({ "start_date": "2026-11-09", "due_date": "2026-11-25", "estimate": "6h" }),
    );
    // Only a start, today: 10 h fill Monday (8) and Tuesday (2).
    let started = ws.task(
        "TM",
        "Start only",
        json!({ "start_date": "2026-11-23", "estimate": "10h" }),
    );
    let r = ws.workload(json!({ "weeks": 2 }));
    let this = week(&r, "2026-11-23");
    let next = week(&r, "2026-11-30");
    assert_eq!(hours_of(this, &due), Some(4.0));
    assert_eq!(hours_of(next, &due), Some(16.0));
    assert_eq!(hours_of(this, &late), Some(6.0));
    assert_eq!(hours_of(this, &started), Some(10.0));
    // 4 + 6 + 10.
    assert_eq!(this["planned_hours"], 20.0);
    // The most hours first.
    assert_eq!(this["tasks"][0]["key"], started);
}

#[test]
fn capacity_follows_the_hours_per_day_and_days_per_week_settings() {
    let ws = Ws::new();
    let r = ws.workload(json!({ "weeks": 2 }));
    // From today, Monday: 5 days of 8 h.
    let this = week(&r, "2026-11-23");
    assert_eq!(this["capacity_hours"], 40.0);
    assert_eq!(this["working_days"], 5);
    assert_eq!(r["capacity_hours"], 80.0);
    assert_eq!(r["hours_per_day"], 8);
    assert_eq!(r["days_per_week"], 5);

    ws.call(
        "settings.update",
        json!({ "hours_per_day": 6, "days_per_week": 4 }),
    );
    let r = ws.workload(json!({ "weeks": 2 }));
    assert_eq!(week(&r, "2026-11-23")["capacity_hours"], 24.0);
    assert_eq!(week(&r, "2026-11-23")["working_days"], 4);
    // Monday to Thursday are the working days now: Friday 27 is off.
    let t = ws.task(
        "TM",
        "Four-day week",
        json!({ "start_date": "2026-11-26", "due_date": "2026-11-27", "estimate": "12h" }),
    );
    // Thursday is the only working day of the two: all 12 h on it.
    let r = ws.workload(json!({ "weeks": 1 }));
    assert_eq!(hours_of(week(&r, "2026-11-23"), &t), Some(12.0));

    // Weeks from Sunday: the first week holds today and began yesterday.
    ws.call("settings.update", json!({ "week_start": "sunday" }));
    let r = ws.workload(json!({ "weeks": 1 }));
    assert_eq!(r["from"], "2026-11-22");
    assert_eq!(r["to"], "2026-11-28");
    assert_eq!(r["week_start"], "sunday");
    // Monday to Thursday from today: 4 × 6 h.
    assert_eq!(r["weeks"][0]["capacity_hours"], 24.0);
}

#[test]
fn a_past_week_has_no_capacity_and_the_current_one_only_what_is_left() {
    let ws = Ws::new();
    let r = ws.workload(json!({ "from": "2026-11-16", "weeks": 2 }));
    assert_eq!(week(&r, "2026-11-16")["capacity_hours"], 0.0);
    assert_eq!(week(&r, "2026-11-23")["capacity_hours"], 40.0);
    // From a day in the week, the week it is in.
    let r = ws.workload(json!({ "from": "2026-11-26", "weeks": 1 }));
    assert_eq!(r["from"], "2026-11-23");
}

#[test]
fn unscheduled_overdue_and_unestimated_tasks_are_listed_apart() {
    let ws = Ws::new();
    let loose = ws.task("TM", "No dates", json!({ "estimate": "3h" }));
    let late = ws.task(
        "TM",
        "Overdue",
        json!({ "due_date": "2026-11-20", "estimate": "2h" }),
    );
    ws.task("TM", "No estimate", json!({ "due_date": "2026-11-25" }));
    // Neither dates nor an estimate: not counted anywhere.
    ws.task("TM", "Nothing", json!({}));
    let r = ws.workload(json!({}));
    assert_eq!(r["weeks"].as_array().unwrap().len(), 6);
    assert_eq!(r["unscheduled"]["count"], 1);
    assert_eq!(r["unscheduled"]["hours"], 3.0);
    assert_eq!(r["unscheduled"]["tasks"][0]["key"], loose);
    assert_eq!(r["overdue"]["count"], 1);
    assert_eq!(r["overdue"]["tasks"][0]["key"], late);
    assert_eq!(r["overdue"]["tasks"][0]["due_date"], "2026-11-20");
    assert_eq!(r["without_estimate"], 1);
    assert_eq!(r["planned_hours"], 0.0);

    // Closed tasks are not open work.
    let project = ws.call("project.get", json!({ "project": "TM" }));
    let done = project["statuses"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["category"] == "done")
        .unwrap()["name"]
        .clone();
    ws.call("task.move", json!({ "key": loose, "status": done }));
    assert_eq!(ws.workload(json!({}))["unscheduled"]["count"], 0);
}

#[test]
fn a_week_over_capacity_is_flagged() {
    let ws = Ws::new();
    // 50 h due Friday 27: 40 h from Monday to Friday, the other 10 h on
    // today as well; the week holds 40 h, so it is 10 h over.
    let big = ws.task(
        "TM",
        "Too much",
        json!({ "due_date": "2026-11-27", "estimate": "50h" }),
    );
    let r = ws.workload(json!({ "weeks": 2 }));
    let this = week(&r, "2026-11-23");
    assert_eq!(hours_of(this, &big), Some(50.0));
    assert_eq!(this["over"], true);
    assert_eq!(this["over_hours"], 10.0);
    assert_eq!(week(&r, "2026-11-30")["over"], false);
    assert_eq!(week(&r, "2026-11-30")["over_hours"], 0.0);
    assert_eq!(r["over_weeks"], 1);
    // Exactly full is not over.
    ws.call("time.log", json!({ "key": big, "duration": "10h" }));
    let r = ws.workload(json!({ "weeks": 1 }));
    assert_eq!(r["weeks"][0]["planned_hours"], 40.0);
    assert_eq!(r["weeks"][0]["over"], false);
}

#[test]
fn groups_split_the_weeks_by_project_or_label() {
    let ws = Ws::new();
    ws.call("label.create", json!({ "project": "TM", "name": "ui" }));
    ws.call("label.create", json!({ "project": "TM", "name": "api" }));
    ws.call("label.create", json!({ "project": "ZZ", "name": "UI" }));
    // Monday only: each task's hours all fall today.
    let one = json!({ "start_date": "2026-11-23", "due_date": "2026-11-23" });
    let mut a = one.clone();
    a["estimate"] = json!("4h");
    a["labels"] = json!(["ui", "api"]);
    ws.task("TM", "Both labels", a);
    let mut b = one.clone();
    b["estimate"] = json!("2h");
    b["labels"] = json!(["UI"]);
    ws.task("ZZ", "Other project", b);
    let mut c = one.clone();
    c["estimate"] = json!("1h");
    ws.task("TM", "No label", c);

    let r = ws.workload(json!({ "weeks": 1, "group_by": "project" }));
    let groups = &r["groups"];
    // TM: 4 + 1; ZZ: 2.
    assert_eq!(groups[0]["key"], "TM");
    assert_eq!(groups[0]["hours"], 5.0);
    assert_eq!(groups[0]["name"], "Team");
    assert_eq!(groups[1]["key"], "ZZ");
    let segs = &r["weeks"][0]["segments"];
    assert_eq!(segs[0], json!({ "key": "TM", "hours": 5.0 }));
    assert_eq!(segs[1], json!({ "key": "ZZ", "hours": 2.0 }));

    // By label: 4 h split 2 + 2; "ui" and "UI" are one label: 2 + 2 = 4;
    // api 2; no label 1. The segments add up to the week.
    let r = ws.workload(json!({ "weeks": 1, "group_by": "label" }));
    let keys: Vec<&str> = r["groups"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| g["key"].as_str().unwrap())
        .collect();
    assert_eq!(keys, ["ui", "api", ""]);
    let hours: Vec<f64> = r["weeks"][0]["segments"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["hours"].as_f64().unwrap())
        .collect();
    assert_eq!(hours, [4.0, 2.0, 1.0]);
    assert_eq!(r["weeks"][0]["planned_hours"], 7.0);

    // Narrowed to a project and a query.
    let r = ws.workload(json!({ "weeks": 1, "project": "ZZ" }));
    assert_eq!(r["planned_hours"], 2.0);
    let r = ws.workload(json!({ "weeks": 1, "query": "label:api" }));
    assert_eq!(r["planned_hours"], 4.0);
    assert!(r["groups"].as_array().unwrap().is_empty());
}

#[test]
fn the_weeks_are_checked_and_the_csv_is_guarded() {
    let ws = Ws::new();
    assert_eq!(
        ws.code("report.workload", json!({ "weeks": 0 })),
        ErrorCode::Invalid
    );
    assert_eq!(
        ws.code("report.workload", json!({ "weeks": 27 })),
        ErrorCode::Invalid
    );
    ws.call("project.create", json!({ "name": "=SUM(A1)", "key": "EQ" }));
    ws.task(
        "EQ",
        "Today",
        json!({ "start_date": "2026-11-23", "due_date": "2026-11-23", "estimate": "90m" }),
    );
    let r = ws.workload(json!({ "weeks": 1, "group_by": "project", "csv": true }));
    let csv = r["csv"].as_str().unwrap();
    assert_eq!(
        csv,
        "week_start,week_end,working_days,capacity_hours,planned_hours,over,tasks,'=SUM(A1)\r\n\
         2026-11-23,2026-11-29,5,40,1.5,false,1,1.5\r\n"
    );
}

#[test]
fn the_widget_shows_this_week_as_the_report_does() {
    let ws = Ws::new();
    ws.task(
        "TM",
        "This week",
        json!({ "start_date": "2026-11-24", "due_date": "2026-11-25", "estimate": "6h" }),
    );
    let d = ws.call(
        "dashboard.create",
        json!({ "name": "Load", "project": "TM", "widgets": [{ "kind": "workload" }] }),
    );
    let id = d["dashboard"]["id"].as_str().unwrap().to_owned();
    let shown = ws.call("dashboard.show", json!({ "dashboard": id }));
    let value = &shown["widgets"][0];
    assert_eq!(value["widget"]["width"], 1);
    let report = ws.workload(json!({ "weeks": 1, "project": "TM" }));
    assert_eq!(value["workload"], report);
    assert_eq!(report["weeks"][0]["planned_hours"], 6.0);
}

/// Data set L: the workload of every open task over 26 weeks.
/// Run with `cargo test -p gk-engine --release --test workload -- --ignored`.
#[test]
#[ignore = "a timing run on the large data set"]
fn data_set_l_works_out_the_workload_quickly() {
    let dir = TempDir::new().unwrap();
    let out = dir.path().join("seed-L");
    gk_seed::generate(gk_seed::DataSet::Large, 1)
        .unwrap()
        .write_to(&out)
        .unwrap();
    let e = open(dir.path(), "L");
    e.call(
        &Context::user(Via::App),
        "transfer.import",
        json!({ "path": out.to_string_lossy() }),
    )
    .unwrap();
    let at = Instant::now();
    let r = e
        .call(
            &Context::user(Via::App),
            "report.workload",
            json!({ "weeks": 26, "group_by": "label" }),
        )
        .unwrap();
    let took = at.elapsed();
    println!(
        "data set L: workload over 26 weeks {took:.2?}; {} h planned, {} unscheduled",
        r["planned_hours"], r["unscheduled"]["count"]
    );
    assert!(took.as_millis() < 500, "{took:?}");
}

#[test]
fn a_chart_can_ask_for_its_own_weeks() {
    let ws = Ws::new();
    let r = ws.workload(json!({ "weeks": 1, "week_start": "saturday" }));
    // Saturday 21 to Friday 27; Monday to Friday from today: 40 h.
    assert_eq!(r["from"], "2026-11-21");
    assert_eq!(r["to"], "2026-11-27");
    assert_eq!(r["week_start"], "saturday");
    assert_eq!(r["weeks"][0]["capacity_hours"], 40.0);
}

#[test]
fn a_parent_with_estimated_subtasks_counts_only_through_them() {
    let ws = Ws::new();
    let today = json!({ "start_date": "2026-11-23", "due_date": "2026-11-23" });
    let with = |extra: Value| {
        let mut v = today.clone();
        for (k, x) in extra.as_object().unwrap() {
            v[k] = x.clone();
        }
        v
    };
    // P: 10 h of its own, 2 h logged; one subtask of 3 h, one without an
    // estimate. Only the 3 h count: P's 8 h left would count the work twice.
    let p = ws.task("TM", "Parent", with(json!({ "estimate": "10h" })));
    ws.call("time.log", json!({ "key": p, "duration": "2h" }));
    let a = ws.task(
        "TM",
        "Sized",
        with(json!({ "estimate": "3h", "parent": p })),
    );
    ws.task("TM", "Unsized", with(json!({ "parent": p })));
    // Q: 4 h of its own; its subtask has no estimate, so Q counts as now.
    let q = ws.task("TM", "Other parent", with(json!({ "estimate": "4h" })));
    ws.task("TM", "Under Q", with(json!({ "parent": q })));
    let r = ws.workload(json!({ "weeks": 1 }));
    let w = &r["weeks"][0];
    // 3 + 4.
    assert_eq!(w["planned_hours"], 7.0);
    assert_eq!(hours_of(w, &a), Some(3.0));
    assert_eq!(hours_of(w, &q), Some(4.0));
    assert_eq!(hours_of(w, &p), None);
    // The two subtasks without estimates are dated: counted, not planned.
    assert_eq!(r["without_estimate"], 2);
}
