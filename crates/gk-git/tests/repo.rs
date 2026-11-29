// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! The git commands over throwaway repositories made by the tests.

#![allow(clippy::unwrap_used)]

use gk_git::scratch::ScratchRepo;
use gk_git::web_base_from_remote;

#[test]
fn new_commits_are_read_once_from_every_local_branch() {
    let dir = tempfile::tempdir().unwrap();
    let repo = ScratchRepo::new(&dir.path().join("r")).unwrap();
    let git = repo.git();
    let first = repo.commit("a.txt", "TM-1 first").unwrap();
    repo.run(&["switch", "--quiet", "-c", "feature/TM-2-x"])
        .unwrap();
    let second = repo.commit("b.txt", "Second\n\nTask: TM-2").unwrap();
    let all = git.new_commits(&[]).unwrap();
    let hashes: Vec<&str> = all.iter().map(|c| c.hash.as_str()).collect();
    assert_eq!(hashes, [second.as_str(), first.as_str()], "newest first");
    assert_eq!(all[0].subject(), "Second");
    assert_eq!(all[0].message, "Second\n\nTask: TM-2");
    assert_eq!(all[0].author, "Ada Tester");
    assert!(all[0].committed_at > 1_000_000_000_000);

    let tips: Vec<String> = git.branches().unwrap().into_values().collect();
    assert!(git.new_commits(&tips).unwrap().is_empty(), "nothing new");
    let third = repo.commit("b.txt", "Third").unwrap();
    let new = git.new_commits(&tips).unwrap();
    assert_eq!(new.len(), 1);
    assert_eq!(new[0].hash, third);
    // A tip that no longer exists is ignored.
    let gone = "0123456789abcdef0123456789abcdef01234567".to_owned();
    assert_eq!(git.new_commits(&[gone, third.clone()]).unwrap().len(), 0);

    let branches = git.branches().unwrap();
    assert_eq!(branches.get("feature/TM-2-x"), Some(&third));
    assert_eq!(branches.get("main"), Some(&first));
    assert_eq!(git.reachable("main").unwrap(), [first]);
}

#[test]
fn branches_are_made_switched_and_guarded() {
    let dir = tempfile::tempdir().unwrap();
    let repo = ScratchRepo::new(&dir.path().join("r")).unwrap();
    let git = repo.git();
    assert!(git.new_commits(&[]).unwrap().is_empty(), "no commits yet");
    repo.commit("a.txt", "First").unwrap();
    assert_eq!(git.current_branch().unwrap().as_deref(), Some("main"));
    assert_eq!(git.default_branch().unwrap().as_deref(), Some("main"));
    assert!(!git.branch_exists("feature/TM-1-x").unwrap());
    git.switch("feature/TM-1-x", true).unwrap();
    assert!(git.branch_exists("feature/TM-1-x").unwrap());
    assert_eq!(
        git.current_branch().unwrap().as_deref(),
        Some("feature/TM-1-x")
    );
    assert!(!git.has_uncommitted_changes().unwrap());
    std::fs::write(repo.path().join("untracked.txt"), "x").unwrap();
    assert!(
        !git.has_uncommitted_changes().unwrap(),
        "untracked files don't count"
    );
    std::fs::write(repo.path().join("a.txt"), "changed").unwrap();
    assert!(git.has_uncommitted_changes().unwrap());
    assert!(git.valid_branch_name("feature/TM-1-x").unwrap());
    assert!(!git.valid_branch_name("bad..name").unwrap());
    let top = git.toplevel().unwrap();
    assert_eq!(
        top.canonicalize().unwrap(),
        repo.path().canonicalize().unwrap()
    );
    assert!(git.hooks_dir().unwrap().ends_with("hooks"));
}

#[test]
fn the_origin_remote_suggests_a_web_address_without_contacting_it() {
    let dir = tempfile::tempdir().unwrap();
    let repo = ScratchRepo::new(&dir.path().join("r")).unwrap();
    let git = repo.git();
    assert_eq!(git.remote_url("origin").unwrap(), None);
    repo.run(&["remote", "add", "origin", "git@codeberg.org:owner/repo.git"])
        .unwrap();
    let url = git.remote_url("origin").unwrap().unwrap();
    assert_eq!(
        web_base_from_remote(&url).as_deref(),
        Some("https://codeberg.org/owner/repo")
    );
    git.set_config("glyphkeel.keyStyle", "prefix").unwrap();
    assert_eq!(
        git.config("glyphkeel.keyStyle").unwrap().as_deref(),
        Some("prefix")
    );
}
