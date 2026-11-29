// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! The commands that work in the git repository the command line runs in:
//! `glyphkeel start`, `done` and `stop`, and `glyphkeel git install-hooks`,
//! `uninstall-hooks`, `links` and the hook's own `commit-msg-hook`.
//!
//! They run the `git` program the person has, locally: branches are
//! created and switched, hooks are written into the repository's hooks
//! folder, and nothing ever reaches a remote. The workspace changes go
//! through the operations (`task.start`, `task.finish`, `git.commits`), as
//! the person, through the command line.

use std::path::PathBuf;

use clap::{Arg, ArgAction, ArgMatches, Command};
use gk_api::OpError;
use gk_api::ops::common::Via;
use gk_engine::{Context, Engine};
use gk_git::hooks::{self, Hook, Installed, Removed, Script};
use gk_git::message::{self, Source, Style};
use gk_git::{Git, GitError};
use serde_json::{Value, json};

use crate::messages::{self, text};

/// The group of the git commands.
pub(crate) const GIT: &str = "git";
/// `glyphkeel start <task>`.
pub(crate) const START: &str = "start";
/// `glyphkeel done [task]`.
pub(crate) const DONE: &str = "done";
/// `glyphkeel stop [task]`.
pub(crate) const STOP: &str = "stop";

const INSTALL: &str = "install-hooks";
const UNINSTALL: &str = "uninstall-hooks";
const HOOK: &str = "commit-msg-hook";
const LINKS: &str = "links";

/// The words of the commands under `git` that are not operations.
pub(crate) const LOCAL: &[&str] = &[INSTALL, UNINSTALL, HOOK, LINKS];

/// The `glyphkeel.*` settings in a repository's git configuration.
const KEY_STYLE: &str = "glyphkeel.keyStyle";
const TRAILER: &str = "glyphkeel.trailer";
const TEMPLATE: &str = "glyphkeel.branchTemplate";

fn flag(id: &'static str, help: &str) -> Arg {
    Arg::new(id)
        .long(id)
        .action(ArgAction::SetTrue)
        .help(text(help, &[]))
}

fn task_arg(required: bool, help: &str) -> Arg {
    Arg::new("task")
        .required(required)
        .value_name("TASK")
        .help(text(help, &[]))
}

fn status_arg(help: &str) -> Arg {
    Arg::new("status")
        .long("status")
        .value_name("STATUS")
        .help(text(help, &[]))
}

/// Adds the local commands to the `git` group of the catalog's commands.
pub(crate) fn commands(git: Command) -> Command {
    git.subcommand(
        Command::new(INSTALL)
            .about(text("cli-git-install-about", &[]))
            .long_about(text("cli-git-install-long", &[]))
            .arg(flag("force", "cli-git-install-force-help"))
            .arg(flag("scan", "cli-git-install-scan-help"))
            .arg(flag("prefix", "cli-git-install-prefix-help"))
            .arg(
                Arg::new("trailer")
                    .long("trailer")
                    .value_name("NAME")
                    .conflicts_with("prefix")
                    .help(text("cli-git-install-trailer-help", &[])),
            ),
    )
    .subcommand(Command::new(UNINSTALL).about(text("cli-git-uninstall-about", &[])))
    .subcommand(
        Command::new(LINKS)
            .about(text("cli-git-links-about", &[]))
            .arg(task_arg(true, "cli-git-links-task-help")),
    )
    .subcommand(
        Command::new(HOOK)
            .hide(true)
            .about(text("cli-git-hook-about", &[]))
            .arg(Arg::new("file").required(true).value_name("FILE"))
            .arg(Arg::new("source").value_name("SOURCE"))
            .arg(Arg::new("commit").value_name("COMMIT")),
    )
}

