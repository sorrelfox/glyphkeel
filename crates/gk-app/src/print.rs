// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Printing the page's print sheet to a PDF file, without the network and
//! without a print dialog: the system web view lays the sheet out in pages
//! and writes a vector PDF, with its text as text.
//!
//! The page puts the sheet in place first (its print style shows only the
//! sheet), then asks for the file here; the person chooses where it goes in
//! the system's save dialog. On Linux, WebKitGTK prints into this run's
//! private folder (in memory where the system has a runtime folder), and
//! the file is then saved by the rule of the window's other exports
//! (`gk_engine::transfer::single_file`): in an encrypted workspace sealed
//! unless the person turned that off, named `….pdf.encrypted`, written to a
//! temporary file and renamed. Elsewhere the answer is `null` and the page
//! opens the system's print dialog, which saves PDF files too.

use std::path::Path;
use std::sync::Arc;

use gk_api::OpError;
use serde::Deserialize;
use tauri::{State, WebviewWindow};

use crate::files::{blocking, dialog, private_copies, safe_name, write_export};
use crate::ipc::Workspace;

/// The paper a PDF is laid out on, in landscape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Paper {
    /// ISO A4, 297 by 210 millimetres.
    A4,
    /// US Letter, 11 by 8.5 inches.
    Letter,
}

impl Paper {
    /// The paper's name as GTK knows it.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    fn gtk_name(self) -> &'static str {
        match self {
            Paper::A4 => "iso_a4",
            Paper::Letter => "na_letter",
        }
    }
}

/// The name a PDF file gets: the page's, ending in `.pdf`.
fn pdf_name(name: &str) -> String {
    let name = safe_name(name);
    if name.to_ascii_lowercase().ends_with(".pdf") {
        name
    } else {
        format!("{name}.pdf")
    }
}

/// Prints the page's print sheet to a PDF file the person chooses, named
/// `name` to begin with, on `paper` in landscape; `encrypt` is the
/// person's choice in an encrypted workspace (left out: as the workspace).
/// `Some(true)` once saved, `Some(false)` when the person cancelled, `None`
/// where the web view can't print to a file (the page then opens the print
/// dialog).
#[tauri::command]
pub(crate) async fn save_pdf(
    window: WebviewWindow,
    workspace: State<'_, Arc<Workspace>>,
    name: String,
    paper: Paper,
    encrypt: Option<bool>,
) -> Result<Option<bool>, OpError> {
    if !cfg!(target_os = "linux") {
        let _ = (&window, &workspace, paper, encrypt);
        return Ok(None);
    }
    let layout = workspace
        .layout()
        .ok_or_else(|| crate::messages::error("workspace-closed", &[], OpError::storage))?;
    let name = pdf_name(&name);
    // An encrypted export's name says so (`plan.pdf.encrypted`).
    let suggested = if gk_engine::transfer::single_file::seals(&layout, encrypt) {
        gk_engine::transfer::single_file::encrypted_name(Path::new(&name))
            .to_string_lossy()
            .into_owned()
    } else {
        name
    };
    let chosen = dialog::choose(&window, dialog::Mode::Save(suggested)).await?;
    let Some(target) = chosen.into_iter().next() else {
        return Ok(Some(false));
    };
    // The chosen name may end with the ending already; the rule adds it once.
    let target = gk_engine::transfer::single_file::plain_name(&target).unwrap_or(target);
    let printed = private_file()?;
    let result = print_to(&window, &printed, paper).await;
    let saved = match result {
        Ok(()) => {
            let from = printed.clone();
            blocking(move || save_printed(&layout, &from, &target, encrypt)).await
        }
        Err(e) => Err(e),
    };
    let _ = std::fs::remove_file(&printed);
    saved.map(|_| Some(true))
}

/// Saves the PDF the web view printed to `printed` where the person chose,
/// by the rule of the window's exports.
fn save_printed(
    layout: &gk_store::WorkspaceLayout,
    printed: &Path,
    target: &Path,
    encrypt: Option<bool>,
) -> Result<gk_engine::transfer::single_file::Written, OpError> {
    let bytes = std::fs::read(printed).map_err(|e| failed(&e.to_string()))?;
    write_export(layout, target, &bytes, encrypt)
}

/// A new file name in this run's private folder, for the web view to print
/// into before the file is saved where the person chose.
fn private_file() -> Result<std::path::PathBuf, OpError> {
    let folder = private_copies::folder().map_err(|e| failed(&e.to_string()))?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    Ok(folder.join(format!("print-{stamp}.pdf")))
}

fn failed(error: &str) -> OpError {
    crate::messages::error(
        "pdf-save-failed",
        &[("error", error.to_owned())],
        OpError::storage,
    )
}

