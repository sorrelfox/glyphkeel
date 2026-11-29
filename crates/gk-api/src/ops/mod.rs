// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! The operations, by area, with their input and output types.
//!
//! Inputs refuse unknown fields, so a misspelt field is an error rather than
//! a silent no-op. Outputs leave absent values out instead of writing `null`.

/// Declares an operation type: `op!(Name, "area.verb", Input, Output)`.
macro_rules! op {
    ($(#[$doc:meta])* $name:ident, $id:literal, $input:ty, $output:ty) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy)]
        pub struct $name;

        impl $crate::catalog::Operation for $name {
            const ID: &'static str = $id;
            type Input = $input;
            type Output = $output;
        }
    };
}

pub mod agent;
pub mod automation;
pub mod backup;
pub mod baseline;
pub mod board;
pub mod bulk;
pub mod calendar;
pub mod comment;
pub mod common;
pub mod csv_import;
pub mod dashboard;
pub mod date;
pub mod description;
pub mod digest;
pub mod draft;
pub mod field;
pub mod file;
pub mod folder;
pub mod git;
pub mod history;
pub mod link;
pub mod planning;
pub mod project;
pub mod proposal;
pub mod query;
pub mod recurrence;
pub mod report;
pub mod rules;
pub mod schedule;
pub mod search;
pub mod settings;
pub mod sprint;
pub mod start;
pub mod task;
pub mod task_context;
pub mod template;
pub mod time;
pub mod today;
pub mod tool_import;
pub mod transfer;
pub mod trash;
pub mod version;
pub mod view;
pub mod wiki;
pub mod wiki_mirror;
pub mod workdays;
pub mod workload;
pub mod workspace;
