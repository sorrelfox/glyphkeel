// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! Deterministic test data for Glyphkeel.
//!
//! The seed tool writes a data set as an unpacked export archive: the same
//! folder layout and records that the app's export uses, so the engine can
//! load it through its ordinary import. The same set and seed always give
//! byte-identical files. See `README.md` next to this crate for the layout.
//!
//! - **S**: three projects (one with two sub-projects), 200 tasks, 500
//!   comments, 50 files and 10 wiki pages. For function tests.
//! - **L**: one project with 20,000 tasks (1,000 of them open), 50,000
//!   comments, 2,000 files, 500 tasks with dates, 300 dependencies and 300
//!   wiki pages; 60 tasks closed in the two weeks before the set's day. For
//!   performance tests, seen from any day with [`generate_as_of`].
//! - **hostile**: Markdown, formulas, diagrams, SVG and names made to break
//!   the renderer, the sanitizer and the layout, with what must hold for each
//!   in `fixtures.json`.

pub mod archive;
pub mod blobs;
pub mod clock;
mod generate;
pub mod hostile;
pub mod model;
pub mod rng;
pub mod text;

pub use archive::Archive;

/// A data set the tool can write.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataSet {
    Small,
    Large,
    Hostile,
}

impl DataSet {
    /// The name used on the command line and in the manifest.
    pub fn name(self) -> &'static str {
        match self {
            Self::Small => "S",
            Self::Large => "L",
            Self::Hostile => "hostile",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "S" | "s" => Some(Self::Small),
            "L" | "l" => Some(Self::Large),
            "hostile" => Some(Self::Hostile),
            _ => None,
        }
    }
}

/// Builds a data set in memory.
pub fn generate(set: DataSet, seed: u64) -> anyhow::Result<Archive> {
    generate_as_of(set, seed, None)
}

/// The day a data set is seen from, as days since 1970-01-01: the day
/// after its last change. Recently closed means closed in the two weeks
/// before it. `None` for the hostile set, which has no such day.
pub fn as_of_day(set: DataSet) -> Option<i64> {
    (set != DataSet::Hostile).then(|| as_of_ms(set).div_euclid(clock::DAY_MS))
}

/// The moment the S or L set is seen from, with its fixed dates.
fn as_of_ms(set: DataSet) -> i64 {
    let specs = match set {
        DataSet::Large => generate::large(),
        _ => generate::small(),
    };
    generate::as_of(clock::anchor_ms(), &specs)
}

/// Builds a data set in memory as seen from day `today` (days since
/// 1970-01-01): every moment moves by the same time, so that the set's
/// last moment comes before `today` begins (midnight UTC), and what was
/// closed recently still is.
/// `None` keeps the fixed dates. The same set, seed and day always give
/// byte-identical files. The hostile set has fixed dates only.
pub fn generate_as_of(set: DataSet, seed: u64, today: Option<i64>) -> anyhow::Result<Archive> {
    let shift = match (today, as_of_day(set)) {
        (Some(today), Some(_)) => today * clock::DAY_MS - as_of_ms(set),
        (Some(_), None) => anyhow::bail!("the {} set has fixed dates", set.name()),
        (None, _) => 0,
    };
    let anchor = clock::anchor_ms() + shift;
    match set {
        DataSet::Small => generate::build(set.name(), seed, &generate::small(), anchor),
        DataSet::Large => generate::build(set.name(), seed, &generate::large(), anchor),
        DataSet::Hostile => hostile::build(seed),
    }
}
