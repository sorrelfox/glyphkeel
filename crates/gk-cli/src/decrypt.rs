// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! `glyphkeel decrypt-export <file> [--output <path>]`: the plain content
//! of an encrypted export, such as a CSV file or a chart an encrypted
//! workspace saved, or an encrypted archive. The passphrase comes from
//! `GLYPHKEEL_PASSPHRASE` or is asked on the terminal. The content goes to
//! a new file: the one `--output` names, else the export's name without
//! `.encrypted` (`list.csv.encrypted` → `list.csv`). `--output -`, or a
//! name without that ending and no `--output`, sends it to standard
//! output.

use std::io::{IsTerminal, Write};
use std::path::PathBuf;

use clap::{Arg, ArgMatches, Command};
use gk_api::OpError;
use serde_json::json;

use crate::messages::{self, text};
use crate::passphrase;

/// The command's word.
pub(crate) const DECRYPT_EXPORT: &str = "decrypt-export";

/// Tries with a passphrase asked on the terminal before the command gives up.
const TRIES: usize = 3;

/// The command's definition.
pub(crate) fn command() -> Command {
    Command::new(DECRYPT_EXPORT)
        .about(text("cli-decrypt-export-about", &[]))
        .long_about(text("cli-decrypt-export-long", &[]))
        .arg(
            Arg::new("file")
                .required(true)
                .value_name(text("cli-decrypt-export-file-value", &[]))
                .value_parser(clap::value_parser!(PathBuf))
                .help(text("cli-decrypt-export-file-help", &[])),
        )
        .arg(
            Arg::new("output")
                .long("output")
                .short('o')
                .value_name(text("cli-decrypt-export-output-value", &[]))
                .value_parser(clap::value_parser!(PathBuf))
                .help(text("cli-decrypt-export-output-help", &[])),
        )
}

/// What the command did: `None` when the content went to standard output,
/// else the lines for people and the JSON.
pub(crate) fn run(m: &ArgMatches) -> Result<Option<(String, serde_json::Value)>, OpError> {
    let file = m
        .get_one::<PathBuf>("file")
        .unwrap_or_else(|| unreachable!("required by the definition"));
    let output = m.get_one::<PathBuf>("output");
    let shown = file.to_string_lossy().into_owned();
    let sealed = gk_store::looks_sealed(file).map_err(|e| {
        messages::error(
            "cli-decrypt-export-unreadable",
            &[("path", shown.clone()), ("error", e.to_string())],
            OpError::invalid,
        )
    })?;
    if !sealed {
        return Err(messages::error(
            "cli-decrypt-export-not-encrypted",
            &[("path", shown)],
            OpError::invalid,
        ));
    }
    let mut content = open(file)?;
    let output = match output {
        Some(path) if path.as_os_str() == "-" => None,
        Some(path) => Some(path.clone()),
        None => gk_engine::transfer::single_file::plain_name(file),
    };
    let Some(output) = output.as_ref() else {
        if std::io::stdout().is_terminal() {
            return Err(messages::hint(
                messages::error("cli-decrypt-export-terminal", &[], OpError::invalid),
                "cli-decrypt-export-terminal-hint",
                &[],
            ));
        }
        let mut stdout = std::io::stdout().lock();
        return match std::io::copy(&mut content, &mut stdout).and_then(|_| stdout.flush()) {
            Ok(()) => Ok(None),
            Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => Ok(None),
            Err(e) => Err(failed(&e)),
        };
    };
    let target = output.to_string_lossy().into_owned();
    // A new file only: the person names where the plain copy goes, and
    // nothing already there is replaced.
    let mut out = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output)
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::AlreadyExists {
                messages::error(
                    "cli-decrypt-export-exists",
                    &[("path", target.clone())],
                    OpError::invalid,
                )
            } else {
                failed(&e)
            }
        })?;
    let copied = std::io::copy(&mut content, &mut out).and_then(|n| out.sync_all().map(|()| n));
    let size = match copied {
        Ok(n) => n,
        Err(e) => {
            drop(out);
            // A sealed file that fails part way leaves no partial copy.
            let _ = std::fs::remove_file(output);
            return Err(if gk_store::seal_problem(&e).is_some() {
                messages::error(
                    "cli-decrypt-export-damaged",
                    &[("path", shown)],
                    OpError::invalid,
                )
            } else {
                failed(&e)
            });
        }
    };
    let line = text("cli-decrypt-export-done", &[("path", target.clone())]);
    Ok(Some((line, json!({ "path": target, "size": size }))))
}

/// The export opened, asking for its passphrase on the terminal when none
/// this program knows opens it.
fn open(file: &std::path::Path) -> Result<gk_store::Content, OpError> {
    let mut asked = 0;
    loop {
        match gk_engine::transfer::single_file::open(file) {
            Err(err) if passphrase::wants_export_passphrase(&err) && asked < TRIES => {
                if asked > 0 {
                    eprintln!("{}", text("cli-passphrase-export-wrong", &[]));
                }
                asked += 1;
                if !passphrase::ask_export()? {
                    return Err(err);
                }
            }
            other => return other,
        }
    }
}

fn failed(e: &std::io::Error) -> OpError {
    messages::error(
        "cli-decrypt-export-failed",
        &[("error", e.to_string())],
        OpError::storage,
    )
}
