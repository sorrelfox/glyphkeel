// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Scanning linked repositories on a computer without git. Every git
//! command of this test process finds `git` only in a folder of the test's
//! own, so taking it away from there is git being uninstalled. In a process
//! of its own: the other git tests need git.

#![cfg(unix)]
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use gk_api::ops::common::Via;
use gk_engine::{Context, DeviceSettings, Engine, EngineConfig, Role};
use gk_git::Git;
use gk_git::scratch::ScratchRepo;
use gk_store::WorkspaceLayout;
use serde_json::{Value, json};
use tempfile::TempDir;

/// The real git program, from this process's `PATH`.
fn real_git() -> PathBuf {
    let path = std::env::var_os("PATH").unwrap();
    std::env::split_paths(&path)
        .map(|dir| dir.join("git"))
        .find(|git| git.is_file())
        .expect("git on the PATH")
}

fn call(e: &Engine, op: &str, input: Value) -> Value {
    e.call(&Context::user(Via::App), op, input)
        .unwrap_or_else(|err| panic!("{op}: {err:?}"))
}

fn link(e: &Engine, repo: &Path) {
    call(
        e,
        "git.repo_add",
        json!({ "project": "TM", "path": repo.display().to_string() }),
    );
}

#[test]
fn a_scan_without_git_says_so_once_and_reads_again_when_git_is_back() {
    let dir = TempDir::new().unwrap();
    let bin = dir.path().join("bin");
    std::fs::create_dir(&bin).unwrap();
    let git = bin.join("git");
    std::os::unix::fs::symlink(real_git(), &git).unwrap();
    assert!(
        Git::set_environment(vec![
            ("PATH".to_owned(), bin.display().to_string()),
            ("GIT_CONFIG_GLOBAL".to_owned(), "/dev/null".to_owned()),
            ("GIT_CONFIG_NOSYSTEM".to_owned(), "1".to_owned()),
        ]),
        "the first to set git's environment"
    );

    let mut config = EngineConfig::new(Role::App);
    config.time_zone = Some("UTC".to_owned());
    config.device = DeviceSettings::File(dir.path().join("this-computer.json"));
    let e = Engine::open(&WorkspaceLayout::new(dir.path().join("Personal")), config).unwrap();
    call(&e, "project.create", json!({ "name": "Team", "key": "TM" }));
    call(
        &e,
        "task.create",
        json!({ "project": "TM", "title": "Login" }),
    );
    let one = ScratchRepo::new(&dir.path().join("one")).unwrap();
    let two = ScratchRepo::new(&dir.path().join("two")).unwrap();
    one.commit("a.txt", "TM-1 start").unwrap();
    link(&e, one.path());
    link(&e, two.path());
    let scan = call(&e, "git.scan", json!({}));
    assert_eq!(scan["new_commits"], 1);
    assert!(scan.get("git_missing").is_none(), "{scan}");

    // Git is uninstalled.
    std::fs::remove_file(&git).unwrap();
    let scan = call(&e, "git.scan", json!({}));
    assert_eq!(scan["git_missing"], true, "{scan}");
    let items = scan["items"].as_array().unwrap();
    assert_eq!(items.len(), 2);
    for item in items {
        let error = item["error"].as_str().unwrap();
        assert!(error.starts_with("Git could not be started"), "{error}");
        assert_eq!(item["new_commits"], 0);
    }
    assert_eq!(items[0]["commits"], 1, "what was read stays");
    let settings = call(&e, "git.get", json!({ "project": "TM" }));
    let error = settings["repositories"][0]["scan_error"].as_str().unwrap();
    assert!(error.starts_with("Git could not be started"), "{error}");

    // Installed again: the next scan reads, and the error is gone.
    std::os::unix::fs::symlink(real_git(), &git).unwrap();
    one.commit("a.txt", "TM-1 more").unwrap();
    let scan = call(&e, "git.scan", json!({}));
    assert!(scan.get("git_missing").is_none(), "{scan}");
    assert_eq!(scan["new_commits"], 1);
    assert!(scan["items"][0].get("error").is_none(), "{scan}");
}
