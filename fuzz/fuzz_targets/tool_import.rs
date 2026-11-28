// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Any file given to the imports of other tools' exports, checked without
//! importing (a dry run): a Trello board's JSON, a Todoist backup (a ZIP or
//! one CSV file), a list of GitHub issues and a Markdown note, also pasted.
//! It never panics, and a 256 KB file is checked within a bounded time.

#![no_main]

mod common;

use std::time::{Duration, Instant};

use libfuzzer_sys::fuzz_target;
use serde_json::json;

/// Larger inputs are cut here: the readers' limits are tested elsewhere.
const MAX_LEN: usize = 256 * 1024;

fuzz_target!(|data: &[u8]| {
    let data = &data[..data.len().min(MAX_LEN)];
    // The first byte picks the import.
    let (pick, bytes) = match data.split_first() {
        Some((b, rest)) => (*b % 5, rest),
        None => (0, data),
    };
    let (op, name) = match pick {
        0 => ("transfer.import_trello", "board.json"),
        1 => ("transfer.import_todoist", "backup.zip"),
        2 => ("transfer.import_github", "issues.json"),
        _ => ("transfer.import_markdown", "note.md"),
    };
    let fixture = common::fixture();
    let mut input = json!({ "project": common::PROJECT, "dry_run": true });
    let path = if pick == 4 {
        input["text"] = json!(String::from_utf8_lossy(bytes));
        None
    } else {
        let path = common::write_input(name, bytes);
        input["path"] = json!(path.to_string_lossy());
        Some(path)
    };
    let started = Instant::now();
    let result = fixture.engine.call(&common::person(), op, input);
    let took = started.elapsed();
    if let Some(path) = path {
        common::remove(&path);
    }
    assert!(
        took < Duration::from_secs(10),
        "{} bytes took {took:?}",
        bytes.len()
    );
    if let Err(error) = result {
        assert!(!error.message.is_empty());
    }
});
