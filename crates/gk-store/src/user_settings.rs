// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Personal settings: the ones that belong to the person using this
//! computer, not to a workspace, and that the desktop app, the `glyphkeel`
//! command and `glyphkeel mcp` all follow. Several people can share one
//! workspace; each keeps their own personal settings.
//!
//! They are kept in one JSON file in the program's configuration folder
//! ([`config_dir`]):
//!
//! ```text
//! $XDG_CONFIG_HOME/glyphkeel/settings.json     (normally ~/.config/glyphkeel)
//! {
//!   "time_zone": "Europe/Berlin",
//!   "workspace": "Side project",
//!   "agent_folders": ["/home/me/Documents/For agents"]
//! }
//! ```
//!
//! - `time_zone`: the zone every time is shown in, and in which "today",
//!   reminder times and the days of time entries are counted: `"system"`
//!   (the computer's zone; also when the field is left out) or an IANA name
//!   such as `"Europe/Berlin"`. Stored times stay in UTC.
//! - `workspace`: the workspace the person last opened in the app or chose
//!   with `glyphkeel workspace open`, by name or folder. The app opens it,
//!   and the command line and the agent server work in it unless told
//!   another (see [`Location::find`](crate::Location::find)). Left out, it
//!   is the default workspace.
//! - `agent_folders`: folders, by absolute path, whose files agents may name
//!   by path (to attach, import or export), besides the workspace's
//!   `exports` folder, which they may always use. Left out, agents use only
//!   `exports`. Only the person sets it, here or in the app's Preferences;
//!   it doesn't limit the person's own commands.
//!
//! - `agent_http`: the local HTTP endpoint for agents whose client can't
//!   start a program: `enabled` (left out: off), `port` (left out: a
//!   free port chosen when it starts) and `token`, the secret a client
//!   sends as `Authorization: Bearer <token>`. The app generates the
//!   token; the file is readable by its owner only, because of it.
//!
//! - `wiki_mirrors`: the folders on this computer that projects' wikis are
//!   kept in as Markdown files ("docs as code"), each with its
//!   `workspace` and `project` (IDs), its `folder` (absolute path),
//!   `two_way` (left out: one way), `plain_files` (confirmed for an
//!   encrypted workspace) and `id`, the mirror's own ID, under which the
//!   workspace keeps what it last wrote there. A folder is a place on one
//!   computer, so another computer opening the same workspace, or a copy
//!   of it, writes nowhere until its person chooses a folder there.
//! - `git_repositories`: the folders of git repositories on this computer,
//!   by project ID and then by the ID of the repository linked to it in the
//!   workspace. Folders are this computer's: the workspace keeps only each
//!   repository's name and web home, so another computer, or a workspace
//!   imported from an archive, never reads this computer's folders.
//!
//! Fields this program doesn't know are kept when it writes the file, so an
//! older and a newer program can share it. A missing or damaged file means
//! the defaults. The app's own settings (`app.json`, the window and page
//! preferences of this computer) live next to it.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// The file name of the personal settings in [`config_dir`].
pub const USER_SETTINGS_FILE: &str = "settings.json";

/// The value of `time_zone` that means the computer's own zone.
pub const SYSTEM_TIME_ZONE: &str = "system";

/// The environment variable that puts the configuration folder, with the
/// personal settings, elsewhere: an absolute path, used as it is. The data
/// folder has its own variable, [`DATA_DIR_ENV`](crate::DATA_DIR_ENV), so
/// personal settings and shared workspace data stay apart.
pub const CONFIG_DIR_ENV: &str = "GLYPHKEEL_CONFIG_DIR";

/// The program's configuration folder: the folder [`CONFIG_DIR_ENV`] names,
/// else `$XDG_CONFIG_HOME/glyphkeel` (normally `~/.config/glyphkeel`) on
/// Linux and `%APPDATA%\Glyphkeel` on Windows. `None` when no home folder
/// can be found.
#[must_use]
pub fn config_dir() -> Option<PathBuf> {
    if let Some(dir) = crate::layout::folder_from_env(CONFIG_DIR_ENV) {
        return Some(dir);
    }
    let base = directories::BaseDirs::new()?;
    let name = if cfg!(windows) {
        "Glyphkeel"
    } else {
        "glyphkeel"
    };
    Some(base.config_dir().join(name))
}

/// Where the personal settings are kept, or `None` without a home folder.
#[must_use]
pub fn user_settings_file() -> Option<PathBuf> {
    config_dir().map(|dir| dir.join(USER_SETTINGS_FILE))
}

