// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Local git repositories and the commits that mention tasks, over a real
//! workspace and throwaway repositories made by the tests: linking a
//! repository (the person only), scanning it again and again, the query
//! terms `has:commits` and `commit:`, web links, the "commit mentions
//! task" automation trigger, and starting and finishing work on a task in
//! one change.

#![allow(clippy::unwrap_used)]

use std::path::Path;

use gk_api::ErrorCode;
use gk_api::ops::common::Via;
use gk_engine::{Context, DeviceSettings, Engine, EngineConfig, Role, SessionStart};
use gk_git::scratch::ScratchRepo;
use gk_store::WorkspaceLayout;
use serde_json::{Value, json};
use tempfile::TempDir;

/// The workspace in `dir`, as a computer whose own settings file is
/// `settings` sees it.
fn open_on(dir: &Path, settings: &Path) -> Engine {
    let mut config = EngineConfig::new(Role::App);
    config.time_zone = Some("UTC".to_owned());
    config.device = DeviceSettings::File(settings.to_owned());
    Engine::open(&WorkspaceLayout::new(dir.join("Personal")), config).unwrap()
}

fn open(dir: &Path) -> Engine {
    open_on(dir, &dir.join("this-computer.json"))
}

fn me() -> Context {
    Context::user(Via::App)
}

fn call(e: &Engine, op: &str, input: Value) -> Value {
    e.call(&me(), op, input)
        .unwrap_or_else(|err| panic!("{op}: {err:?}"))
}

fn fail(e: &Engine, op: &str, input: Value) -> gk_api::OpError {
    e.call(&me(), op, input).expect_err(op)
}

fn task(e: &Engine, title: &str) -> String {
    call(e, "task.create", json!({ "project": "TM", "title": title }))["task"]["key"]
        .as_str()
        .unwrap()
        .to_owned()
}