#[cfg(target_os = "linux")]
async fn print_to(
    window: &WebviewWindow,
    target: &std::path::Path,
    paper: Paper,
) -> Result<(), OpError> {
    use webkit2gtk::PrintOperationExt;

    let failed = |error: String| failed(&error);
    let uri = gtk::glib::filename_to_uri(target, None).map_err(|e| failed(e.to_string()))?;
    let (sender, receiver) = tauri::async_runtime::channel::<Result<(), String>>(1);
    window
        .with_webview(move |webview| {
            let view = webview.inner();
            let operation = webkit2gtk::PrintOperation::new(&view);
            let settings = gtk::PrintSettings::new();
            settings.set_printer("Print to File");
            settings.set(gtk::PRINT_SETTINGS_OUTPUT_FILE_FORMAT, Some("pdf"));
            settings.set(gtk::PRINT_SETTINGS_OUTPUT_URI, Some(uri.as_str()));
            let setup = gtk::PageSetup::new();
            setup.set_paper_size(&gtk::PaperSize::new(Some(paper.gtk_name())));
            setup.set_orientation(gtk::PageOrientation::Landscape);
            for side in [
                gtk::PageSetup::set_top_margin,
                gtk::PageSetup::set_bottom_margin,
                gtk::PageSetup::set_left_margin,
                gtk::PageSetup::set_right_margin,
            ] {
                side(&setup, 10.0, gtk::Unit::Mm);
            }
            operation.set_print_settings(&settings);
            operation.set_page_setup(&setup);
            let done = sender.clone();
            operation.connect_finished(move |_| {
                let _ = done.try_send(Ok(()));
            });
            let failed = sender;
            operation.connect_failed(move |_, error| {
                let _ = failed.try_send(Err(error.to_string()));
            });
            operation.print();
        })
        .map_err(|e| failed(e.to_string()))?;
    let mut receiver = receiver;
    match receiver.recv().await {
        Some(Ok(())) => Ok(()),
        Some(Err(error)) => Err(failed(error)),
        None => Err(failed(String::new())),
    }
}

#[cfg(not(target_os = "linux"))]
async fn print_to(
    _window: &WebviewWindow,
    _target: &std::path::Path,
    _paper: Paper,
) -> Result<(), OpError> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::PoisonError;

    use gk_engine::{Confirmation, EngineConfig, Role};
    use gk_store::WorkspaceLayout;
    use tempfile::TempDir;

    /// A printed PDF is saved as the window's other exports are: plain in
    /// a plain workspace; sealed, named `….pdf.encrypted` and with no plain
    /// text anywhere in the folder in an encrypted one, unless turned off.
    #[test]
    fn a_printed_pdf_follows_the_rule_of_window_exports() {
        use std::io::Read as _;
        let secret: &[u8] = b"%PDF-1.7\n(Quarterly salary review) Tj\n%%EOF\n";
        let has_secret = |path: &Path| {
            std::fs::read(path)
                .unwrap()
                .windows(6)
                .any(|w| w == b"salary")
        };
        let printed_in = TempDir::new().unwrap();
        let printed = printed_in.path().join("print.pdf");
        std::fs::write(&printed, secret).unwrap();
        let out = TempDir::new().unwrap();
        let dir = TempDir::new().unwrap();
        let layout = WorkspaceLayout::new(dir.path().join("Personal"));
        let ws = Workspace::open(&layout, EngineConfig::new(Role::App), Confirmation::Refuse);
        let plain = out.path().join("plain.pdf");
        let written = save_printed(&layout, &printed, &plain, None).unwrap();
        assert!(!written.encrypted);
        assert!(has_secret(&plain));
        ws.close();
        if !gk_store::encryption_available() {
            return;
        }
        let _turn = crate::PASSPHRASE_TESTS
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        gk_engine::encryption::change(
            &layout,
            None,
            &gk_engine::encryption::Change::Encrypt(
                gk_store::Passphrase::new("pdf export test passphrase").unwrap(),
            ),
            1,
            "test",
        )
        .unwrap();
        let ws = Workspace::open(&layout, EngineConfig::new(Role::App), Confirmation::Refuse);
        let chosen = out.path().join("Plan Gantt chart.pdf");
        let written = save_printed(&layout, &printed, &chosen, None).unwrap();
        assert!(written.encrypted);
        assert_eq!(
            written.path,
            out.path().join("Plan Gantt chart.pdf.encrypted")
        );
        assert!(!chosen.exists());
        let mut back = Vec::new();
        gk_engine::transfer::single_file::open(&written.path)
            .unwrap()
            .read_to_end(&mut back)
            .unwrap();
        assert_eq!(back, secret);
        // Nothing in the folder is readable, and no temporary file is left.
        for item in std::fs::read_dir(out.path()).unwrap().flatten() {
            let path = item.path();
            if path != plain {
                assert!(!has_secret(&path), "plain text in {}", path.display());
                assert!(!std::fs::read(&path).unwrap().starts_with(b"%PDF"));
                assert!(!path.to_string_lossy().ends_with(".part"));
            }
        }
        // Turned off for this export: a plain PDF.
        let off = out.path().join("off.pdf");
        let written = save_printed(&layout, &printed, &off, Some(false)).unwrap();
        assert!(!written.encrypted);
        assert!(has_secret(&off));
        ws.close();
    }

    #[test]
    fn a_pdf_name_ends_in_pdf_and_is_safe() {
        assert_eq!(pdf_name("Plan"), "Plan.pdf");
        assert_eq!(pdf_name("Plan.PDF"), "Plan.PDF");
        assert!(!pdf_name("a/b").contains('/'));
        assert_eq!(Paper::A4.gtk_name(), "iso_a4");
        let letter: Paper = serde_json::from_str("\"letter\"").unwrap_or(Paper::A4);
        assert_eq!(letter, Paper::Letter);
    }
}
