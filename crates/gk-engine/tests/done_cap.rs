// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! How many closed cards a Done column shows: those closed within the
//! layout's days, and of those at most the workspace's `done_cards_max`
//! most recently closed. The rest are counted in `older` until "Show
//! older" asks for them, on a project's board and on the board across
//! projects; and a column of thousands of recently closed cards stays
//! within the board's bound.

#![allow(clippy::unwrap_used)]

use std::sync::Arc;

use gk_api::ErrorCode;
use gk_api::ops::common::Via;
use gk_engine::{Context, Engine, EngineConfig, Role};
use gk_store::WorkspaceLayout;
use gk_store::rusqlite::params;
use serde_json::{Value, json};
use tempfile::TempDir;

/// Monday 23 November 2026, 10:00 UTC.
const NOW: i64 = 1_795_428_000_000;
const DAY: i64 = 86_400_000;
const MINUTE: i64 = 60_000;

fn open(dir: &TempDir) -> Engine {
    let mut config = EngineConfig::new(Role::App);
    config.clock = Arc::new(|| NOW);
    config.time_zone = Some("UTC".to_owned());
    Engine::open(&WorkspaceLayout::new(dir.path().join("Personal")), config).unwrap()
}

fn call(e: &Engine, op: &str, input: Value) -> Value {
    e.call(&Context::user(Via::App), op, input)
        .unwrap_or_else(|err| panic!("{op}: {err:?}"))
}

fn fails(e: &Engine, op: &str, input: Value) -> gk_api::OpError {
    e.call(&Context::user(Via::App), op, input).unwrap_err()
}

fn done(board: &Value) -> &Value {
    board["columns"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["category"] == "done")
        .unwrap()
}

fn keys(column: &Value) -> Vec<String> {
    column["cards"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["key"].as_str().unwrap().to_owned())
        .collect()
}

/// Project `key` with `open` open tasks first, then one closed task for
/// each moment in `closed` (task numbers in that order, ranks too).
fn project(e: &Engine, key: &'static str, open: usize, closed: Vec<i64>) {
    call(e, "project.create", json!({ "name": key, "key": key }));
    e.store()
        .write("test.done_cap", move |tx| {
            let project: Vec<u8> =
                tx.query_row("SELECT id FROM projects WHERE key = ?1", [key], |r| {
                    r.get(0)
                })?;
            let ids = |sql: &str| -> Result<Vec<Vec<u8>>, gk_engine::Failure> {
                let mut stmt = tx.prepare(sql)?;
                let rows = stmt
                    .query_map([&project], |r| r.get::<_, Vec<u8>>(0))?
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(rows)
            };
            let statuses = ids(
                "SELECT id FROM statuses WHERE project_id = ?1 AND category = 'todo' ORDER BY rank",
            )?;
            let finished = ids(
                "SELECT id FROM statuses WHERE project_id = ?1 AND category = 'done' ORDER BY rank",
            )?;
            let types = ids("SELECT id FROM task_types WHERE project_id = ?1 ORDER BY rank")?;
            let total = open + closed.len();
            for i in 0..total {
                let id = gk_core::Id::generate().as_bytes().to_vec();
                let closed_at = i.checked_sub(open).map(|c| closed[c]);
                let at = closed_at.unwrap_or(NOW - 60 * DAY);
                tx.execute(
                    "INSERT INTO tasks (id, project_id, number, title, title_fold, status_id,
                        status_entered_at, type_id, priority, rank, created_at, created_by_kind,
                        created_by_name, edited_at, updated_at, closed_at)
                     VALUES (?1, ?2, ?3, ?4, lower(?4), ?5, ?6, ?7, 2, ?8, ?9, 'user', 'You',
                        ?6, ?6, ?10)",
                    params![
                        id,
                        project,
                        (i + 1) as i64,
                        format!("Task {i}"),
                        if closed_at.is_some() {
                            &finished[0]
                        } else {
                            &statuses[0]
                        },
                        at,
                        types[0],
                        format!("r{i:07}"),
                        NOW - 90 * DAY,
                        closed_at,
                    ],
                )?;
            }
            tx.execute(
                "UPDATE projects SET next_number = ?1 WHERE id = ?2",
                params![(total + 1) as i64, project],
            )?;
            Ok::<_, gk_engine::Failure>(())
        })
        .unwrap();
}

/// 3 open tasks (TM-1 to TM-3); 80 closed in the last days, one every
/// three hours, TM-4 the longest ago and TM-83 the latest; then 5 closed
/// a month ago (TM-84 to TM-88).
fn seed(e: &Engine) {
    let mut closed: Vec<i64> = (0..80).map(|i| NOW - (80 - i) * 3 * 60 * MINUTE).collect();
    closed.extend((0..5).map(|i| NOW - 30 * DAY - i * DAY));
    project(e, "TM", 3, closed);
}

fn range(from: usize, to: usize) -> Vec<String> {
    (from..=to).map(|n| format!("TM-{n}")).collect()
}