/// `start`, `done` and `stop`.
pub(crate) fn top_commands() -> Vec<Command> {
    vec![
        Command::new(START)
            .about(text("cli-start-about", &[]))
            .long_about(text("cli-start-long", &[]))
            .arg(task_arg(true, "cli-start-task-help"))
            .arg(status_arg("cli-start-status-help"))
            .arg(flag("no-branch", "cli-start-no-branch-help"))
            .arg(flag("no-status", "cli-start-no-status-help").conflicts_with("status"))
            .arg(flag("no-timer", "cli-start-no-timer-help"))
            .arg(flag("stash", "cli-start-stash-help"))
            .arg(flag("keep", "cli-start-keep-help").conflicts_with("stash")),
        Command::new(DONE)
            .about(text("cli-done-about", &[]))
            .arg(task_arg(false, "cli-done-task-help"))
            .arg(status_arg("cli-done-status-help"))
            .arg(flag("no-status", "cli-done-no-status-help").conflicts_with("status"))
            .arg(flag("no-timer", "cli-done-no-timer-help"))
            .arg(flag("switch-back", "cli-done-switch-back-help"))
            .arg(flag("keep", "cli-done-keep-help")),
        Command::new(STOP)
            .about(text("cli-stop-about", &[]))
            .arg(task_arg(false, "cli-done-task-help"))
            .arg(status_arg("cli-stop-status-help"))
            .arg(flag("switch-back", "cli-done-switch-back-help"))
            .arg(flag("keep", "cli-done-keep-help")),
    ]
}

/// What a command prints for people, and its JSON for `--json`.
pub(crate) type Printed = (String, Value);

fn here() -> Result<PathBuf, OpError> {
    std::env::current_dir().map_err(|e| {
        messages::error(
            "cli-git-no-folder",
            &[("error", e.to_string())],
            OpError::storage,
        )
    })
}

fn git_error(e: &GitError) -> OpError {
    match e {
        GitError::Missing(error) => messages::hint(
            messages::error(
                "cli-git-missing",
                &[("error", error.clone())],
                OpError::storage,
            ),
            "cli-git-missing-hint",
            &[],
        ),
        GitError::NotARepository(path) => messages::hint(
            messages::error(
                "cli-git-not-a-repository",
                &[("path", path.clone())],
                OpError::invalid,
            ),
            "cli-git-not-a-repository-hint",
            &[],
        ),
        GitError::Failed(error) => messages::error(
            "cli-git-failed",
            &[("error", error.clone())],
            OpError::conflict,
        ),
    }
}

fn arg<'a>(m: &'a ArgMatches, id: &str) -> Option<&'a str> {
    m.try_get_one::<String>(id)
        .ok()
        .flatten()
        .map(String::as_str)
}

fn on(m: &ArgMatches, id: &str) -> bool {
    m.try_get_one::<bool>(id).ok().flatten() == Some(&true)
}

fn call(engine: &Engine, op: &str, input: Value) -> Result<Value, OpError> {
    engine.call(&Context::user(Via::Cli), op, input)
}

fn with_engine<T>(
    workspace: Option<&str>,
    tz: Option<&str>,
    ask: bool,
    f: impl FnOnce(&Engine) -> Result<T, OpError>,
) -> Result<T, OpError> {
    let engine = crate::open_engine(workspace, tz, ask)?;
    let result = f(&engine);
    engine.close();
    result
}

/// Runs a local command under `git`.
pub(crate) fn run_git(
    word: &str,
    m: &ArgMatches,
    workspace: Option<&str>,
    tz: Option<&str>,
) -> Result<Printed, OpError> {
    match word {
        INSTALL => install(m, workspace),
        UNINSTALL => uninstall(),
        LINKS => links(m, workspace, tz),
        _ => commit_msg_hook(m, workspace, tz),
    }
}

// ---------------------------------------------------------------------
// Hooks

