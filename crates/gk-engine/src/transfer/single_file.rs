// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Exports that are one file the window made itself: a list's tasks as CSV
//! or JSON, a report as CSV, a chart as a picture. They follow the rule of
//! archive exports: an encrypted workspace seals them unless the person
//! turns that off for the export, and a plain workspace writes them as
//! they are.
//!
//! A sealed export is the file's content in one sealed file (see
//! `gk_store`'s sealed files), with the workspace's passphrase when this
//! program knows it, so that it opens on another computer with that
//! passphrase. Its name ends in [`SUFFIX`] (`list.csv.encrypted`), so that
//! no spreadsheet or image viewer takes it for the file itself.
//! `glyphkeel decrypt-export` and the CSV import open it.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use gk_api::OpError;
use gk_store::{SealWriter, WorkspaceLayout};

use super::sink::Seal;
use crate::messages;

/// What the name of an encrypted single-file export ends with.
pub const SUFFIX: &str = ".encrypted";

/// A written export: where it went, and whether it is encrypted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Written {
    /// The file written: the chosen one, with [`SUFFIX`] added when it is
    /// encrypted and the name didn't end with it.
    pub path: PathBuf,
    /// Whether it is encrypted.
    pub encrypted: bool,
}

/// Whether an export is encrypted: `encrypt` is what the person chose;
/// left out, it is when the workspace is.
#[must_use]
pub fn seals(layout: &WorkspaceLayout, encrypt: Option<bool>) -> bool {
    encrypt.unwrap_or_else(|| gk_store::workspace_seals(layout).is_some())
}

/// `path` with [`SUFFIX`] added, unless it ends with it already.
#[must_use]
pub fn encrypted_name(path: &Path) -> PathBuf {
    if plain_name(path).is_some() {
        return path.to_path_buf();
    }
    let mut name = path.as_os_str().to_owned();
    name.push(SUFFIX);
    PathBuf::from(name)
}

/// `path` without [`SUFFIX`]; `None` when it doesn't end with it, or is
/// nothing but it.
#[must_use]
pub fn plain_name(path: &Path) -> Option<PathBuf> {
    let name = path.file_name()?.to_str()?;
    let stem = name.strip_suffix(SUFFIX)?;
    (!stem.is_empty()).then(|| path.with_file_name(stem))
}

/// Writes `bytes` to `chosen`, replacing what is there. `encrypt` is what
/// the person chose; left out, an encrypted workspace seals it. A sealed
/// export's name gets [`SUFFIX`]; a file of that name that exists already
/// is not replaced, since the person didn't choose it. The content goes to
/// a temporary file next to the target, sealed as it is written, and is
/// renamed when complete, so a sealed export never touches the disk in
/// plain text.
pub fn write(
    layout: &WorkspaceLayout,
    chosen: &Path,
    bytes: &[u8],
    encrypt: Option<bool>,
) -> Result<Written, OpError> {
    let key = gk_store::workspace_seals(layout);
    let seal = match (seals(layout, encrypt), key) {
        (false, _) => None,
        (true, Some(key)) => Some(super::seal_with(layout, key)),
        (true, None) => {
            return Err(messages::error(
                gk_api::ErrorCode::Invalid,
                "transfer-encrypt-plain-workspace",
                &[],
            ));
        }
    };
    let target = if seal.is_some() {
        encrypted_name(chosen)
    } else {
        chosen.to_path_buf()
    };
    if target != chosen && fs::symlink_metadata(&target).is_ok() {
        return Err(messages::error(
            gk_api::ErrorCode::Invalid,
            "transfer-file-exists",
            &[("path", target.to_string_lossy().into_owned())],
        ));
    }
    let temp = temporary(&target);
    let written = write_to(&temp, bytes, seal.as_ref()).and_then(|()| fs::rename(&temp, &target));
    if let Err(e) = written {
        let _ = fs::remove_file(&temp);
        return Err(messages::error(
            gk_api::ErrorCode::Storage,
            "transfer-file-write-failed",
            &[
                ("path", target.to_string_lossy().into_owned()),
                ("error", e.to_string()),
            ],
        ));
    }
    Ok(Written {
        path: target,
        encrypted: seal.is_some(),
    })
}

/// The temporary name next to `target`.
fn temporary(target: &Path) -> PathBuf {
    let name = target
        .file_name()
        .map_or_else(|| "export".to_owned(), |n| n.to_string_lossy().into_owned());
    target.with_file_name(format!(".{name}.part"))
}

fn write_to(path: &Path, bytes: &[u8], seal: Option<&Seal>) -> io::Result<()> {
    let file = io::BufWriter::new(File::create(path)?);
    let file = match seal {
        None => {
            let mut file = file;
            file.write_all(bytes)?;
            file
        }
        Some(seal) => {
            let mut sealed = match seal {
                Seal::Passphrase(p) => SealWriter::with_passphrase(file, p)?,
                Seal::Key(key) => SealWriter::new(file, key)?,
            };
            sealed.write_all(bytes)?;
            sealed.finish()?
        }
    };
    file.into_inner()
        .map_err(io::IntoInnerError::into_error)?
        .sync_all()
}