#[test]
fn a_done_column_shows_the_fifty_most_recently_closed_cards_in_its_own_order() {
    let dir = TempDir::new().unwrap();
    let e = open(&dir);
    seed(&e);
    assert_eq!(call(&e, "settings.get", json!({}))["done_cards_max"], 50);

    let board = call(&e, "board.get", json!({ "project": "TM" }));
    let column = done(&board);
    // The 50 latest of the 80 recent ones, in the column's order (rank).
    assert_eq!(keys(column), range(34, 83));
    assert_eq!(column["older"], 30 + 5);
    assert_eq!(column["count"], 85);

    // Show older brings every one, however old or many.
    let all = call(
        &e,
        "board.get",
        json!({ "project": "TM", "show_older": true }),
    );
    assert_eq!(keys(done(&all)), range(4, 88));
    assert_eq!(done(&all)["older"], 0);
    assert_eq!(done(&all)["count"], 85);

    // A card closed now is the newest: it shows, and the oldest shown goes.
    let moved = call(&e, "task.move", json!({ "key": "TM-1", "status": "Done" }));
    assert!(moved["task"]["closed_at"].is_string(), "{moved}");
    let board = call(&e, "board.get", json!({ "project": "TM" }));
    let shown = keys(done(&board));
    assert_eq!(shown.len(), 50);
    assert!(shown.contains(&"TM-1".to_owned()));
    assert!(!shown.contains(&"TM-34".to_owned()));
    assert_eq!(done(&board)["older"], 36);
}

#[test]
fn the_workspace_setting_and_the_layout_days_limit_together() {
    let dir = TempDir::new().unwrap();
    let e = open(&dir);
    seed(&e);

    call(&e, "settings.update", json!({ "done_cards_max": 10 }));
    let board = call(&e, "board.get", json!({ "project": "TM" }));
    assert_eq!(keys(done(&board)), range(74, 83));
    assert_eq!(done(&board)["older"], 75);

    // The days limit is the smaller one here: two days hold 16 cards.
    call(&e, "settings.update", json!({ "done_cards_max": 50 }));
    call(
        &e,
        "layout.update",
        json!({ "project": "TM", "hide_done_after_days": 2 }),
    );
    let board = call(&e, "board.get", json!({ "project": "TM" }));
    assert_eq!(keys(done(&board)), range(68, 83));
    assert_eq!(done(&board)["older"], 69);

    // No limit in days: the cap alone.
    call(
        &e,
        "layout.update",
        json!({ "project": "TM", "hide_done_after_days": 0 }),
    );
    let board = call(&e, "board.get", json!({ "project": "TM" }));
    assert_eq!(keys(done(&board)), range(34, 83));
    assert_eq!(done(&board)["older"], 35);

    // No cap either: every closed card.
    call(&e, "settings.update", json!({ "done_cards_max": 0 }));
    let board = call(&e, "board.get", json!({ "project": "TM" }));
    assert_eq!(keys(done(&board)), range(4, 88));
    assert_eq!(done(&board)["older"], 0);

    // Back to the default; out of range is refused.
    let change = call(
        &e,
        "settings.update",
        json!({ "clear": ["done_cards_max"] }),
    );
    assert_eq!(change["settings"]["done_cards_max"], 50);
    let wrong = fails(&e, "settings.update", json!({ "done_cards_max": 1001 }));
    assert_eq!(wrong.code, ErrorCode::Invalid);
}

#[test]
fn my_work_caps_its_done_column_across_projects() {
    let dir = TempDir::new().unwrap();
    let e = open(&dir);
    seed(&e);
    // A second project whose 40 closed cards fall between TM's latest 40.
    let closed: Vec<i64> = (0..40)
        .map(|i| NOW - (40 - i) * 3 * 60 * MINUTE + 90 * MINUTE)
        .collect();
    project(&e, "ACM", 0, closed);

    let board = call(&e, "board.get_across", json!({}));
    let column = done(&board);
    let shown = keys(column);
    assert_eq!(shown.len(), 50);
    assert_eq!(column["older"], 120 - 50 + 5);
    assert_eq!(column["count"], 125);
    // The newest of both projects: TM's 25 latest and ACM's 25 latest.
    assert_eq!(shown.iter().filter(|k| k.starts_with("TM-")).count(), 25);
    assert!(shown.contains(&"TM-83".to_owned()) && shown.contains(&"ACM-40".to_owned()));
    assert!(!shown.contains(&"TM-58".to_owned()) && !shown.contains(&"ACM-15".to_owned()));

    let all = call(&e, "board.get_across", json!({ "show_older": true }));
    assert_eq!(keys(done(&all)).len(), 125);
    assert_eq!(done(&all)["older"], 0);
}

/// Five thousand cards closed in the last two weeks, as data set L had
/// before its dates were fixed: the column still shows 50, within the
/// board's bound.
#[test]
fn thousands_of_recently_closed_cards_stay_within_the_board_bound() {
    let dir = TempDir::new().unwrap();
    let e = open(&dir);
    let closed: Vec<i64> = (0..5_000)
        .map(|i| NOW - 13 * DAY + i * 3 * MINUTE)
        .collect();
    project(&e, "BIG", 1_000, closed);
    let bound = if cfg!(debug_assertions) {
        std::time::Duration::from_secs(3)
    } else {
        std::time::Duration::from_millis(300)
    };
    for (op, input) in [
        ("board.get", json!({ "project": "BIG" })),
        ("board.get_across", json!({})),
    ] {
        call(&e, op, input.clone());
        let (took, out) = (0..3)
            .map(|_| {
                let start = std::time::Instant::now();
                let out = call(&e, op, input.clone());
                (start.elapsed(), out)
            })
            .min_by_key(|(t, _)| *t)
            .unwrap();
        let column = done(&out);
        assert_eq!(column["cards"].as_array().unwrap().len(), 50);
        assert_eq!(column["older"], 4_950);
        assert_eq!(column["cards"][49]["key"], "BIG-6000");
        eprintln!("{op} with 5,000 recently closed cards: {took:?}");
        assert!(took < bound, "{op}: {took:?}");
    }
}
