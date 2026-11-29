// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Working with git from the command line, in throwaway repositories made
//! by the tests: the commit-message hook (installing it beside a hook that
//! was there, commits on branches with and without a task key, merges,
//! squashes and amends, removing it again), `glyphkeel start`, `done` and
//! `stop`, scanning and the links of a task.
//!
//! Git never reads the person's own configuration here: every git command
//! runs with a temporary home, no global or system configuration, and the
//! test author.

#![allow(clippy::unwrap_used)]

mod common;

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use common::{Workspace, code, stderr, stdout};
use serde_json::Value;

/// A workspace with project TM and tasks TM-1 to TM-3, and an empty
/// repository with one commit on `main`.
struct Setup {
    ws: Workspace,
    repo: PathBuf,
}

fn isolate(cmd: &mut Command, ws: &Workspace) {
    cmd.env("HOME", ws.home())
        .env(
            "GIT_CONFIG_GLOBAL",
            if cfg!(windows) { "NUL" } else { "/dev/null" },
        )
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_AUTHOR_NAME", "Ada Tester")
        .env("GIT_AUTHOR_EMAIL", "ada@example.org")
        .env("GIT_COMMITTER_NAME", "Ada Tester")
        .env("GIT_COMMITTER_EMAIL", "ada@example.org")
        .env("GIT_EDITOR", "true")
        .env(
            gk_store::DATA_DIR_ENV,
            ws.home().join("data").join("glyphkeel"),
        )
        .env(
            gk_store::CONFIG_DIR_ENV,
            ws.home().join("config").join("glyphkeel"),
        )
        .env("LANG", "C.UTF-8")
        .env("NO_COLOR", "1")
        .env_remove("LANGUAGE")
        .env_remove("LC_ALL")
        .env_remove("GLYPHKEEL_WORKSPACE");
}

impl Setup {
    fn new() -> Self {
        let ws = Workspace::new();
        ws.ok(&["project", "create", "--name", "Team", "--key", "TM"]);
        for title in ["Login form", "Search", "Export"] {
            ws.ok(&["-q", "task", "create", "--project", "TM", "--title", title]);
        }
        let repo = ws.home().join("repo");
        std::fs::create_dir_all(&repo).unwrap();
        let s = Self { ws, repo };
        s.git(&["init", "--quiet", "--initial-branch=main"]);
        s.git(&["config", "commit.gpgsign", "false"]);
        s.commit("First");
        s
    }

    fn git_out(&self, args: &[&str]) -> Output {
        let mut cmd = Command::new("git");
        isolate(&mut cmd, &self.ws);
        cmd.current_dir(&self.repo).args(args).output().unwrap()
    }

    fn git(&self, args: &[&str]) -> String {
        let out = self.git_out(args);
        assert!(out.status.success(), "git {args:?}: {}", stderr(&out));
        stdout(&out)
    }

    /// Commits a change with `message` (the hooks run) and returns the
    /// message git kept.
    fn commit(&self, message: &str) -> String {
        self.commit_to("notes.txt", message)
    }

    fn commit_to(&self, name: &str, message: &str) -> String {
        let file = self.repo.join(name);
        let mut text = std::fs::read_to_string(&file).unwrap_or_default();
        text.push_str(message);
        text.push('\n');
        std::fs::write(&file, text).unwrap();
        self.git(&["add", name]);
        self.git(&["commit", "--quiet", "-m", message]);
        self.last_message()
    }

    fn last_message(&self) -> String {
        self.git(&["log", "-1", "--format=%B"])
            .trim_end()
            .to_owned()
    }

    /// Runs `glyphkeel --workspace <ws> --tz UTC <args>` in the repository.
    fn run(&self, args: &[&str]) -> Output {
        let mut cmd = common::glyphkeel(self.ws.home());
        isolate(&mut cmd, &self.ws);
        cmd.current_dir(&self.repo)
            .arg("--workspace")
            .arg(self.ws.path())
            .args(["--tz", "UTC"])
            .args(args);
        cmd.output().unwrap()
    }