fn found(e: &Engine, query: &str) -> Vec<String> {
    call(e, "task.search", json!({ "query": query, "limit": 200 }))["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["key"].as_str().unwrap().to_owned())
        .collect()
}

fn subjects(list: &Value) -> Vec<String> {
    list["commits"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["subject"].as_str().unwrap().to_owned())
        .collect()
}

/// A workspace with project TM and tasks TM-1 to TM-3, and a repository.
fn setup() -> (TempDir, Engine, ScratchRepo) {
    let dir = TempDir::new().unwrap();
    let e = open(dir.path());
    call(&e, "project.create", json!({ "name": "Team", "key": "TM" }));
    for title in ["Login form", "Search", "Export"] {
        task(&e, title);
    }
    let repo = ScratchRepo::new(&dir.path().join("repo")).unwrap();
    (dir, e, repo)
}

fn link(e: &Engine, repo: &ScratchRepo) -> Value {
    call(
        e,
        "git.repo_add",
        json!({ "project": "TM", "path": repo.path().display().to_string() }),
    )["repository"]
        .clone()
}

fn scan(e: &Engine) -> Value {
    call(e, "git.scan", json!({ "project": "TM" }))
}

#[test]
fn commits_that_mention_a_task_are_found_and_rescans_add_only_new_ones() {
    let (_dir, e, repo) = setup();
    repo.commit("a.txt", "TM-1 start the login form").unwrap();
    repo.commit("a.txt", "Unrelated work").unwrap();
    repo.run(&["switch", "--quiet", "-c", "feature/TM-1-login-form"])
        .unwrap();
    let second = repo
        .commit("a.txt", "Validate the fields\n\nTask: tm-1\nRefs TM-2")
        .unwrap();
    let linked = link(&e, &repo);
    assert_eq!(linked["commits"], 0);
    assert!(linked.get("scanned_at").is_none());

    let first = scan(&e);
    assert_eq!(first["new_commits"], 2, "{first}");
    assert_eq!(first["items"][0]["commits"], 2);
    let one = call(&e, "git.commits", json!({ "task": "TM-1" }));
    assert_eq!(
        subjects(&one),
        ["Validate the fields", "TM-1 start the login form"]
    );
    assert_eq!(one["total"], 2);
    let newest = &one["commits"][0];
    assert_eq!(newest["hash"], second);
    assert_eq!(newest["short_hash"], &second[..10]);
    assert_eq!(newest["author"], "Ada Tester");
    assert_eq!(newest["branches"], json!(["feature/TM-1-login-form"]));
    assert!(newest.get("url").is_none(), "no web home, no links");
    assert_eq!(
        one["commits"][1]["branches"],
        json!(["feature/TM-1-login-form", "main"])
    );
    assert_eq!(
        subjects(&call(&e, "git.commits", json!({ "task": "TM-2" }))).len(),
        1
    );

    // Nothing new: nothing added.
    assert_eq!(scan(&e)["new_commits"], 0);
    repo.commit("a.txt", "Fix TM-3 export").unwrap();
    let again = scan(&e);
    assert_eq!(again["new_commits"], 1);
    assert_eq!(again["items"][0]["commits"], 3);
    assert_eq!(found(&e, "has:commits"), ["TM-1", "TM-2", "TM-3"]);
    assert_eq!(
        found(&e, &format!("commit:{}", &second[..7])),
        ["TM-1", "TM-2"]
    );
    assert!(found(&e, "commit:abcdef0").is_empty());
    let err = fail(&e, "task.search", json!({ "query": "commit:xyz" }));
    assert_eq!(err.code, ErrorCode::Invalid);

    // Unlinking forgets what was read; undo links it again, without them.
    let id = linked["id"].as_str().unwrap();
    let removed = call(
        &e,
        "git.repo_remove",
        json!({ "project": "TM", "repository": id }),
    );
    assert_eq!(removed["removed"], true);
    assert!(found(&e, "has:commits").is_empty());
    assert!(subjects(&call(&e, "git.commits", json!({ "task": "TM-1" }))).is_empty());
    call(&e, "history.undo", json!({}));
    let back = call(&e, "git.get", json!({ "project": "TM" }));
    assert_eq!(back["repositories"].as_array().unwrap().len(), 1);
    assert_eq!(scan(&e)["new_commits"], 3);
}

#[test]
fn a_task_branch_and_its_web_links_come_from_the_template_and_the_web_home() {
    let (_dir, e, repo) = setup();
    repo.commit("a.txt", "First").unwrap();
    repo.run(&["remote", "add", "origin", "git@codeberg.org:owner/repo.git"])
        .unwrap();
    repo.run(&["switch", "--quiet", "-c", "feature/TM-1-login-form"])
        .unwrap();
    let hash = repo.commit("a.txt", "TM-1 the form (#12)").unwrap();
    let linked = link(&e, &repo);
    assert_eq!(
        linked["suggested_web_base"], "https://codeberg.org/owner/repo",
        "suggested from origin, read locally"
    );
    assert!(linked.get("web").is_none(), "only suggested, not set");
    scan(&e);
    let id = linked["id"].as_str().unwrap();
    call(
        &e,
        "git.repo_update",
        json!({
            "project": "TM",
            "repository": id,
            "web_kind": "forgejo",
            "web_base": "https://codeberg.org/owner/repo.git/",
        }),
    );
    let list = call(&e, "git.commits", json!({ "task": "TM-1" }));
    let c = &list["commits"][0];
    assert_eq!(
        c["url"],
        format!("https://codeberg.org/owner/repo/commit/{hash}")
    );
    assert_eq!(
        c["pulls"],
        json!([{ "number": 12, "url": "https://codeberg.org/owner/repo/pulls/12" }])
    );
    assert_eq!(list["branch"], "task/TM-1-login-form");
    let branches = list["branches"].as_array().unwrap();
    assert_eq!(branches[0]["name"], "feature/TM-1-login-form");
    assert_eq!(branches[0]["exists"], true);
    assert_eq!(
        branches[0]["url"],
        "https://codeberg.org/owner/repo/src/branch/feature/TM-1-login-form"
    );
    assert_eq!(
        branches[0]["compare_url"],
        "https://codeberg.org/owner/repo/compare/main...feature/TM-1-login-form"
    );
    assert_eq!(branches[1]["name"], "task/TM-1-login-form");
    assert_eq!(branches[1]["exists"], false);

    // The project's own template.
    let err = fail(
        &e,
        "git.branch_template",
        json!({ "project": "TM", "template": "{type}/{slug}" }),
    );
    assert_eq!(err.details["message_id"], "git-template");
    call(
        &e,
        "git.branch_template",
        json!({ "project": "TM", "template": "work/{key}" }),
    );
    assert_eq!(
        call(&e, "git.commits", json!({ "task": "TM-1" }))["branch"],
        "work/TM-1"
    );
    call(&e, "history.undo", json!({}));
    let settings = call(&e, "git.get", json!({ "project": "TM" }));
    assert!(settings.get("branch_template").is_none());
    assert_eq!(settings["template"], "{type}/{key}-{slug}");

    // A web home needs both parts, and only web addresses.
    for (input, field) in [
        (
            json!({ "web_base": "https://h/o/r", "clear": ["web"] }),
            "web_kind",
        ),
        (
            json!({ "web_kind": "gitea", "web_base": "javascript:alert(1)" }),
            "web_base",
        ),
    ] {
        let mut input = input;
        input["project"] = json!("TM");
        input["repository"] = json!(id);
        let err = fail(&e, "git.repo_update", input);
        assert_eq!(err.code, ErrorCode::Invalid, "{err:?}");
        assert_eq!(err.details["path"], field, "{err:?}");
    }
    call(
        &e,
        "git.repo_update",
        json!({ "project": "TM", "repository": id, "clear": ["web"] }),
    );
    let list = call(&e, "git.commits", json!({ "task": "TM-1" }));
    assert!(list["commits"][0].get("url").is_none());
}

#[test]
fn only_the_person_links_repositories() {
    let (_dir, e, repo) = setup();
    let session = e
        .start_session(&SessionStart {
            name: "Test agent".into(),
            client_id: None,
            client_version: None,
            profile: gk_api::Profile::Full,
        })
        .unwrap();
    let agent = Context::agent("Test agent", session, gk_api::Profile::Full);
    let err = e
        .call(
            &agent,
            "git.repo_add",
            json!({ "project": "TM", "path": repo.path().display().to_string() }),
        )
        .expect_err("agents can't link repositories");
    assert_eq!(err.code, ErrorCode::Forbidden, "{err:?}");
    // A folder that is not a repository is refused.
    let plain = repo.path().parent().unwrap().join("plain");
    std::fs::create_dir_all(&plain).unwrap();
    let err = fail(
        &e,
        "git.repo_add",
        json!({ "project": "TM", "path": plain.display().to_string() }),
    );
    assert_eq!(err.details["message_id"], "git-not-a-repository", "{err:?}");
    // The same repository twice is refused, also through a folder inside.
    std::fs::create_dir_all(repo.path().join("sub")).unwrap();
    link(&e, &repo);
    let err = fail(
        &e,
        "git.repo_add",
        json!({ "project": "TM", "path": repo.path().join("sub").display().to_string() }),
    );
    assert_eq!(err.code, ErrorCode::Conflict, "{err:?}");
    // Agents can read the setting and scan.
    let read = e
        .call(&agent, "git.get", json!({ "project": "TM" }))
        .unwrap();
    assert_eq!(read["repositories"].as_array().unwrap().len(), 1);
    e.call(&agent, "git.scan", json!({})).unwrap();
}

#[test]
fn a_commit_mentioning_a_task_with_a_keyword_can_move_it() {
    let (_dir, e, repo) = setup();
    repo.commit("a.txt", "fixes TM-2 before the rule").unwrap();
    link(&e, &repo);
    call(
        &e,
        "automation.create",
        json!({
            "project": "TM",
            "name": "Fixed by a commit",
            "trigger": { "on": "commit_mentioned", "keywords": ["fixes", "closes"] },
            "actions": [{ "kind": "move_to_status", "status": "Done" }],
        }),
    );
    let status = |key: &str| {
        call(&e, "task.get", json!({ "keys": [key] }))["items"][0]["status"]["name"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    // The first scan reads old history and sets nothing off.
    repo.commit("a.txt", "Closes TM-3").unwrap();
    scan(&e);
    assert_eq!(status("TM-2"), "Backlog");
    assert_eq!(status("TM-3"), "Backlog");
    repo.commit("a.txt", "Work on TM-1").unwrap();
    repo.commit("a.txt", "Fixes: tm-2").unwrap();
    scan(&e);
    assert_eq!(status("TM-1"), "Backlog", "no keyword, no move");
    assert_eq!(status("TM-2"), "Done");
    let runs = call(
        &e,
        "automation.runs",
        json!({ "rule": "Fixed by a commit", "project": "TM" }),
    );
    assert_eq!(runs["items"][0]["trigger"], "commit_mentioned");
    // Keywords belong to this trigger only.
    let err = fail(
        &e,
        "automation.create",
        json!({
            "project": "TM",
            "name": "Wrong",
            "trigger": { "on": "comment_added", "keywords": ["fixes"] },
            "actions": [{ "kind": "move_to_status", "status": "Done" }],
        }),
    );
    assert_eq!(err.code, ErrorCode::Invalid);
}

#[test]
fn starting_and_finishing_work_is_one_change_each() {
    let (_dir, e, _repo) = setup();
    let started = call(&e, "task.start", json!({ "key": "TM-1" }));
    assert_eq!(started["task"]["status"]["name"], "In progress");
    assert_eq!(started["timer"]["task"]["key"], "TM-1");
    assert_eq!(started["branch"], "task/TM-1-login-form");
    assert!(started.get("claimed").is_none(), "the person doesn't claim");
    // Starting another task stops the first timer.
    let other = call(
        &e,
        "task.start",
        json!({ "key": "TM-2", "no_status": true }),
    );
    assert_eq!(other["timer"]["task"]["key"], "TM-2");
    assert_eq!(other["task"]["status"]["name"], "Backlog");
    call(&e, "history.undo", json!({}));
    let timer = call(&e, "timer.get", json!({}));
    assert_eq!(
        timer["timer"]["task"]["key"], "TM-1",
        "undo gives TM-1 its timer back"
    );

    let finished = call(&e, "task.finish", json!({ "key": "TM-1" }));
    assert_eq!(finished["task"]["status"]["name"], "Done");
    assert_eq!(finished["timer_stopped"], true);
    assert!(call(&e, "timer.get", json!({})).get("timer").is_none());
    call(&e, "history.undo", json!({}));
    let back = call(&e, "task.get", json!({ "keys": ["TM-1"] }));
    assert_eq!(back["items"][0]["status"]["name"], "In progress");
    assert_eq!(
        call(&e, "timer.get", json!({}))["timer"]["task"]["key"],
        "TM-1"
    );
    let review = call(
        &e,
        "task.finish",
        json!({ "key": "TM-1", "status": "Review", "no_timer": true }),
    );
    assert_eq!(review["task"]["status"]["name"], "Review");
    assert!(review.get("timer_stopped").is_none());

    // A status rule that refuses stops all of it.
    call(
        &e,
        "rules.update",
        json!({ "project": "TM", "statuses": [
            { "status": "In progress", "rules": { "required": ["estimate"] } }
        ] }),
    );
    let err = fail(&e, "task.start", json!({ "key": "TM-3" }));
    assert_eq!(err.details["message_id"], "rule-required");
    assert_eq!(
        call(&e, "timer.get", json!({}))["timer"]["task"]["key"],
        "TM-1",
        "the timer didn't move"
    );
}

#[test]
fn an_agent_starting_a_task_claims_it() {
    let (_dir, e, _repo) = setup();
    let session = e
        .start_session(&SessionStart {
            name: "Test agent".into(),
            client_id: None,
            client_version: None,
            profile: gk_api::Profile::Standard,
        })
        .unwrap();
    let agent = Context::agent("Test agent", session, gk_api::Profile::Standard);
    // The person's timer runs on TM-1.
    call(&e, "timer.start", json!({ "key": "TM-1" }));
    let started = e
        .call(&agent, "task.start", json!({ "key": "TM-2" }))
        .unwrap();
    assert_eq!(started["claimed"], true);
    assert_eq!(started["task"]["status"]["name"], "In progress");
    assert_eq!(started["task"]["claim"]["agent"], "Test agent");
    assert!(
        started.get("timer").is_none(),
        "an agent never starts the timer"
    );
    assert_eq!(
        call(&e, "timer.get", json!({}))["timer"]["task"]["key"],
        "TM-1",
        "the person's timer runs on"
    );
    // Finishing doesn't touch it either, even on the timer's own task.
    let finished = e
        .call(
            &agent,
            "task.finish",
            json!({ "key": "TM-1", "status": "Review" }),
        )
        .unwrap();
    assert!(finished.get("timer_stopped").is_none());
    assert_eq!(
        call(&e, "timer.get", json!({}))["timer"]["task"]["key"],
        "TM-1"
    );
}

#[test]
fn folders_are_this_computers_and_another_computer_never_reads_them() {
    let (dir, e, repo) = setup();
    repo.commit("a.txt", "TM-1 the form").unwrap();
    let linked = link(&e, &repo);
    assert_eq!(linked["name"], "repo");
    assert_eq!(linked["path"], repo.path().display().to_string());
    assert_eq!(scan(&e)["new_commits"], 1);
    e.close();
    // The folder is in this computer's settings, not in the workspace.
    let mine = std::fs::read_to_string(dir.path().join("this-computer.json")).unwrap();
    assert!(mine.contains("git_repositories"), "{mine}");
    assert!(mine.contains(&repo.path().display().to_string()));

    // Another computer: the link, its name and the commits read are shared;
    // the folder is not, and nothing is read from it.
    let other = open_on(dir.path(), &dir.path().join("other-computer.json"));
    let settings = call(&other, "git.get", json!({ "project": "TM" }));
    let shared = &settings["repositories"][0];
    assert_eq!(shared["name"], "repo");
    assert!(shared.get("path").is_none(), "{shared}");
    assert_eq!(shared["commits"], 1);
    repo.commit("a.txt", "TM-1 more").unwrap();
    let scanned = call(&other, "git.scan", json!({}));
    assert_eq!(scanned["new_commits"], 0);
    assert_eq!(
        scanned["items"][0]["error"],
        "It has no folder on this computer: choose one to read it here."
    );
    let list = call(&other, "git.commits", json!({ "task": "TM-1" }));
    assert_eq!(list["commits"][0]["repository_name"], "repo");
    // Given a folder there, it reads it.
    let id = shared["id"].as_str().unwrap();
    call(
        &other,
        "git.repo_update",
        json!({ "project": "TM", "repository": id, "path": repo.path().display().to_string() }),
    );
    assert_eq!(call(&other, "git.scan", json!({}))["new_commits"], 1);
    other.close();
}
