// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Working-day calendars and automatic scheduling through MCP: an agent's
//! new due date moves the tasks after it on working days, as the agent's
//! own change; a pinned task refuses it; the agent reads the calendar, adds
//! a holiday, previews Reschedule all, and reads two projects on one
//! timeline.

#![allow(clippy::unwrap_used)]

mod common;

use common::{connect, lifecycles, open_as_person, text, workspace};
use serde_json::json;

#[tokio::test]
async fn an_agents_change_moves_dependents_on_working_days() {
    let (_dir, mut options) = workspace();
    {
        let (engine, person) = open_as_person(&options);
        for (op, input) in [
            ("project.create", json!({ "name": "Team", "key": "TM" })),
            ("project.create", json!({ "name": "Ops", "key": "ZZ" })),
            (
                "project.update",
                json!({ "project": "TM", "schedule_automatically": true }),
            ),
            (
                "holiday.add",
                json!({ "day": "2026-12-25", "name": "Christmas" }),
            ),
            (
                "task.create",
                json!({ "project": "TM", "title": "Design", "start_date": "2026-12-14", "due_date": "2026-12-18" }),
            ),
            (
                "task.create",
                json!({ "project": "TM", "title": "Build", "start_date": "2026-12-21", "due_date": "2026-12-22" }),
            ),
            (
                "task.create",
                json!({ "project": "ZZ", "title": "Ship", "start_date": "2027-01-04", "due_date": "2027-01-05" }),
            ),
            (
                "relation.add",
                json!({ "key": "TM-1", "kind": "blocks", "other": "TM-2" }),
            ),
            (
                "relation.add",
                json!({ "key": "TM-2", "kind": "blocks", "other": "ZZ-1" }),
            ),
        ] {
            engine.call(&person, op, input).unwrap();
        }
        engine.close();
    }
    let (_, mode, version, _) = lifecycles().remove(0);
    options.profile = gk_api::Profile::Standard;
    let c = connect(&options, mode, version, "Planner").await;

    let cal = c
        .call("get_work_calendar", json!({ "project": "TM" }))
        .await
        .structured_content
        .unwrap();
    assert_eq!(cal["schedule_automatically"], true, "{cal}");
    assert_eq!(cal["holidays"][0]["day"], "2026-12-25");

    let moved = c
        .call(
            "update_task",
            json!({ "key": "TM-1", "due_date": "2026-12-23" }),
        )
        .await;
    assert_eq!(moved.is_error, Some(false), "{}", text(&moved));
    let moved = moved.structured_content.unwrap();
    assert_eq!(moved["moved"][0]["key"], "TM-2", "{moved}");
    assert_eq!(moved["moved"][0]["due_date"], "2026-12-28");
    let task = c
        .call("get_task", json!({ "keys": ["TM-2"] }))
        .await
        .structured_content
        .unwrap();
    assert_eq!(task["items"][0]["start_date"], "2026-12-24");
    let feed = c
        .call("get_activity", json!({ "task": "TM-2" }))
        .await
        .structured_content
        .unwrap();
    assert_eq!(feed["items"][0]["moved_by_scheduling"], true, "{feed}");
    assert_eq!(feed["items"][0]["actor"]["name"], "Planner");

    // Pinned, it refuses the next move.
    let pinned = c
        .call("update_task", json!({ "key": "TM-2", "pinned": true }))
        .await;
    assert_eq!(pinned.is_error, Some(false), "{}", text(&pinned));
    let refused = c
        .call(
            "update_task",
            json!({ "key": "TM-1", "due_date": "2026-12-28" }),
        )
        .await;
    assert_eq!(refused.is_error, Some(true));
    assert!(text(&refused).contains("TM-2"), "{}", text(&refused));

    let added = c
        .call(
            "add_holiday",
            json!({ "project": "TM", "day": "2026-12-31", "name": "Year end" }),
        )
        .await;
    assert_eq!(added.is_error, Some(false), "{}", text(&added));
    let preview = c
        .call(
            "reschedule_project",
            json!({ "project": "TM", "dry_run": true }),
        )
        .await;
    assert_eq!(preview.is_error, Some(false), "{}", text(&preview));

    let both = c
        .call("get_schedule", json!({ "projects": ["TM", "ZZ"] }))
        .await
        .structured_content
        .unwrap();
    assert_eq!(both["projects"].as_array().unwrap().len(), 2, "{both}");
    assert_eq!(both["dependencies"].as_array().unwrap().len(), 2);
    c.close().await;
}