fn install(m: &ArgMatches, workspace: Option<&str>) -> Result<Printed, OpError> {
    let git = Git::at(here()?);
    let top = git.toplevel().map_err(|e| git_error(&e))?;
    let git = Git::at(&top);
    let dir = git.hooks_dir().map_err(|e| git_error(&e))?;
    if on(m, "prefix") {
        git.set_config(KEY_STYLE, "prefix")
            .map_err(|e| git_error(&e))?;
    } else if let Some(name) = arg(m, "trailer") {
        if Style::from_config(None, Some(name)) != Style::Trailer(name.trim().to_owned()) {
            return Err(messages::error(
                "cli-git-trailer-name",
                &[("name", name.to_owned())],
                OpError::invalid,
            ));
        }
        git.set_config(KEY_STYLE, "trailer")
            .map_err(|e| git_error(&e))?;
        git.set_config(TRAILER, name.trim())
            .map_err(|e| git_error(&e))?;
    }
    let program = std::env::current_exe().ok().map_or_else(
        || "glyphkeel".to_owned(),
        |p| p.to_string_lossy().into_owned(),
    );
    let mut global_args = Vec::new();
    if workspace.is_some() {
        let layout = crate::workspace::resolve(workspace)?;
        global_args.push("--workspace".to_owned());
        global_args.push(layout.root().to_string_lossy().into_owned());
    }
    let wanted: Vec<Hook> = if on(m, "scan") {
        Hook::ALL.to_vec()
    } else {
        vec![Hook::PrepareCommitMsg]
    };
    let mut lines = String::new();
    let mut items = Vec::new();
    for hook in wanted {
        let (about, warning) = match hook {
            Hook::PrepareCommitMsg => ("cli-git-hook-comment-message", "cli-git-hook-warning"),
            Hook::PostCommit => ("cli-git-hook-comment-scan", "cli-git-hook-scan-warning"),
        };
        let script = hooks::script(
            hook,
            &Script {
                program: program.clone(),
                global_args: global_args.clone(),
                comment: text(about, &[]).lines().map(str::to_owned).collect(),
                warning: text(warning, &[]),
            },
        );
        let name = hook.file_name().to_owned();
        let outcome =
            hooks::install(&dir, hook, &script, on(m, "force")).map_err(|e| hook_error(&e))?;
        let (line, kind, kept) = match &outcome {
            Installed::New => (
                text("cli-git-installed", &[("hook", name.clone())]),
                "new",
                None,
            ),
            Installed::Updated => (
                text("cli-git-updated", &[("hook", name.clone())]),
                "updated",
                None,
            ),
            Installed::Chained(p) => (
                text(
                    "cli-git-chained",
                    &[("hook", name.clone()), ("path", p.display().to_string())],
                ),
                "chained",
                Some(p.display().to_string()),
            ),
            Installed::Replaced(p) => (
                text(
                    "cli-git-replaced",
                    &[("hook", name.clone()), ("path", p.display().to_string())],
                ),
                "replaced",
                Some(p.display().to_string()),
            ),
        };
        lines.push_str(&line);
        lines.push('\n');
        items.push(json!({
            "hook": name,
            "path": dir.join(hook.file_name()).display().to_string(),
            "result": kind,
            "kept": kept,
        }));
    }
    Ok((
        lines,
        json!({ "repository": top.display().to_string(), "hooks": items }),
    ))
}

fn hook_error(e: &hooks::HookError) -> OpError {
    match e {
        hooks::HookError::AsideExists(path) => messages::hint(
            messages::error(
                "cli-git-hook-aside",
                &[("path", path.display().to_string())],
                OpError::conflict,
            ),
            "cli-git-hook-aside-hint",
            &[],
        ),
        hooks::HookError::Io { path, error } => messages::error(
            "cli-git-hook-write",
            &[
                ("path", path.display().to_string()),
                ("error", error.clone()),
            ],
            OpError::storage,
        ),
    }
}

fn uninstall() -> Result<Printed, OpError> {
    let git = Git::at(here()?);
    let top = git.toplevel().map_err(|e| git_error(&e))?;
    let dir = Git::at(&top).hooks_dir().map_err(|e| git_error(&e))?;
    let mut lines = String::new();
    let mut items = Vec::new();
    for hook in Hook::ALL {
        let name = hook.file_name().to_owned();
        let outcome = hooks::uninstall(&dir, hook).map_err(|e| hook_error(&e))?;
        let (line, kind) = match &outcome {
            Removed::NotInstalled => continue,
            Removed::Removed => (
                text("cli-git-removed", &[("hook", name.clone())]),
                "removed",
            ),
            Removed::Restored(_) => (
                text("cli-git-restored", &[("hook", name.clone())]),
                "restored",
            ),
        };
        lines.push_str(&line);
        lines.push('\n');
        items.push(json!({ "hook": name, "result": kind }));
    }
    if items.is_empty() {
        lines = text("cli-git-none-installed", &[]);
        lines.push('\n');
    }
    Ok((
        lines,
        json!({ "repository": top.display().to_string(), "hooks": items }),
    ))
}

