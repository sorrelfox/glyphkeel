// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Imports that keep the other tool's dates: the tasks' own times, their
//! past as history marked as imported, the reports and queries over it,
//! and Undo, which takes the tasks back and leaves the record.

#![allow(clippy::unwrap_used)]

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
const DAY: i64 = 86_400_000;

fn open(dir: &TempDir) -> (Engine, Arc<AtomicI64>) {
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
    (e, clock)
}

fn call(e: &Engine, op: &str, input: Value) -> Value {
    e.call(&Context::user(Via::Cli), op, input)
        .unwrap_or_else(|err| panic!("{op}: {err:?}"))
}

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/csv")
        .join(name)
}

fn import(e: &Engine, file: &str, extra: Value) -> Value {
    let mut input = json!({ "project": "ACM", "path": fixture(file).to_string_lossy() });
    if let (Some(i), Some(x)) = (input.as_object_mut(), extra.as_object()) {
        i.extend(x.clone());
    }
    call(e, "transfer.import_csv", input)
}

fn task(e: &Engine, key: &str) -> Value {
    call(e, "task.get", json!({ "keys": [key] }))["items"][0].clone()
}

fn column(r: &Value, name: &str) -> Vec<u64> {
    r["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i[name].as_u64().unwrap())
        .collect()
}

fn keys(e: &Engine, query: &str) -> Vec<String> {
    let r = call(e, "task.search", json!({ "query": query, "limit": 100 }));
    let mut out: Vec<String> = r["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["key"].as_str().unwrap().to_owned())
        .collect();
    out.sort();
    out
}

#[test]
fn a_jira_export_keeps_its_dates_and_the_reports_show_the_past_weeks() {
    let dir = TempDir::new().unwrap();
    let (e, _clock) = open(&dir);
    let checked = import(&e, "jira-dated.csv", json!({ "dry_run": true }));
    assert_eq!(checked["preset"], "jira");
    assert_eq!(checked["counts"]["dated"], 5);
    let r = import(&e, "jira-dated.csv", json!({}));
    assert_eq!(r["counts"]["created"], 5);
    assert_eq!(r["counts"]["dated"], 5);

    let first = task(&e, "ACM-1");
    assert_eq!(first["created_at"], "2026-10-05T09:00:00.000Z");
    assert_eq!(first["closed_at"], "2026-10-12T16:30:00.000Z");
    assert_eq!(first["status_entered_at"], "2026-10-12T16:30:00.000Z");
    let open_one = task(&e, "ACM-2");
    assert_eq!(open_one["created_at"], "2026-10-07T10:15:00.000Z");
    assert_eq!(open_one["status_entered_at"], "2026-10-14T09:00:00.000Z");
    assert!(open_one.get("closed_at").is_none());

    // Created against closed, by week, over the four weeks of October.
    let flow = call(
        &e,
        "report.created_closed",
        json!({ "project": "ACM", "from": "2026-10-05", "to": "2026-11-01", "bucket": "week" }),
    );
    assert_eq!(column(&flow, "created"), [3, 0, 2, 0]);
    assert_eq!(column(&flow, "closed"), [0, 1, 1, 1]);

    // Lead time: from creation to the close in the other tool.
    let cycle = call(
        &e,
        "report.cycle_time",
        json!({ "project": "ACM", "from": "2026-10-05", "to": "2026-11-01", "bucket": "month", "tasks": true }),
    );
    assert_eq!(cycle["lead"]["count"], 3, "{cycle}");
    let max = cycle["lead"]["max"].as_f64().unwrap();
    assert!((max - 11.9).abs() < 0.1, "ACM-3 took about 12 days: {max}");

    // The moves into a status are history a query finds.
    assert_eq!(
        keys(&e, "changed:status>-30d"),
        ["ACM-1", "ACM-2", "ACM-3", "ACM-5"]
    );
    assert_eq!(
        keys(&e, "was:status:Backlog"),
        ["ACM-1", "ACM-2", "ACM-3", "ACM-5"]
    );
    assert_eq!(keys(&e, "created<2026-10-10"), ["ACM-1", "ACM-2", "ACM-3"]);
}

#[test]
fn imported_history_is_marked_can_be_hidden_and_survives_undo() {
    let dir = TempDir::new().unwrap();
    let (e, _clock) = open(&dir);
    let r = import(&e, "jira-dated.csv", json!({}));
    let group = r["group"].as_str().unwrap().to_owned();

    let all = call(&e, "history.feed", json!({ "task": "ACM-1" }));
    let imported: Vec<&Value> = all["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|i| i["imported_from"] == "csv")
        .collect();
    assert_eq!(imported.len(), 2, "made, then closed: {all}");
    for row in &imported {
        assert_eq!(row["actor"]["kind"], "user");
        assert_eq!(row["group"], group.as_str());
    }
    assert_eq!(imported.last().unwrap()["at"], "2026-10-05T09:00:00.000Z");
    let hidden = call(
        &e,
        "history.feed",
        json!({ "task": "ACM-1", "imported": false }),
    );
    assert!(
        hidden["items"]
            .as_array()
            .unwrap()
            .iter()
            .all(|i| i.get("imported_from").is_none())
    );
    assert_eq!(
        hidden["total"].as_u64().unwrap() + 2,
        all["total"].as_u64().unwrap()
    );
    let only = call(&e, "history.feed", json!({ "imported": true }));
    assert!(only["total"].as_u64().unwrap() >= 9);

    // Undo takes the tasks back; the record of their past stays.
    let undone = call(&e, "history.revert", json!({ "groups": [group] }));
    assert_eq!(undone["reverted"].as_array().unwrap().len(), 1, "{undone}");
    assert!(keys(&e, "project:ACM").is_empty());
    let flow = call(
        &e,
        "report.created_closed",
        json!({ "project": "ACM", "from": "2026-10-05", "to": "2026-11-01", "bucket": "week" }),
    );
    assert_eq!(column(&flow, "created"), [0, 0, 0, 0]);
    let after = call(&e, "history.feed", json!({ "imported": true }));
    assert_eq!(after["total"], only["total"]);
}

#[test]
fn a_redmine_export_keeps_its_dates_and_keep_dates_false_does_not() {
    let dir = TempDir::new().unwrap();
    let (e, _clock) = open(&dir);
    let r = import(&e, "redmine-dated.csv", json!({ "preset": "redmine" }));
    assert_eq!(r["counts"]["created"], 3);
    assert_eq!(r["counts"]["dated"], 3);
    let closed = task(&e, "ACM-1");
    assert_eq!(closed["created_at"], "2026-10-05T09:00:00.000Z");
    assert_eq!(closed["closed_at"], "2026-10-13T15:00:00.000Z");
    let open = task(&e, "ACM-2");
    assert_eq!(open["created_at"], "2026-10-14T11:30:00.000Z");

    let r = import(
        &e,
        "redmine-dated.csv",
        json!({ "preset": "redmine", "keep_dates": false }),
    );
    assert_eq!(r["counts"]["dated"], 0);
    let fresh = task(&e, "ACM-4");
    assert_eq!(fresh["created_at"], "2026-11-02T06:00:00.000Z");
}

#[test]
fn dates_after_now_are_not_kept_and_the_burndown_replays_a_closed_sprint() {
    let dir = TempDir::new().unwrap();
    let (e, clock) = open(&dir);
    // A sprint that ran in October, closed since.
    clock.store(MONDAY - 28 * DAY, Ordering::SeqCst);
    call(
        &e,
        "sprint.create",
        json!({ "project": "ACM", "name": "October", "start_date": "2026-10-05", "end_date": "2026-10-16" }),
    );
    call(
        &e,
        "sprint.start",
        json!({ "sprint": "October", "project": "ACM" }),
    );
    clock.store(MONDAY - 14 * DAY, Ordering::SeqCst);
    call(
        &e,
        "sprint.complete",
        json!({ "sprint": "October", "project": "ACM" }),
    );
    clock.store(MONDAY, Ordering::SeqCst);

    let csv = "Summary,Status,Created,Resolved,Sprint,Original Estimate\n\
               Paint the fence,Done,2026-10-05 08:00,2026-10-09 12:00,October,3h\n\
               Mend the gate,Done,2026-10-05 08:00,2026-10-14 12:00,October,2h\n\
               Sweep the path,To do,2026-10-05 08:00,,October,1h\n\
               From the future,Done,2027-05-01 08:00,2027-05-02 08:00,,\n";
    let path = dir.path().join("sprint.csv");
    std::fs::write(&path, csv).unwrap();
    let r = call(
        &e,
        "transfer.import_csv",
        json!({ "project": "ACM", "path": path.to_string_lossy() }),
    );
    assert_eq!(r["counts"]["created"], 4);
    assert_eq!(r["counts"]["dated"], 3, "{r}");
    assert_eq!(task(&e, "ACM-4")["created_at"], "2026-11-02T06:00:00.000Z");

    let b = call(
        &e,
        "sprint.burndown",
        json!({ "sprint": "October", "project": "ACM" }),
    );
    let open: Vec<(String, u64)> = b["days"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| {
            (
                d["date"].as_str().unwrap().to_owned(),
                d["open_tasks"].as_u64().unwrap(),
            )
        })
        .collect();
    let on = |day: &str| open.iter().find(|(d, _)| d == day).map(|(_, n)| *n);
    assert_eq!(on("2026-10-05"), Some(3), "{b}");
    assert_eq!(on("2026-10-09"), Some(2), "{b}");
    assert_eq!(on("2026-10-14"), Some(1), "{b}");
    assert_eq!(on("2026-10-16"), Some(1), "{b}");
}

#[test]
fn a_normal_update_cannot_set_the_creation_time() {
    let dir = TempDir::new().unwrap();
    let (e, _clock) = open(&dir);
    call(
        &e,
        "task.create",
        json!({ "project": "ACM", "title": "Today" }),
    );
    let err = e
        .call(
            &Context::user(Via::Cli),
            "task.update",
            json!({ "key": "ACM-1", "created_at": "2020-01-01T00:00:00Z" }),
        )
        .unwrap_err();
    assert_eq!(err.code, ErrorCode::Invalid);
    let err = e
        .call(
            &Context::user(Via::Cli),
            "task.create",
            json!({ "project": "ACM", "title": "Old", "created_at": "2020-01-01T00:00:00Z" }),
        )
        .unwrap_err();
    assert_eq!(err.code, ErrorCode::Invalid);
    assert_eq!(task(&e, "ACM-1")["created_at"], "2026-11-02T06:00:00.000Z");
}

#[test]
fn an_archive_keeps_the_imported_dates_and_history() {
    let dir = TempDir::new().unwrap();
    let (e, _clock) = open(&dir);
    import(&e, "jira-dated.csv", json!({}));
    let zip = dir.path().join("acme.zip");
    call(
        &e,
        "transfer.export",
        json!({ "projects": ["ACM"], "path": zip.to_string_lossy() }),
    );
    let other = TempDir::new().unwrap();
    let (fresh, _clock) = open(&other);
    call(
        &fresh,
        "transfer.import",
        json!({ "path": zip.to_string_lossy(), "keys": [{ "from": "ACM", "to": "ACX" }] }),
    );
    let t = task(&fresh, "ACX-1");
    assert_eq!(t["created_at"], "2026-10-05T09:00:00.000Z");
    assert_eq!(t["closed_at"], "2026-10-12T16:30:00.000Z");
    let flow = call(
        &fresh,
        "report.created_closed",
        json!({ "project": "ACX", "from": "2026-10-05", "to": "2026-11-01", "bucket": "week" }),
    );
    assert_eq!(column(&flow, "created"), [3, 0, 2, 0]);
    assert_eq!(column(&flow, "closed"), [0, 1, 1, 1]);
    let history = call(&fresh, "history.feed", json!({ "task": "ACX-1" }));
    let past: Vec<&Value> = history["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|i| i["at"] == "2026-10-05T09:00:00.000Z")
        .collect();
    assert_eq!(past.len(), 1, "{history}");
    assert!(past[0]["imported_from"].is_string());
}