    fn ok(&self, args: &[&str]) -> String {
        let out = self.run(args);
        assert_eq!(code(&out), 0, "{args:?}: {}", stderr(&out));
        stdout(&out)
    }

    fn json(&self, args: &[&str]) -> Value {
        let mut all = vec!["--json"];
        all.extend_from_slice(args);
        serde_json::from_str(&self.ok(&all)).unwrap()
    }

    fn hooks(&self) -> PathBuf {
        self.repo.join(".git").join("hooks")
    }

    fn status(&self, key: &str) -> String {
        self.ws.json(&["task", "show", key])["items"][0]["status"]["name"]
            .as_str()
            .unwrap()
            .to_owned()
    }
}

fn write_hook(path: &Path, body: &str) {
    std::fs::write(path, body).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
}

#[test]
fn the_hook_adds_the_branch_task_key_once_and_only_on_task_branches() {
    let s = Setup::new();
    let installed = s.json(&["git", "install-hooks"]);
    assert_eq!(installed["hooks"][0]["result"], "new");
    let hook = std::fs::read_to_string(s.hooks().join("prepare-commit-msg")).unwrap();
    assert!(
        hook.contains("glyphkeel-hook: prepare-commit-msg"),
        "{hook}"
    );
    assert!(
        hook.contains("uninstall-hooks"),
        "the hook says how to remove it"
    );

    // On main, no key.
    assert_eq!(s.commit("Plain work"), "Plain work");
    s.git(&["switch", "--quiet", "-c", "feat/tm-2-search"]);
    assert_eq!(
        s.commit("Add the search box"),
        "Add the search box\n\nTask: TM-2"
    );
    // Already there: not again.
    assert_eq!(s.commit("TM-2: tidy up"), "TM-2: tidy up");
    // A key of no project in the workspace is not a task.
    s.git(&["switch", "--quiet", "-c", "feature/XY-9-other"]);
    assert_eq!(s.commit("Other work"), "Other work");
    // A task that doesn't exist is not a task either.
    s.git(&["switch", "--quiet", "-c", "feature/TM-99-nope"]);
    assert_eq!(s.commit("Nope"), "Nope");

    // The prefix style, set in the repository's git configuration.
    s.ok(&["git", "install-hooks", "--prefix"]);
    assert_eq!(s.git(&["config", "glyphkeel.keyStyle"]).trim(), "prefix");
    s.git(&["switch", "--quiet", "feat/tm-2-search"]);
    assert_eq!(s.commit("Fix the box"), "TM-2 Fix the box");
    s.ok(&["git", "install-hooks", "--trailer", "Refs"]);
    assert_eq!(s.commit("More"), "More\n\nRefs: TM-2");
}

#[test]
fn an_empty_message_is_still_aborted_by_git() {
    let s = Setup::new();
    s.ok(&["git", "install-hooks"]);
    s.git(&["switch", "--quiet", "-c", "feature/TM-1-login-form"]);
    std::fs::write(s.repo.join("notes.txt"), "changed").unwrap();
    s.git(&["add", "notes.txt"]);
    // The editor (`true`) leaves git's template as it is: comments only.
    let out = s.git_out(&["commit", "--quiet"]);
    assert!(!out.status.success(), "an empty commit is aborted");
    assert!(
        stderr(&out).contains("empty commit message"),
        "{}",
        stderr(&out)
    );
    // So is a message of white space only.
    let out = s.git_out(&["commit", "--quiet", "-m", "   "]);
    assert!(!out.status.success(), "{}", stderr(&out));
    assert_eq!(s.last_message(), "First", "nothing was committed");
    for style in [
        &["git", "install-hooks", "--prefix"][..],
        &["git", "install-hooks", "--trailer", "Refs"],
    ] {
        s.ok(style);
        assert!(!s.git_out(&["commit", "--quiet"]).status.success());
    }
}