/// Opens an export for reading its content: a sealed one (a single file
/// or an archive) with a passphrase this program knows (or the file key of
/// a workspace it has open), anything else as it is. With no passphrase
/// that opens it, the error asks for one (`details.passphrase =
/// "export"`), as an import does.
pub fn open(path: &Path) -> Result<gk_store::Content, OpError> {
    super::source::open_sealed(path).map_err(|rejected| rejected.error())
}

#[cfg(test)]
mod tests {
    use std::io::Read as _;

    use gk_store::{FileKey, Passphrase, WorkspaceLayout};
    use tempfile::TempDir;

    use super::{encrypted_name, open, plain_name, write};

    const SECRET: &[u8] = b"key,title\nTM-1,Quarterly salary review\n";

    fn layout(dir: &TempDir, sealed: bool) -> WorkspaceLayout {
        let layout = WorkspaceLayout::new(dir.path().join("Work"));
        std::fs::create_dir_all(layout.root()).unwrap();
        if sealed {
            let key = FileKey::generate().unwrap();
            gk_store::set_workspace_keys(layout.root(), Some(key.clone()), vec![key]);
        }
        layout
    }

    fn contains(haystack: &[u8], needle: &[u8]) -> bool {
        haystack.windows(needle.len()).any(|w| w == needle)
    }

    #[test]
    fn an_encrypted_workspace_seals_a_single_file_export_by_default() {
        let dir = TempDir::new().unwrap();
        let layout = layout(&dir, true);
        let chosen = dir.path().join("tasks.csv");
        let written = write(&layout, &chosen, SECRET, None).unwrap();
        assert!(written.encrypted);
        let target = dir.path().join("tasks.csv.encrypted");
        assert_eq!(written.path, target);
        assert!(!chosen.exists());
        let on_disk = std::fs::read(&target).unwrap();
        assert!(on_disk.starts_with(gk_store::SEALED_MAGIC));
        assert!(!contains(&on_disk, b"salary"));
        // Nothing else was left in the folder.
        let names: Vec<_> = std::fs::read_dir(dir.path())
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(names.len(), 2, "{names:?}");
        // This process has the workspace open, so its key opens it.
        let mut back = Vec::new();
        open(&target).unwrap().read_to_end(&mut back).unwrap();
        assert_eq!(back, SECRET);
    }

    #[test]
    fn turning_encryption_off_writes_the_plain_file() {
        let dir = TempDir::new().unwrap();
        let layout = layout(&dir, true);
        let target = dir.path().join("tasks.csv");
        let written = write(&layout, &target, SECRET, Some(false)).unwrap();
        assert!(!written.encrypted);
        assert_eq!(written.path, target);
        assert_eq!(std::fs::read(&target).unwrap(), SECRET);
    }

    #[test]
    fn a_plain_workspace_writes_plain_files_and_cannot_seal() {
        let dir = TempDir::new().unwrap();
        let layout = layout(&dir, false);
        let target = dir.path().join("chart.png");
        assert!(!write(&layout, &target, SECRET, None).unwrap().encrypted);
        assert_eq!(std::fs::read(&target).unwrap(), SECRET);
        let err = write(&layout, &target, SECRET, Some(true)).unwrap_err();
        assert_eq!(err.code, gk_api::ErrorCode::Invalid);
    }

    #[test]
    fn the_encrypted_name_is_added_once_and_never_replaces_another_file() {
        let dir = TempDir::new().unwrap();
        let layout = layout(&dir, true);
        let p = dir.path().join("list.csv");
        assert_eq!(encrypted_name(&p), dir.path().join("list.csv.encrypted"));
        let sealed = dir.path().join("list.csv.encrypted");
        assert_eq!(encrypted_name(&sealed), sealed);
        assert_eq!(plain_name(&sealed), Some(p.clone()));
        assert_eq!(plain_name(&p), None);
        assert_eq!(plain_name(&dir.path().join(".encrypted")), None);
        // Chosen with the suffix: written there, replacing it.
        write(&layout, &sealed, SECRET, None).unwrap();
        assert_eq!(write(&layout, &sealed, SECRET, None).unwrap().path, sealed);
        // Chosen without it, while the suffixed file exists: refused.
        let err = write(&layout, &p, SECRET, None).unwrap_err();
        assert_eq!(err.details["message_id"], "transfer-file-exists", "{err:?}");
    }

    #[test]
    fn a_passphrase_sealed_export_needs_its_passphrase() {
        let dir = TempDir::new().unwrap();
        let target = dir.path().join("report.csv");
        let pass = Passphrase::new("single file export passphrase").unwrap();
        let seal = super::Seal::Passphrase(pass.clone());
        super::write_to(&target, SECRET, Some(&seal)).unwrap();
        assert!(!contains(&std::fs::read(&target).unwrap(), b"salary"));
        let err = open(&target).unwrap_err();
        assert_eq!(err.details["passphrase"], "export", "{err:?}");
        gk_store::remember_passphrase(&Passphrase::new("a wrong one").unwrap());
        assert_eq!(open(&target).unwrap_err().details["passphrase"], "export");
        gk_store::remember_passphrase(&pass);
        let mut back = Vec::new();
        open(&target).unwrap().read_to_end(&mut back).unwrap();
        assert_eq!(back, SECRET);
    }
}
