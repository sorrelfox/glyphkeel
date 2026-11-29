// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Answers as JSON text: a query written straight from its typed output to
//! text says exactly what the same query says as a JSON value, for the
//! board, the board across projects, search and the other lists of data
//! set S; commands and errors answer the same either way.

#![allow(clippy::unwrap_used)]

use std::sync::Arc;

use gk_api::ops::common::Via;
use gk_engine::{Context, Engine, EngineConfig, Role};
use gk_store::WorkspaceLayout;
use serde_json::{Value, json};
use tempfile::TempDir;

/// Monday 23 November 2026, 10:00 UTC.
const NOW: i64 = 1_795_428_000_000;

fn open(dir: &TempDir) -> Engine {
    let mut config = EngineConfig::new(Role::App);
    config.clock = Arc::new(|| NOW);
    config.time_zone = Some("UTC".to_owned());
    Engine::open(&WorkspaceLayout::new(dir.path().join("Personal")), config).unwrap()
}

fn me() -> Context {
    Context::user(Via::App)
}

/// A workspace with data set S, seed 1.
fn data_set_s(dir: &TempDir) -> Engine {
    let archive = dir.path().join("seed-S");
    gk_seed::generate(gk_seed::DataSet::Small, 1)
        .unwrap()
        .write_to(&archive)
        .unwrap();
    let e = open(dir);
    e.call(
        &me(),
        "transfer.import",
        json!({ "path": archive.to_string_lossy() }),
    )
    .unwrap();
    e
}

/// The text answer of `op` read back is the value answer, and written out
/// again with sorted keys it is the value answer's text byte for byte.
fn same_answer(e: &Engine, op: &str, input: &Value) -> Value {
    let value = e
        .call(&me(), op, input.clone())
        .unwrap_or_else(|err| panic!("{op}: {err:?}"));
    let text = e
        .call_json(&me(), op, input.clone())
        .unwrap_or_else(|err| panic!("{op}: {err:?}"));
    let read: Value = serde_json::from_str(text.get()).unwrap();
    assert_eq!(read, value, "{op} {input}");
    assert_eq!(
        serde_json::to_string(&read).unwrap(),
        serde_json::to_string(&value).unwrap(),
        "{op} {input}"
    );
    value
}

#[test]
fn queries_of_data_set_s_answer_the_same_as_text_and_as_values() {
    let dir = TempDir::new().unwrap();
    let e = data_set_s(&dir);
    let projects = same_answer(&e, "project.list", &json!({}));
    let keys: Vec<String> = projects["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["key"].as_str().unwrap().to_owned())
        .collect();
    assert!(keys.len() > 1);
    let mut cards = 0;
    for key in &keys {
        for input in [
            json!({ "project": key }),
            json!({ "project": key, "show_older": true, "include_subprojects": true }),
            json!({ "project": key, "lanes": "priority" }),
            json!({ "project": key, "lanes": "parent", "show_older": true }),
            json!({ "project": key, "lanes": "label" }),
        ] {
            let board = same_answer(&e, "board.get", &input);
            cards += board["columns"]
                .as_array()
                .unwrap()
                .iter()
                .map(|c| c["cards"].as_array().unwrap().len())
                .sum::<usize>();
        }
        same_answer(&e, "layout.get", &json!({ "project": key }));
    }
    // The boards had cards to compare.
    assert!(cards > 100, "{cards}");
    for input in [
        json!({}),
        json!({ "show_older": true, "lanes": "priority" }),
        json!({ "query": format!("project:{}", keys[0]) }),
    ] {
        same_answer(&e, "board.get_across", &input);
    }
    for input in [
        json!({ "query": "", "limit": 200 }),
        json!({ "query": "is:open", "limit": 200 }),
        json!({ "query": "priority:high", "limit": 50 }),
    ] {
        let found = same_answer(&e, "task.search", &input);
        assert!(!found["items"].as_array().unwrap().is_empty(), "{input}");
    }
    same_answer(&e, "workspace.get", &json!({}));
    same_answer(&e, "settings.get", &json!({}));
}

#[test]
fn commands_and_errors_answer_the_same_as_text() {
    let dir = TempDir::new().unwrap();
    let e = open(&dir);
    let created = e
        .call_json(
            &me(),
            "project.create",
            json!({ "name": "Home", "key": "TM" }),
        )
        .unwrap();
    let created: Value = serde_json::from_str(created.get()).unwrap();
    assert!(created.is_object(), "{created}");
    same_answer(&e, "project.get", &json!({ "project": "TM" }));
    let as_text = e
        .call_json(
            &me(),
            "task.create",
            json!({ "project": "TM", "title": "One" }),
        )
        .unwrap();
    let task: Value = serde_json::from_str(as_text.get()).unwrap();
    assert_eq!(task["task"]["key"], "TM-1");
    let as_value = e
        .call(
            &me(),
            "task.create",
            json!({ "project": "TM", "title": "Two" }),
        )
        .unwrap();
    assert_eq!(as_value["task"]["key"], "TM-2");

    let by_text = e
        .call_json(&me(), "board.get", json!({ "project": "ZZ" }))
        .unwrap_err();
    let by_value = e
        .call(&me(), "board.get", json!({ "project": "ZZ" }))
        .unwrap_err();
    assert_eq!(by_text, by_value);
    let by_text = e.call_json(&me(), "no.such.op", json!({})).unwrap_err();
    let by_value = e.call(&me(), "no.such.op", json!({})).unwrap_err();
    assert_eq!(by_text, by_value);
}