/// The hook: adds the branch's task key to the message in `file`. It
/// leaves the message alone on a detached `HEAD`, a merge, a branch
/// without a known task key, or a message that mentions the key already.
fn commit_msg_hook(
    m: &ArgMatches,
    workspace: Option<&str>,
    tz: Option<&str>,
) -> Result<Printed, OpError> {
    let quiet = (String::new(), json!({ "changed": false }));
    let file = PathBuf::from(arg(m, "file").unwrap_or_default());
    if !Source::parse(arg(m, "source")).adds_key() {
        return Ok(quiet);
    }
    let git = Git::current(here()?);
    let Some(branch) = git.current_branch().map_err(|e| git_error(&e))? else {
        return Ok(quiet);
    };
    let Some(key) = with_engine(workspace, tz, false, |e| e.task_named_in(&branch))? else {
        return Ok(quiet);
    };
    let style = Style::from_config(
        git.config(KEY_STYLE).ok().flatten().as_deref(),
        git.config(TRAILER).ok().flatten().as_deref(),
    );
    let comment = git
        .config("core.commentChar")
        .ok()
        .flatten()
        .and_then(|c| c.chars().next())
        .filter(|c| !c.is_whitespace() && *c != 'a')
        .unwrap_or('#');
    let read = std::fs::read_to_string(&file).map_err(|e| {
        messages::error(
            "cli-git-message-file",
            &[
                ("path", file.display().to_string()),
                ("error", e.to_string()),
            ],
            OpError::storage,
        )
    })?;
    let Some(changed) = message::add_key(&read, &key, &style, comment) else {
        return Ok(quiet);
    };
    std::fs::write(&file, changed).map_err(|e| {
        messages::error(
            "cli-git-message-file",
            &[
                ("path", file.display().to_string()),
                ("error", e.to_string()),
            ],
            OpError::storage,
        )
    })?;
    Ok((String::new(), json!({ "changed": true, "key": key })))
}

// ---------------------------------------------------------------------
// Links

fn links(m: &ArgMatches, workspace: Option<&str>, tz: Option<&str>) -> Result<Printed, OpError> {
    let task = arg(m, "task").unwrap_or_default().to_owned();
    let found = with_engine(workspace, tz, true, |e| {
        call(e, "git.commits", json!({ "task": task, "limit": 200 }))
    })?;
    let mut lines = String::new();
    let mut commits = Vec::new();
    let mut pulls: Vec<Value> = Vec::new();
    let mut add_pulls = |list: &Value| {
        for p in list.as_array().into_iter().flatten() {
            if p.get("url").is_some() && !pulls.contains(p) {
                pulls.push(p.clone());
            }
        }
    };
    for c in found["commits"].as_array().into_iter().flatten() {
        add_pulls(&c["pulls"]);
        let Some(url) = c["url"].as_str() else {
            continue;
        };
        let short = c["short_hash"].as_str().unwrap_or_default().to_owned();
        lines.push_str(&text(
            "cli-git-link-commit",
            &[("hash", short), ("url", url.to_owned())],
        ));
        lines.push('\n');
        commits.push(json!({ "hash": c["hash"], "url": url }));
    }
    let mut branches = Vec::new();
    for br in found["branches"].as_array().into_iter().flatten() {
        add_pulls(&br["pulls"]);
        let Some(url) = br["url"].as_str() else {
            continue;
        };
        let name = br["name"].as_str().unwrap_or_default().to_owned();
        lines.push_str(&text(
            "cli-git-link-branch",
            &[("branch", name.clone()), ("url", url.to_owned())],
        ));
        lines.push('\n');
        if let Some(compare) = br["compare_url"].as_str() {
            lines.push_str(&text(
                "cli-git-link-compare",
                &[("branch", name.clone()), ("url", compare.to_owned())],
            ));
            lines.push('\n');
        }
        branches.push(json!({
            "name": name,
            "exists": br["exists"],
            "url": url,
            "compare_url": br["compare_url"],
        }));
    }
    for p in &pulls {
        lines.push_str(&text(
            "cli-git-link-pull",
            &[
                ("number", p["number"].to_string()),
                ("url", p["url"].as_str().unwrap_or_default().to_owned()),
            ],
        ));
        lines.push('\n');
    }
    if lines.is_empty() {
        lines = text(
            "cli-git-links-none",
            &[(
                "task",
                found["task"].as_str().unwrap_or_default().to_owned(),
            )],
        );
        lines.push('\n');
    }
    Ok((
        lines,
        json!({
            "task": found["task"],
            "commits": commits,
            "branches": branches,
            "pulls": pulls,
        }),
    ))
}

