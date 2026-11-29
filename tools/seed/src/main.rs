// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Glyphkeel contributors

//! `gk-seed --set S|L|hostile --seed N --out <dir> [--today YYYY-MM-DD]`

use std::io::Write as _;
use std::path::PathBuf;
use std::time::Instant;

use clap::Parser;
use gk_seed::DataSet;

/// Writes a deterministic test data set as an unpacked export archive.
#[derive(Debug, Parser)]
#[command(version)]
struct Args {
    /// Which data set: S (function tests), L (performance) or hostile.
    #[arg(long, value_parser = parse_set)]
    set: DataSet,
    /// The same seed always gives byte-identical output.
    #[arg(long, default_value_t = 1)]
    seed: u64,
    /// Target folder; must not exist yet or be empty.
    #[arg(long)]
    out: PathBuf,
    /// See the set from this day (YYYY-MM-DD, or `today` for the UTC date
    /// now): every date moves by the same days, so its recently closed
    /// tasks are recent then. S and L only; default: the set's fixed dates.
    #[arg(long, value_parser = parse_day)]
    today: Option<i64>,
}

/// Days since 1970-01-01 for `YYYY-MM-DD`, or for the UTC date now.
fn parse_day(s: &str) -> Result<i64, String> {
    if s == "today" {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|e| e.to_string())?;
        return Ok(i64::try_from(now.as_secs()).map_err(|e| e.to_string())? / 86_400);
    }
    let parts: Vec<i64> = s
        .split('-')
        .map(str::parse)
        .collect::<Result<_, _>>()
        .map_err(|_| format!("not a day {s:?}; use YYYY-MM-DD"))?;
    match parts[..] {
        [y, m, d] if (1..=12).contains(&m) && (1..=31).contains(&d) => {
            Ok(gk_seed::clock::days_from_civil(y, m, d))
        }
        _ => Err(format!("not a day {s:?}; use YYYY-MM-DD")),
    }
}

fn parse_set(s: &str) -> Result<DataSet, String> {
    DataSet::parse(s).ok_or_else(|| format!("unknown data set {s:?}; use S, L or hostile"))
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let started = Instant::now();
    let archive = gk_seed::generate_as_of(args.set, args.seed, args.today)?;
    let built = started.elapsed();
    archive.write_to(&args.out)?;
    let mut out = std::io::stdout().lock();
    writeln!(
        out,
        "data set {} (seed {}): {} files, {:.1} MB in {}; generated in {:.2} s, written in {:.2} s",
        args.set.name(),
        args.seed,
        archive.files.len(),
        archive.size() as f64 / 1_000_000.0,
        args.out.display(),
        built.as_secs_f64(),
        (started.elapsed() - built).as_secs_f64(),
    )?;
    Ok(())
}
