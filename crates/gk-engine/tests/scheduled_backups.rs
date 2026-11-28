// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Automatic backups on a schedule, with a fake clock: once a day at the
//! chosen time, a missed run caught up at the next start, the schedule's
//! keep rules, an unwritable folder that keeps the backups made before, a
//! restore of a scheduled backup, the activity, and who may change the
//! schedule.

#![allow(clippy::unwrap_used)]

use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

use gk_api::ops::common::Via;
use gk_api::{ErrorCode, Profile};
use gk_engine::{Confirmation, Context, Engine, EngineConfig, Role, SessionStart};
use gk_store::WorkspaceLayout;
use serde_json::{Value, json};
use tempfile::TempDir;

/// 2026-11-23T00:00:00Z, a Monday.
const MIDNIGHT: i64 = 1_795_392_000_000;
const MINUTE: i64 = 60_000;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;

fn open_as(dir: &TempDir, role: Role, clock: &Arc<AtomicI64>) -> Engine {
    let tick = Arc::clone(clock);
    let mut config = EngineConfig::new(role);
    config.clock = Arc::new(move || tick.load(Ordering::SeqCst));
    config.time_zone = Some("UTC".to_owned());
    Engine::open(&WorkspaceLayout::new(dir.path().join("Personal")), config).unwrap()
}

fn app() -> Context {
    Context::user(Via::App).with_confirmation(Confirmation::Given)
}

fn call(e: &Engine, op: &str, input: Value) -> Value {
    e.call(&app(), op, input)
        .unwrap_or_else(|err| panic!("{op}: {err:?}"))
}

