// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Branch names against the cases the desktop app's TypeScript is tested
//! with too, so both give the same name.

#![allow(clippy::unwrap_used)]

use gk_git::{BranchParts, branch_name};
use serde_json::Value;

const CASES: &str = include_str!("../../../ui/src/data/branchNames.cases.json");

#[test]
fn branch_names_match_the_shared_cases() {
    let cases: Vec<Value> = serde_json::from_str(CASES).unwrap();
    assert!(cases.len() >= 10);
    for c in &cases {
        let got = branch_name(
            c["template"].as_str().unwrap(),
            BranchParts {
                key: c["key"].as_str().unwrap(),
                type_name: c["type"].as_str().unwrap(),
                title: c["title"].as_str().unwrap(),
            },
        );
        assert_eq!(got, c["branch"].as_str().unwrap(), "{c}");
    }
}
