// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Installing Glyphkeel's git hooks, beside the person's own.
//!
//! Hooks are only installed when the person runs
//! `glyphkeel git install-hooks` in a repository. Each one is a short POSIX
//! shell script (Git for Windows runs hooks with its own shell too) that
//! calls `glyphkeel`, so the logic lives in the program; it never fails
//! the commit. Every script carries [`MARKER`], so that removing them takes
//! only what was installed.
//!
//! A hook the person already had is never overwritten silently:
//!
//! - by default it is kept as `<hook>.glyphkeel-chained` and Glyphkeel's
//!   script runs it first, with the same arguments; its failure still
//!   stops the commit, as before;
//! - with `force`, it is kept as `<hook>.glyphkeel-backup` and no longer
//!   runs.
//!
//! Removing the hooks puts either one back in place.

use std::path::{Path, PathBuf};

/// The line every installed script carries.
pub const MARKER: &str = "# glyphkeel-hook:";

/// The suffix of a person's hook that runs before Glyphkeel's.
pub const CHAINED: &str = ".glyphkeel-chained";

/// The suffix of a person's hook that `force` set aside.
pub const BACKUP: &str = ".glyphkeel-backup";

/// The hooks Glyphkeel can install.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hook {
    /// Adds the branch's task key to the commit message.
    PrepareCommitMsg,
    /// Reads the new commit into the workspace's index of commits.
    PostCommit,
}

impl Hook {
    /// Every hook, in the order they are installed.
    pub const ALL: [Self; 2] = [Self::PrepareCommitMsg, Self::PostCommit];

    /// Git's name for the hook.
    #[must_use]
    pub const fn file_name(self) -> &'static str {
        match self {
            Self::PrepareCommitMsg => "prepare-commit-msg",
            Self::PostCommit => "post-commit",
        }
    }
}

/// What the script of a hook runs.
#[derive(Debug, Clone)]
pub struct Script {
    /// The `glyphkeel` program, as an absolute path when known; the script
    /// falls back to the one on `PATH`.
    pub program: String,
    /// Arguments before the command, such as `--workspace <path>`.
    pub global_args: Vec<String>,
    /// Comment lines explaining the hook, in the person's language.
    pub comment: Vec<String>,
    /// The warning printed when `glyphkeel` fails or is missing.
    pub warning: String,
}

/// Quotes `text` for a POSIX shell.
#[must_use]
pub fn shell_quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}

/// The script of `hook`.
#[must_use]
pub fn script(hook: Hook, s: &Script) -> String {
    let name = hook.file_name();
    let mut out = String::from("#!/bin/sh\n");
    out.push_str(&format!("{MARKER} {name}\n"));
    for line in &s.comment {
        out.push_str("# ");
        out.push_str(line.trim_end());
        out.push('\n');
    }
    out.push_str(&format!(
        "chained=\"$(dirname \"$0\")/{name}{CHAINED}\"\n\
         if [ -x \"$chained\" ]; then\n  \"$chained\" \"$@\" || exit $?\nfi\n"
    ));
    // Forward slashes work for Git for Windows' shell too.
    let program = s.program.replace('\\', "/");
    out.push_str(&format!(
        "glyphkeel={}\n\
         command -v \"$glyphkeel\" >/dev/null 2>&1 || glyphkeel=glyphkeel\n",
        shell_quote(&program)
    ));
    let globals: String = s
        .global_args
        .iter()
        .map(|a| format!(" {}", shell_quote(a)))
        .collect();
    let warning = shell_quote(&s.warning);
    match hook {
        Hook::PrepareCommitMsg => out.push_str(&format!(
            "\"$glyphkeel\"{globals} git commit-msg-hook \"$@\" || echo {warning} >&2\n"
        )),
        Hook::PostCommit => out.push_str(&format!(
            "top=\"$(git rev-parse --show-toplevel)\"\n\
             \"$glyphkeel\"{globals} --quiet git scan --repository \"$top\" >/dev/null || echo {warning} >&2\n"
        )),
    }
    out.push_str("exit 0\n");
    out
}

/// Whether the file at `path` is one of Glyphkeel's scripts.
#[must_use]
pub fn is_ours(path: &Path) -> bool {
    std::fs::read_to_string(path)
        .map(|t| t.lines().take(3).any(|l| l.starts_with(MARKER)))
        .unwrap_or(false)
}

/// What installing one hook did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Installed {
    /// There was no hook; Glyphkeel's is there now.
    New,
    /// Glyphkeel's was there and was brought up to date.
    Updated,
    /// The person's hook runs first, from the path given.
    Chained(PathBuf),
    /// The person's hook was set aside at the path given.
    Replaced(PathBuf),
}

/// Why a hook was not installed or removed.
#[derive(Debug, thiserror::Error)]
pub enum HookError {
    /// A hook kept aside from an earlier installation is still there.
    #[error("{0} already exists")]
    AsideExists(PathBuf),
    /// Reading or writing the hooks folder failed.
    #[error("{path}: {error}")]
    Io {
        /// The file.
        path: PathBuf,
        /// What happened.
        error: String,
    },
}

fn io(path: &Path, e: &std::io::Error) -> HookError {
    HookError::Io {
        path: path.to_owned(),
        error: e.to_string(),
    }
}