#[test]
fn merges_squashes_and_amends_behave() {
    let s = Setup::new();
    s.ok(&["git", "install-hooks"]);
    s.git(&["switch", "--quiet", "-c", "other"]);
    s.commit_to("side.txt", "Side work");
    s.git(&["switch", "--quiet", "main"]);
    s.git(&["switch", "--quiet", "-c", "feature/TM-1-login-form"]);
    assert_eq!(s.commit("Start"), "Start\n\nTask: TM-1");

    // Amending with a new message gets the key; amending without one
    // keeps the message, which has it.
    s.git(&["commit", "--quiet", "--amend", "-m", "Reworded"]);
    assert_eq!(s.last_message(), "Reworded\n\nTask: TM-1");
    s.git(&["commit", "--quiet", "--amend", "--no-edit"]);
    assert_eq!(s.last_message(), "Reworded\n\nTask: TM-1");

    // A merge's message is left as git wrote it.
    s.git(&["merge", "--quiet", "--no-ff", "--no-edit", "other"]);
    assert_eq!(
        s.last_message(),
        "Merge branch 'other' into feature/TM-1-login-form"
    );

    // A squash gets the key of the branch it lands on.
    s.git(&["switch", "--quiet", "-c", "more", "main"]);
    s.commit_to("more.txt", "Squashed part");
    s.git(&["switch", "--quiet", "feature/TM-1-login-form"]);
    s.git(&["merge", "--quiet", "--squash", "more"]);
    s.git(&["commit", "--quiet", "--no-edit"]);
    let squashed = s.last_message();
    assert!(squashed.ends_with("Task: TM-1"), "{squashed}");
    assert_eq!(squashed.matches("TM-1").count(), 1, "{squashed}");
}

#[test]
fn a_hook_already_there_keeps_running_and_comes_back_on_uninstall() {
    let s = Setup::new();
    let mine = s.hooks().join("prepare-commit-msg");
    let marker = s.repo.join("mine-ran");
    write_hook(
        &mine,
        &format!("#!/bin/sh\necho ran >> '{}'\n", marker.display()),
    );
    let installed = s.json(&["git", "install-hooks"]);
    assert_eq!(installed["hooks"][0]["result"], "chained");
    s.git(&["switch", "--quiet", "-c", "feature/TM-3-export"]);
    assert_eq!(s.commit("Export"), "Export\n\nTask: TM-3");
    assert!(marker.exists(), "the person's hook still ran");

    // A failing hook of the person's still stops the commit.
    write_hook(
        &s.hooks().join("prepare-commit-msg.glyphkeel-chained"),
        "#!/bin/sh\nexit 1\n",
    );
    std::fs::write(s.repo.join("notes.txt"), "changed").unwrap();
    s.git(&["add", "notes.txt"]);
    assert!(
        !s.git_out(&["commit", "--quiet", "-m", "Refused"])
            .status
            .success()
    );
    write_hook(
        &s.hooks().join("prepare-commit-msg.glyphkeel-chained"),
        &format!("#!/bin/sh\necho ran >> '{}'\n", marker.display()),
    );

    let removed = s.json(&["git", "uninstall-hooks"]);
    assert_eq!(removed["hooks"][0]["result"], "restored");
    let back = std::fs::read_to_string(&mine).unwrap();
    assert!(back.contains("echo ran"), "{back}");
    assert!(
        !s.hooks()
            .join("prepare-commit-msg.glyphkeel-chained")
            .exists()
    );
    s.git(&["commit", "--quiet", "-m", "After"]);
    assert_eq!(s.last_message(), "After", "no key once removed");
    assert!(s.ok(&["git", "uninstall-hooks"]).contains("No hooks"));

    // --force sets it aside instead; uninstalling brings it back.
    let forced = s.json(&["git", "install-hooks", "--force"]);
    assert_eq!(forced["hooks"][0]["result"], "replaced");
    std::fs::remove_file(&marker).unwrap();
    s.commit("Forced");
    assert!(!marker.exists(), "set aside, it doesn't run");
    s.ok(&["git", "uninstall-hooks"]);
    assert!(std::fs::read_to_string(&mine).unwrap().contains("echo ran"));
}

