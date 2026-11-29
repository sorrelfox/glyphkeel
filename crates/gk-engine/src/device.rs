// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! What belongs to this computer rather than to the workspace: the folders
//! of the git repositories linked to projects. The workspace keeps each
//! linked repository's name and web home; the folder is kept in the
//! person's own settings file, by project and repository ID, so another
//! computer (or a workspace imported from an archive) never reads this
//! computer's folders.

use std::collections::BTreeMap;
use std::path::PathBuf;

use gk_api::OpError;
use gk_core::Id;
use gk_store::UserSettings;

use crate::messages;

/// Where this computer's settings are kept.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeviceSettings {
    /// Nowhere: no repository has a folder here, and none can be given one.
    /// The engine's default, so that tests and other embedders never touch
    /// the person's own file.
    None,
    /// The person's own settings file ([`gk_store::user_settings_file`]).
    Personal,
    /// This settings file (for tests, and programs that keep it elsewhere).
    File(PathBuf),
}

impl DeviceSettings {
    fn file(&self) -> Option<PathBuf> {
        match self {
            Self::None => None,
            Self::Personal => gk_store::user_settings_file(),
            Self::File(file) => Some(file.clone()),
        }
    }

    fn load(&self) -> UserSettings {
        self.file()
            .map(|f| UserSettings::load(&f))
            .unwrap_or_default()
    }

    /// The folders here of project `project`'s repositories, by repository
    /// ID.
    #[must_use]
    pub(crate) fn paths(&self, project: Id) -> BTreeMap<String, String> {
        self.load()
            .git_repositories
            .remove(&project.to_string())
            .unwrap_or_default()
    }

    /// Keeps `path` as repository `repository`'s folder here, or forgets it.
    ///
    /// # Errors
    /// When there is no settings file, or it can't be written.
    pub(crate) fn set_path(
        &self,
        project: Id,
        repository: Id,
        path: Option<&str>,
    ) -> Result<(), OpError> {
        let Some(file) = self.file() else {
            return Err(messages::storage("git-no-device-settings", &[]));
        };
        let mut settings = UserSettings::load(&file);
        let of_project = settings
            .git_repositories
            .entry(project.to_string())
            .or_default();
        match path {
            Some(p) => {
                of_project.insert(repository.to_string(), p.to_owned());
            }
            None => {
                of_project.remove(&repository.to_string());
            }
        }
        settings.git_repositories.retain(|_, m| !m.is_empty());
        settings.save(&file).map_err(|e| {
            messages::storage(
                "git-device-settings-write",
                &[
                    ("path", file.display().to_string()),
                    ("error", e.to_string()),
                ],
            )
        })
    }
}
