// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Git through MCP: agents read a project's git setting, scan its
//! repositories and list a task's commits with their web links, and start
//! and finish work on a task without any git part; they can't link a
//! repository.

#![allow(clippy::unwrap_used)]

mod common;

use common::{connect, lifecycles, text, workspace};
use gk_api::ops::common::Via;
use gk_engine::{Context, DeviceSettings, Engine, EngineConfig, Role};
use gk_git::scratch::ScratchRepo;
use serde_json::json;

#[tokio::test]
async fn agents_scan_list_commits_and_start_and_finish_work() {
    let (dir, mut options) = workspace();
    let repo = ScratchRepo::new(&dir.path().join("repo")).unwrap();
    repo.run(&["switch", "--quiet", "-c", "feature/TM-1-login"])
        .unwrap();
    let hash = repo.commit("a.txt", "TM-1 the form (#7)").unwrap();
    {
        // As the person, on this computer: the settings file the server reads.
        let mut config = EngineConfig::new(Role::Cli);
        config.device = DeviceSettings::File(options.settings_file.clone().unwrap());
        let engine = Engine::open(&options.layout().unwrap(), config).unwrap();
        let person = Context::user(Via::App);
        engine
            .call(
                &person,
                "project.create",
                json!({ "name": "Team", "key": "TM" }),
            )
            .unwrap();
        engine
            .call(
                &person,
                "task.create",
                json!({ "project": "TM", "title": "Login" }),
            )
            .unwrap();
        let linked = engine
            .call(
                &person,
                "git.repo_add",
                json!({
                    "project": "TM",
                    "path": repo.path().display().to_string(),
                    "web_kind": "gitea",
                    "web_base": "https://git.example.com/owner/repo",
                }),
            )
            .unwrap();
        assert_eq!(linked["repository"]["web"]["kind"], "gitea");
        engine.close();
    }
    let (_, mode, version, _) = lifecycles().remove(0);
    options.profile = gk_api::Profile::Standard;
    let c = connect(&options, mode, version, "Builder").await;

    let settings = c.call("get_git_settings", json!({ "project": "TM" })).await;
    assert_eq!(settings.is_error, Some(false), "{}", text(&settings));
    let settings = settings.structured_content.unwrap();
    assert_eq!(settings["template"], "{type}/{key}-{slug}");
    let scanned = c.call("scan_repositories", json!({})).await;
    assert_eq!(scanned.is_error, Some(false), "{}", text(&scanned));
    assert_eq!(scanned.structured_content.unwrap()["new_commits"], 1);

    let listed = c
        .call("list_commits", json!({ "task": "TM-1" }))
        .await
        .structured_content
        .unwrap();
    let commit = &listed["commits"][0];
    assert_eq!(commit["hash"], hash);
    assert_eq!(
        commit["url"],
        format!("https://git.example.com/owner/repo/commit/{hash}")
    );
    assert_eq!(
        commit["pulls"][0]["url"],
        "https://git.example.com/owner/repo/pulls/7"
    );
    assert_eq!(
        listed["branches"][0]["url"],
        "https://git.example.com/owner/repo/src/branch/feature/TM-1-login"
    );

    let started = c.call("start_task", json!({ "key": "TM-1" })).await;
    assert_eq!(started.is_error, Some(false), "{}", text(&started));
    let started = started.structured_content.unwrap();
    assert_eq!(started["claimed"], true);
    assert_eq!(started["task"]["status"]["name"], "In progress");
    assert!(
        started.get("timer").is_none(),
        "agents never start the timer"
    );
    assert_eq!(started["branch"], "task/TM-1-login");
    assert_eq!(listed["commits"][0]["repository_name"], "repo");
    let finished = c
        .call("finish_task", json!({ "key": "TM-1", "status": "Review" }))
        .await;
    assert_eq!(finished.is_error, Some(false), "{}", text(&finished));
    let finished = finished.structured_content.unwrap();
    assert!(finished.get("timer_stopped").is_none());
    assert_eq!(finished["task"]["status"]["name"], "Review");

    // Linking repositories is the person's: there is no tool for it.
    let tools = c.tool_names().await;
    for name in [
        "start_task",
        "finish_task",
        "list_commits",
        "scan_repositories",
    ] {
        assert!(tools.iter().any(|t| t == name), "{name}");
    }
    assert!(
        !tools
            .iter()
            .any(|t| t.contains("repositor") && t != "scan_repositories"),
        "{tools:?}"
    );
    c.close().await;
}