#[test]
fn the_hook_never_stops_a_commit() {
    let s = Setup::new();
    s.ok(&["git", "install-hooks"]);
    // The workspace is gone: the commit goes through as it is.
    std::fs::rename(s.ws.path(), s.ws.home().join("moved")).unwrap();
    s.git(&["switch", "--quiet", "-c", "feature/TM-1-x"]);
    let out = {
        std::fs::write(s.repo.join("notes.txt"), "x").unwrap();
        s.git(&["add", "notes.txt"]);
        s.git_out(&["commit", "--quiet", "-m", "Still committed"])
    };
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(stderr(&out).contains("glyphkeel: the task key was not added"));
    assert_eq!(s.last_message(), "Still committed");
}

#[test]
fn start_makes_the_branch_moves_the_task_and_starts_the_timer() {
    let s = Setup::new();
    let started = s.json(&["start", "TM-1"]);
    assert_eq!(started["switched"], "created");
    assert_eq!(started["branch"], "task/TM-1-login-form");
    assert_eq!(
        s.git(&["branch", "--show-current"]).trim(),
        "task/TM-1-login-form"
    );
    assert_eq!(s.status("TM-1"), "In progress");
    let timer = s.ws.json(&["timer", "status"]);
    assert_eq!(timer["timer"]["task"]["key"], "TM-1");
    // Again: already there.
    assert_eq!(s.json(&["start", "TM-1"])["switched"], "already");
    s.git(&["switch", "--quiet", "main"]);
    let text = s.ok(&["start", "TM-1"]);
    assert!(
        text.contains("Switched to the branch task/TM-1-login-form"),
        "{text}"
    );

    // Uncommitted changes stop it, unless asked.
    std::fs::write(s.repo.join("notes.txt"), "dirty").unwrap();
    let out = s.run(&["start", "TM-2"]);
    assert_eq!(code(&out), 3, "{}", stderr(&out));
    assert!(stderr(&out).contains("uncommitted changes"));
    assert_eq!(s.status("TM-2"), "Backlog", "nothing changed");
    let kept = s.json(&["start", "TM-2", "--keep", "--no-timer"]);
    assert_eq!(kept["switched"], "created");
    assert!(
        std::fs::read_to_string(s.repo.join("notes.txt"))
            .unwrap()
            .contains("dirty")
    );

    // The repository's own template comes first.
    s.git(&["checkout", "--quiet", "--", "notes.txt"]);
    s.git(&["config", "glyphkeel.branchTemplate", "work/{key}"]);
    assert_eq!(
        s.json(&["start", "TM-3", "--no-timer"])["branch"],
        "work/TM-3"
    );
}

#[test]
fn a_status_rule_stops_start_before_any_branch_is_made() {
    let s = Setup::new();
    s.ws.ok(&[
        "-q",
        "project",
        "rules",
        "TM",
        "--input",
        r#"{"project": "TM", "statuses": [{"status": "In progress", "rules": {"required": ["estimate"]}}]}"#,
    ]);
    let out = s.run(&["start", "TM-1"]);
    assert_ne!(code(&out), 0);
    assert!(stderr(&out).contains("estimate"), "{}", stderr(&out));
    assert!(!s.git(&["branch", "--list"]).contains("TM-1"), "no branch");
    assert_eq!(s.git(&["branch", "--show-current"]).trim(), "main");
}