/// The personal settings, as stored.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserSettings {
    /// `"system"`, or an IANA zone name; `None` (left out) is `"system"`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_zone: Option<String>,
    /// The workspace last chosen, by name or folder; `None` (left out) is
    /// the default workspace.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workspace: Option<String>,
    /// Folders agents may use files in besides the workspace's `exports`
    /// folder, by absolute path; empty (left out): only `exports`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub agent_folders: Vec<String>,
    /// The local HTTP endpoint for agents; left out: off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent_http: Option<AgentHttp>,
    /// The wikis kept in folders of this computer; empty (left out): none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub wiki_mirrors: Vec<WikiMirrorSetting>,
    /// The folders of linked git repositories on this computer: project ID
    /// to repository ID to absolute folder.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub git_repositories:
        std::collections::BTreeMap<String, std::collections::BTreeMap<String, String>>,
    /// Fields of other versions of the program, kept as they are.
    #[serde(flatten)]
    pub other: Map<String, Value>,
}

/// A project's wiki kept in a folder of this computer.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WikiMirrorSetting {
    /// The workspace's ID.
    pub workspace: String,
    /// The project's ID.
    pub project: String,
    /// The folder, an absolute path.
    pub folder: String,
    /// Whether edits to the files are read back.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub two_way: bool,
    /// Confirmed that an encrypted workspace's pages may be written as
    /// plain files.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub plain_files: bool,
    /// The mirror's own ID, under which the workspace keeps its state.
    pub id: String,
}

/// The local HTTP endpoint for agents, as the person set it up.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentHttp {
    /// Whether the app serves it.
    #[serde(default)]
    pub enabled: bool,
    /// The port on 127.0.0.1; `None` (left out): a free port each start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub port: Option<u16>,
    /// The bearer token clients send; `None` until one is generated.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
}

impl UserSettings {
    /// The settings in `path`; the defaults when the file is missing or
    /// can't be read (a damaged file is reported in the log).
    #[must_use]
    pub fn load(path: &Path) -> Self {
        match fs::read(path) {
            Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_else(|err| {
                tracing::warn!(file = %path.display(), error = %err, "ignoring the personal settings");
                Self::default()
            }),
            Err(_) => Self::default(),
        }
    }

    /// The settings in [`user_settings_file`], or the defaults.
    #[must_use]
    pub fn load_default() -> Self {
        user_settings_file()
            .as_deref()
            .map(Self::load)
            .unwrap_or_default()
    }

    /// Stores the settings in `path`, replacing the file in one step.
    ///
    /// # Errors
    /// When the folder or the file can't be written.
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let temporary = path.with_extension("json.tmp");
        let mut file = fs::File::create(&temporary)?;
        // The file can hold a secret (the agents' HTTP token), so only its
        // owner may read it.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            file.set_permissions(fs::Permissions::from_mode(0o600))?;
        }
        file.write_all(&serde_json::to_vec_pretty(self).map_err(std::io::Error::other)?)?;
        file.write_all(b"\n")?;
        file.sync_all()?;
        fs::rename(&temporary, path)
    }

    /// The chosen zone's IANA name; `None` for the computer's own zone
    /// (`"system"`, blank or left out).
    #[must_use]
    pub fn zone_name(&self) -> Option<&str> {
        self.time_zone
            .as_deref()
            .map(str::trim)
            .filter(|z| !z.is_empty() && !z.eq_ignore_ascii_case(SYSTEM_TIME_ZONE))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_come_back_with_fields_of_other_versions() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("glyphkeel").join(USER_SETTINGS_FILE);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, br#"{"time_zone": "Asia/Tokyo", "later": {"x": 1}}"#).unwrap();
        let mut settings = UserSettings::load(&path);
        assert_eq!(settings.zone_name(), Some("Asia/Tokyo"));
        settings.time_zone = Some("Europe/Berlin".into());
        settings.save(&path).unwrap();
        let again = UserSettings::load(&path);
        assert_eq!(again.zone_name(), Some("Europe/Berlin"));
        assert_eq!(again.other["later"], serde_json::json!({"x": 1}));
    }

    #[cfg(unix)]
    #[test]
    fn a_saved_token_is_readable_by_its_owner_only() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("glyphkeel").join(USER_SETTINGS_FILE);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        // A file an older version left readable by everyone.
        fs::write(&path, br#"{"time_zone": "UTC"}"#).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
        let mut settings = UserSettings::load(&path);
        settings.agent_http = Some(AgentHttp {
            enabled: true,
            port: Some(8765),
            token: Some("secret-token".into()),
        });
        settings.save(&path).unwrap();
        let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600, "{mode:o}");
        assert_eq!(
            UserSettings::load(&path)
                .agent_http
                .unwrap()
                .token
                .as_deref(),
            Some("secret-token")
        );
        // No temporary copy is left beside it.
        assert!(!path.with_extension("json.tmp").exists());
    }

    #[test]
    fn missing_damaged_or_system_means_the_computers_zone() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(USER_SETTINGS_FILE);
        assert_eq!(UserSettings::load(&path).zone_name(), None);
        fs::write(&path, b"{ not json").unwrap();
        assert_eq!(UserSettings::load(&path), UserSettings::default());
        for system in ["system", "System", " ", ""] {
            let s = UserSettings {
                time_zone: Some(system.into()),
                ..UserSettings::default()
            };
            assert_eq!(s.zone_name(), None, "{system:?}");
        }
    }
}