fn automatic(e: &Engine) -> Vec<Value> {
    call(e, "backup.list", json!({}))["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|b| matches!(b["kind"].as_str(), Some("daily" | "weekly" | "monthly")))
        .cloned()
        .collect()
}

fn schedule(e: &Engine, schedule: Value) -> Value {
    call(e, "backup.schedule.update", json!({ "schedule": schedule }))
}

fn backup_rows(e: &Engine) -> Vec<Value> {
    call(e, "history.feed", json!({ "limit": 100 }))["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|i| i["entity"] == "backup")
        .cloned()
        .collect()
}

#[test]
fn a_daily_schedule_runs_once_a_day_at_its_time() {
    let dir = TempDir::new().unwrap();
    let clock = Arc::new(AtomicI64::new(MIDNIGHT));
    let e = open_as(&dir, Role::App, &clock);
    schedule(
        &e,
        json!({ "frequency": "daily", "weekday": "monday", "time": "03:00", "keep_daily": 30, "keep_weekly": 0, "keep_monthly": 0 }),
    );
    // The first one runs at once: there is none yet.
    assert!(call(&e, "backup.run", json!({ "scheduled": true }))["backup"].is_object());
    // Then every ten minutes for five days, as the app's jobs would look.
    let mut made = Vec::new();
    for _ in 0..(5 * 24 * 6) {
        clock.fetch_add(10 * MINUTE, Ordering::SeqCst);
        let run = call(&e, "backup.run", json!({ "scheduled": true }));
        if let Some(name) = run["backup"]["name"].as_str() {
            made.push((name.to_owned(), clock.load(Ordering::SeqCst)));
        }
    }
    assert_eq!(made.len(), 5, "{made:?}");
    for (i, (_, at)) in made.iter().enumerate() {
        let slot = MIDNIGHT + i64::try_from(i).unwrap() * DAY + 3 * HOUR;
        assert!((slot..slot + 10 * MINUTE).contains(at), "run {i} at {at}");
    }
    let list = call(&e, "backup.list", json!({}));
    assert_eq!(list["schedule"]["time"], "03:00");
    assert_eq!(list["next_backup_at"], "2026-11-28T03:00:00.000Z", "{list}");
    assert_eq!(list["last_automatic"]["ok"], true);
    assert_eq!(automatic(&e).len(), 6);
    // Each run is in the activity, with its result.
    let rows = backup_rows(&e);
    assert_eq!(rows.len(), 6);
    assert_eq!(rows[0]["op"], "backup.run");
    assert!(
        rows[0]["fields"]["name"]["after"].is_string(),
        "{}",
        rows[0]
    );
}

#[test]
fn a_missed_run_happens_at_the_next_start() {
    let dir = TempDir::new().unwrap();
    let clock = Arc::new(AtomicI64::new(MIDNIGHT + 3 * HOUR));
    let e = open_as(&dir, Role::App, &clock);
    schedule(
        &e,
        json!({ "frequency": "daily", "weekday": "monday", "time": "03:00", "keep_daily": 7, "keep_weekly": 4, "keep_monthly": 0 }),
    );
    call(&e, "backup.run", json!({ "scheduled": true }));
    e.close();
    // The app was closed for two days; it starts at 10:00.
    clock.store(MIDNIGHT + 2 * DAY + 10 * HOUR, Ordering::SeqCst);
    let e = open_as(&dir, Role::App, &clock);
    let report = e.run_daily_jobs().unwrap();
    assert!(report.backup.is_some());
    let last = &call(&e, "backup.list", json!({}))["last_automatic"];
    assert_eq!(last["missed"], true, "{last}");
    assert_eq!(backup_rows(&e)[0]["fields"]["missed"]["after"], true);
    // Not again the same day.
    clock.fetch_add(HOUR, Ordering::SeqCst);
    assert!(call(&e, "backup.run", json!({ "scheduled": true }))["backup"].is_null());
}

#[test]
fn a_weekly_schedule_and_its_keep_rules() {
    let dir = TempDir::new().unwrap();
    let clock = Arc::new(AtomicI64::new(MIDNIGHT));
    let e = open_as(&dir, Role::App, &clock);
    schedule(
        &e,
        json!({ "frequency": "weekly", "weekday": "friday", "time": "18:00", "keep_daily": 1, "keep_weekly": 2, "keep_monthly": 1 }),
    );
    for _ in 0..(8 * 7 * 4) {
        call(&e, "backup.run", json!({ "scheduled": true }));
        clock.fetch_add(6 * HOUR, Ordering::SeqCst);
    }
    let kinds: Vec<String> = automatic(&e)
        .iter()
        .map(|b| b["kind"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(kinds, ["weekly", "weekly", "monthly"], "{kinds:?}");
    // A backup made by hand doesn't take the automatic ones' places.
    call(&e, "backup.create", json!({}));
    assert_eq!(automatic(&e).len(), 3);
    // Off: nothing is due, and nothing is next.
    schedule(
        &e,
        json!({ "frequency": "off", "weekday": "monday", "keep_daily": 1, "keep_weekly": 2, "keep_monthly": 1 }),
    );
    clock.fetch_add(30 * DAY, Ordering::SeqCst);
    assert!(call(&e, "backup.run", json!({ "scheduled": true }))["backup"].is_null());
    assert!(call(&e, "backup.list", json!({}))["next_backup_at"].is_null());
    assert!(e.backup_if_overdue().unwrap().is_none());
    // Back to the default schedule.
    let back = call(&e, "backup.schedule.update", json!({}));
    assert_eq!(back["changed"], json!(["backup_schedule"]), "{back}");
    assert_eq!(
        call(&e, "backup.list", json!({}))["schedule"]["frequency"],
        "daily"
    );
}

#[cfg(unix)]
#[test]
fn an_unwritable_folder_fails_once_and_keeps_the_backups_made_before() {
    use std::os::unix::fs::PermissionsExt;
    let dir = TempDir::new().unwrap();
    let clock = Arc::new(AtomicI64::new(MIDNIGHT));
    let e = open_as(&dir, Role::App, &clock);
    let folder = dir.path().join("drive");
    call(
        &e,
        "backup.folder.update",
        json!({ "folder": folder.to_string_lossy() }),
    );
    let first = call(&e, "backup.run", json!({}))["backup"]["name"]
        .as_str()
        .unwrap()
        .to_owned();
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o555)).unwrap();
    if std::fs::write(folder.join("probe"), b"").is_ok() {
        // Running as root: permissions don't stop writes.
        std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o755)).unwrap();
        return;
    }
    clock.fetch_add(DAY, Ordering::SeqCst);
    let err = e
        .call(&app(), "backup.run", json!({ "scheduled": true }))
        .unwrap_err();
    assert_eq!(err.code, ErrorCode::Storage, "{err:?}");
    // The failure is in the activity once, for the notification.
    clock.fetch_add(HOUR, Ordering::SeqCst);
    assert!(
        e.call(&app(), "backup.run", json!({ "scheduled": true }))
            .is_err()
    );
    let rows = backup_rows(&e);
    let failed: Vec<&Value> = rows
        .iter()
        .filter(|r| r["fields"]["failed"].is_object())
        .collect();
    assert_eq!(failed.len(), 1, "{rows:?}");
    let last = &call(&e, "backup.list", json!({}))["last_automatic"];
    assert_eq!(last["ok"], false);
    assert!(last["error"].is_string());
    // The background jobs wait an hour after a failure.
    assert!(e.run_daily_jobs().unwrap().backup.is_none());
    // The backup made before is untouched and still checks out.
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o755)).unwrap();
    let check = call(&e, "backup.verify", json!({ "name": first }));
    assert_eq!(check["ok"], true, "{check}");
    // Once the folder is back, the next run works and says so.
    clock.fetch_add(2 * HOUR, Ordering::SeqCst);
    assert!(call(&e, "backup.run", json!({ "scheduled": true }))["backup"].is_object());
    assert_eq!(
        call(&e, "backup.list", json!({}))["last_automatic"]["ok"],
        true
    );
}