fn aside(dir: &Path, hook: Hook, suffix: &str) -> PathBuf {
    dir.join(format!("{}{suffix}", hook.file_name()))
}

/// Installs `hook` with `text` in `dir`: see the module's documentation for
/// what happens to a hook already there.
///
/// # Errors
/// When a hook set aside earlier is in the way, or the files can't be
/// written.
pub fn install(dir: &Path, hook: Hook, text: &str, force: bool) -> Result<Installed, HookError> {
    std::fs::create_dir_all(dir).map_err(|e| io(dir, &e))?;
    let path = dir.join(hook.file_name());
    let outcome = if !path.exists() {
        Installed::New
    } else if is_ours(&path) {
        Installed::Updated
    } else {
        let target = aside(dir, hook, if force { BACKUP } else { CHAINED });
        for other in [aside(dir, hook, CHAINED), aside(dir, hook, BACKUP)] {
            if other.exists() {
                return Err(HookError::AsideExists(other));
            }
        }
        std::fs::rename(&path, &target).map_err(|e| io(&path, &e))?;
        if force {
            Installed::Replaced(target)
        } else {
            Installed::Chained(target)
        }
    };
    std::fs::write(&path, text).map_err(|e| io(&path, &e))?;
    make_executable(&path)?;
    Ok(outcome)
}

/// What removing one hook did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Removed {
    /// Glyphkeel's hook was not there.
    NotInstalled,
    /// It was removed; there was no other.
    Removed,
    /// It was removed and the person's own hook from the path given is back.
    Restored(PathBuf),
}

/// Removes Glyphkeel's `hook` from `dir`, putting back the hook it had set
/// aside. A hook that is not Glyphkeel's is left alone.
///
/// # Errors
/// When the files can't be changed.
pub fn uninstall(dir: &Path, hook: Hook) -> Result<Removed, HookError> {
    let path = dir.join(hook.file_name());
    if !path.exists() || !is_ours(&path) {
        return Ok(Removed::NotInstalled);
    }
    std::fs::remove_file(&path).map_err(|e| io(&path, &e))?;
    for suffix in [CHAINED, BACKUP] {
        let kept = aside(dir, hook, suffix);
        if kept.exists() {
            std::fs::rename(&kept, &path).map_err(|e| io(&kept, &e))?;
            return Ok(Removed::Restored(kept));
        }
    }
    Ok(Removed::Removed)
}

#[cfg(unix)]
fn make_executable(path: &Path) -> Result<(), HookError> {
    use std::os::unix::fs::PermissionsExt;
    let mut perms = std::fs::metadata(path)
        .map_err(|e| io(path, &e))?
        .permissions();
    perms.set_mode(perms.mode() | 0o755);
    std::fs::set_permissions(path, perms).map_err(|e| io(path, &e))
}

#[cfg(not(unix))]
fn make_executable(_path: &Path) -> Result<(), HookError> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Script {
        Script {
            program: "/usr/bin/glyph keel".to_owned(),
            global_args: vec!["--workspace".to_owned(), "it's".to_owned()],
            comment: vec!["Added by glyphkeel.".to_owned()],
            warning: "glyphkeel: left as it was".to_owned(),
        }
    }

    #[test]
    fn scripts_are_marked_and_quote_what_they_hold() {
        let text = script(Hook::PrepareCommitMsg, &sample());
        assert!(text.starts_with("#!/bin/sh\n# glyphkeel-hook: prepare-commit-msg\n"));
        assert!(text.contains("glyphkeel='/usr/bin/glyph keel'"));
        assert!(text.contains("'--workspace' 'it'\\''s' git commit-msg-hook \"$@\""));
        assert!(text.trim_end().ends_with("exit 0"));
    }

    #[test]
    fn a_hook_already_there_is_chained_or_set_aside_and_comes_back() {
        let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
        let hooks = dir.path();
        let own = hooks.join("prepare-commit-msg");
        std::fs::write(&own, "#!/bin/sh\necho mine\n").unwrap_or_else(|e| panic!("{e}"));
        let text = script(Hook::PrepareCommitMsg, &sample());
        let first = install(hooks, Hook::PrepareCommitMsg, &text, false);
        assert!(matches!(first, Ok(Installed::Chained(_))), "{first:?}");
        assert!(is_ours(&own));
        assert!(matches!(
            install(hooks, Hook::PrepareCommitMsg, &text, false),
            Ok(Installed::Updated)
        ));
        assert!(matches!(
            uninstall(hooks, Hook::PrepareCommitMsg),
            Ok(Removed::Restored(_))
        ));
        assert_eq!(
            std::fs::read_to_string(&own).unwrap_or_default(),
            "#!/bin/sh\necho mine\n"
        );
        assert!(matches!(
            install(hooks, Hook::PrepareCommitMsg, &text, true),
            Ok(Installed::Replaced(_))
        ));
        assert!(hooks.join("prepare-commit-msg.glyphkeel-backup").exists());
        assert!(matches!(
            uninstall(hooks, Hook::PrepareCommitMsg),
            Ok(Removed::Restored(_))
        ));
        assert!(!is_ours(&own));
        assert!(matches!(
            uninstall(hooks, Hook::PrepareCommitMsg),
            Ok(Removed::NotInstalled)
        ));
    }
}