#[test]
fn done_stops_the_timer_and_moves_the_task_and_revert_takes_both_back() {
    let s = Setup::new();
    s.ok(&["start", "TM-1"]);
    let done = s.json(&["done", "--switch-back"]);
    assert_eq!(done["task"]["key"], "TM-1", "found from the branch");
    assert_eq!(done["timer_stopped"], true);
    assert_eq!(done["switched_to"], "main");
    assert_eq!(s.status("TM-1"), "Done");
    assert!(s.ws.json(&["timer", "status"]).get("timer").is_none());
    let group = done["group"].as_str().unwrap();
    s.ws.ok(&["-q", "revert", group]);
    assert_eq!(s.status("TM-1"), "In progress");
    assert_eq!(
        s.ws.json(&["timer", "status"])["timer"]["task"]["key"],
        "TM-1"
    );

    // stop: only the timer, unless a status is given.
    let stopped = s.json(&["stop", "TM-1"]);
    assert_eq!(stopped["timer_stopped"], true);
    assert_eq!(s.status("TM-1"), "In progress");
    s.ok(&["stop", "TM-1", "--status", "Review"]);
    assert_eq!(s.status("TM-1"), "Review");
    // Without a task on main, it asks which.
    let out = s.run(&["done"]);
    assert_eq!(code(&out), 1, "{}", stderr(&out));
    assert!(stderr(&out).contains("Which task?"));
}

#[test]
fn scans_and_links_of_a_task_from_the_command_line() {
    let s = Setup::new();
    s.git(&[
        "remote",
        "add",
        "origin",
        "https://codeberg.org/owner/repo.git",
    ]);
    s.git(&["switch", "--quiet", "-c", "feature/TM-1-login-form"]);
    s.commit("TM-1 the form, see #4");
    let repo = s.repo.display().to_string();
    let linked = s.json(&["git", "repo", "add", "TM", "--path", &repo]);
    assert_eq!(linked["repository"]["name"], "repo");
    // The folder is this computer's setting, not the workspace's.
    let mine = std::fs::read_to_string(
        s.ws.home()
            .join("config")
            .join("glyphkeel")
            .join("settings.json"),
    )
    .unwrap();
    assert!(mine.contains("git_repositories"), "{mine}");
    assert_eq!(
        linked["repository"]["suggested_web_base"],
        "https://codeberg.org/owner/repo"
    );
    let none = s.ok(&["git", "links", "TM-1"]);
    assert!(none.contains("has no web links"), "{none}");
    let scanned = s.json(&["git", "scan"]);
    assert_eq!(scanned["new_commits"], 1);
    s.ok(&[
        "-q",
        "git",
        "repo",
        "update",
        "TM",
        "--repository",
        &repo,
        "--web-kind",
        "forgejo",
        "--web-base",
        "https://codeberg.org/owner/repo",
    ]);
    let links = s.ok(&["git", "links", "TM-1"]);
    assert!(
        links.contains("https://codeberg.org/owner/repo/commit/"),
        "{links}"
    );
    assert!(links.contains(
        "Branch feature/TM-1-login-form: https://codeberg.org/owner/repo/src/branch/feature/TM-1-login-form"
    ));
    assert!(
        links.contains("https://codeberg.org/owner/repo/compare/main...feature/TM-1-login-form")
    );
    assert!(
        links.contains("PR #4: https://codeberg.org/owner/repo/pulls/4"),
        "{links}"
    );
    let commits = s.json(&["git", "commits", "TM-1"]);
    assert_eq!(commits["commits"][0]["subject"], "TM-1 the form, see #4");

    // The post-commit hook reads each new commit in.
    s.ok(&["git", "install-hooks", "--scan"]);
    s.commit("More on the form");
    let commits = s.json(&["git", "commits", "TM-1"]);
    assert_eq!(commits["total"], 2, "{commits}");
    s.ok(&["git", "uninstall-hooks"]);
    assert!(!s.hooks().join("post-commit").exists());
}