#[test]
fn a_scheduled_backup_restores() {
    let dir = TempDir::new().unwrap();
    let clock = Arc::new(AtomicI64::new(MIDNIGHT));
    let e = open_as(&dir, Role::App, &clock);
    call(
        &e,
        "project.create",
        json!({ "name": "Garden", "key": "TM" }),
    );
    call(
        &e,
        "task.create",
        json!({ "project": "TM", "title": "Kept" }),
    );
    let name = call(&e, "backup.run", json!({}))["backup"]["name"]
        .as_str()
        .unwrap()
        .to_owned();
    assert_eq!(
        call(&e, "backup.verify", json!({ "name": name }))["ok"],
        true
    );
    call(
        &e,
        "task.update",
        json!({ "key": "TM-1", "title": "Changed" }),
    );
    clock.fetch_add(MINUTE, Ordering::SeqCst);
    call(&e, "backup.restore", json!({ "name": name }));
    e.close();
    let e = open_as(&dir, Role::App, &clock);
    let task = call(&e, "task.get", json!({ "keys": ["TM-1"] }));
    assert_eq!(task["items"][0]["title"], "Kept");
}

#[test]
fn only_the_person_sets_the_schedule_in_the_app() {
    let dir = TempDir::new().unwrap();
    let clock = Arc::new(AtomicI64::new(MIDNIGHT));
    let e = open_as(&dir, Role::App, &clock);
    let session = e
        .start_session(&SessionStart {
            name: "Helper".into(),
            client_id: None,
            client_version: None,
            profile: Profile::Full,
        })
        .unwrap();
    let agent = Context::agent("Helper", session, Profile::Full);
    let input = json!({ "schedule": { "frequency": "off", "weekday": "monday", "keep_daily": 1, "keep_weekly": 0, "keep_monthly": 0 } });
    for (ctx, op, input) in [
        (&agent, "backup.schedule.update", input.clone()),
        (&agent, "backup.run", json!({})),
        (
            &Context::user(Via::Cli),
            "backup.schedule.update",
            input.clone(),
        ),
    ] {
        let err = e.call(ctx, op, input).unwrap_err();
        assert_eq!(err.code, ErrorCode::Forbidden, "{op}");
    }
    // A bad schedule is refused with what is wrong.
    let err = e
        .call(
            &app(),
            "backup.schedule.update",
            json!({ "schedule": { "frequency": "daily", "weekday": "monday", "time": "7am", "keep_daily": 7, "keep_weekly": 4, "keep_monthly": 0 } }),
        )
        .unwrap_err();
    assert_eq!(err.code, ErrorCode::Invalid);
    // The command line runs the schedule for a systemd timer.
    let cli = open_as(&dir, Role::Cli, &clock);
    e.close();
    let run = cli
        .call(
            &Context::user(Via::Cli),
            "backup.run",
            json!({ "scheduled": true }),
        )
        .unwrap();
    assert!(run["backup"].is_object(), "{run}");
    let again = cli
        .call(
            &Context::user(Via::Cli),
            "backup.run",
            json!({ "scheduled": true }),
        )
        .unwrap();
    assert!(again["backup"].is_null(), "{again}");
    assert!(again["next_backup_at"].is_string());
}