// ---------------------------------------------------------------------
// Start, done and stop

/// The repository the command runs in, for the commands that switch
/// branches.
fn repository() -> Result<Git, OpError> {
    let git = Git::at(here()?);
    let top = git.toplevel().map_err(|e| git_error(&e))?;
    Ok(Git::at(top))
}

fn refuse_dirty(git: &Git, hint: &str) -> Result<(), OpError> {
    if git.has_uncommitted_changes().map_err(|e| git_error(&e))? {
        return Err(messages::hint(
            messages::error("cli-git-dirty", &[], OpError::conflict),
            hint,
            &[],
        ));
    }
    Ok(())
}

/// `glyphkeel start <task>`: the status and timer first, through
/// `task.start` (so a status rule that refuses stops everything before a
/// branch is made), then the branch. When the branch can't be made or
/// switched to, the change to the task is reverted.
pub(crate) fn start(
    m: &ArgMatches,
    workspace: Option<&str>,
    tz: Option<&str>,
) -> Result<Printed, OpError> {
    let task = arg(m, "task").unwrap_or_default().to_owned();
    let with_branch = !on(m, "no-branch");
    let git = if with_branch {
        let git = repository()?;
        if !on(m, "keep") && !on(m, "stash") {
            refuse_dirty(&git, "cli-start-dirty-hint")?;
        }
        Some(git)
    } else {
        None
    };
    let template = git
        .as_ref()
        .and_then(|g| g.config(TEMPLATE).ok().flatten())
        .filter(|t| !t.trim().is_empty());
    let mut input = json!({
        "key": task,
        "no_status": on(m, "no-status"),
        "no_timer": on(m, "no-timer"),
    });
    if let Some(s) = arg(m, "status") {
        input["status"] = json!(s);
    }
    if let Some(t) = &template {
        input["branch_template"] = json!(t);
    }
    with_engine(workspace, tz, true, |engine| {
        let started = call(engine, "task.start", input)?;
        let key = started["task"]["key"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let title = started["task"]["title"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let status = started["task"]["status"]["name"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let branch = started["branch"].as_str().unwrap_or_default().to_owned();
        let mut lines = text(
            "cli-start-started",
            &[("task", key.clone()), ("title", title)],
        );
        lines.push('\n');
        lines.push_str(&text("cli-start-status", &[("status", status)]));
        lines.push('\n');
        if started.get("timer").is_some() {
            lines.push_str(&text("cli-start-timer", &[]));
            lines.push('\n');
        }
        let mut switched = Value::Null;
        if let Some(git) = &git {
            match switch_to(git, &branch, &key, on(m, "stash")) {
                Ok((how, line)) => {
                    lines.push_str(&line);
                    lines.push('\n');
                    switched = json!(how);
                }
                Err(e) => {
                    if let Some(group) = started["group"].as_str() {
                        let _ = call(engine, "history.revert", json!({ "groups": [group] }));
                    }
                    return Err(e);
                }
            }
        }
        let mut out = started.clone();
        out["switched"] = switched;
        Ok((lines, out))
    })
}

/// Switches `git` to `branch`, creating it when missing: how, and the line
/// to print.
fn switch_to(
    git: &Git,
    branch: &str,
    key: &str,
    stash: bool,
) -> Result<(&'static str, String), OpError> {
    if !git.valid_branch_name(branch).map_err(|e| git_error(&e))? {
        return Err(messages::error(
            "cli-start-bad-branch",
            &[("branch", branch.to_owned())],
            OpError::invalid,
        ));
    }
    if git.current_branch().map_err(|e| git_error(&e))?.as_deref() == Some(branch) {
        return Ok((
            "already",
            text("cli-start-branch-already", &[("branch", branch.to_owned())]),
        ));
    }
    if stash && git.has_uncommitted_changes().map_err(|e| git_error(&e))? {
        git.stash_push(&text(
            "cli-start-stash-message",
            &[("task", key.to_owned())],
        ))
        .map_err(|e| git_error(&e))?;
    }
    let exists = git.branch_exists(branch).map_err(|e| git_error(&e))?;
    git.switch(branch, !exists).map_err(|e| git_error(&e))?;
    Ok(if exists {
        (
            "switched",
            text(
                "cli-start-branch-switched",
                &[("branch", branch.to_owned())],
            ),
        )
    } else {
        (
            "created",
            text("cli-start-branch-created", &[("branch", branch.to_owned())]),
        )
    })
}

/// The task the command names, else the one the branch checked out names.
fn task_or_branch(m: &ArgMatches, engine: &Engine) -> Result<String, OpError> {
    if let Some(t) = arg(m, "task") {
        return Ok(t.to_owned());
    }
    let branch = repository()
        .ok()
        .and_then(|g| g.current_branch().ok().flatten());
    if let Some(b) = &branch
        && let Some(key) = engine.task_named_in(b)?
    {
        return Ok(key);
    }
    Err(messages::hint(
        messages::error("cli-done-which-task", &[], OpError::invalid),
        "cli-done-which-task-hint",
        &[],
    ))
}

/// `glyphkeel done [task]` (`stop` when `stop`): stops the timer and moves
/// the task to a done status (`stop`: only stops the timer, unless
/// `--status`), then optionally switches back to the default branch.
pub(crate) fn done(
    m: &ArgMatches,
    stop: bool,
    workspace: Option<&str>,
    tz: Option<&str>,
) -> Result<Printed, OpError> {
    let switch_back = on(m, "switch-back");
    let git = if switch_back {
        let git = repository()?;
        if !on(m, "keep") {
            refuse_dirty(&git, "cli-done-dirty-hint")?;
        }
        Some(git)
    } else {
        None
    };
    with_engine(workspace, tz, true, |engine| {
        let key = task_or_branch(m, engine)?;
        let status = arg(m, "status");
        let input = json!({
            "key": key,
            "status": status,
            "no_status": if stop { status.is_none() } else { on(m, "no-status") },
            "no_timer": !stop && on(m, "no-timer"),
        });
        let input = strip_nulls(input);
        let finished = call(engine, "task.finish", input)?;
        let key = finished["task"]["key"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let status = finished["task"]["status"]["name"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        let mut lines = String::new();
        if finished["timer_stopped"].as_bool() == Some(true) {
            let logged = finished["logged"]["duration"].as_str().map(str::to_owned);
            let line = match logged {
                Some(d) => text("cli-done-timer-logged", &[("duration", d)]),
                None => text("cli-done-timer-stopped", &[]),
            };
            lines.push_str(&line);
            lines.push('\n');
        }
        lines.push_str(&text(
            "cli-done-status",
            &[("task", key), ("status", status)],
        ));
        lines.push('\n');
        let mut out = finished.clone();
        if let Some(git) = &git {
            let default = git
                .default_branch()
                .map_err(|e| git_error(&e))?
                .ok_or_else(|| messages::error("cli-done-no-default", &[], OpError::invalid))?;
            if git.current_branch().map_err(|e| git_error(&e))?.as_deref() != Some(&default) {
                git.switch(&default, false).map_err(|e| git_error(&e))?;
            }
            lines.push_str(&text(
                "cli-done-switched-back",
                &[("branch", default.clone())],
            ));
            lines.push('\n');
            out["switched_to"] = json!(default);
        }
        Ok((lines, out))
    })
}

fn strip_nulls(mut v: Value) -> Value {
    if let Some(map) = v.as_object_mut() {
        map.retain(|_, value| !value.is_null());
    }
    v
}
