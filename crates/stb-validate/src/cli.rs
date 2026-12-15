//! The logic of the `stb-validate` command, kept in the library so it can be unit tested.

use std::io::Write;
use std::path::PathBuf;

use clap::Parser;

use crate::report::Report;
use crate::track::TrackFolder;
use crate::validator::Validator;

/// Process exit code when every track passes.
pub const EXIT_PASS: u8 = 0;
/// Process exit code when a track fails validation.
pub const EXIT_FAIL: u8 = 1;
/// Process exit code when the command itself cannot run (bad folder, unknown check).
pub const EXIT_USAGE: u8 = 2;

/// The command line.
#[derive(Debug, Parser)]
#[command(
    name = "stb-validate",
    version,
    about = "Check exported AC1 track folders the way Assetto Corsa and Formula Libre read them"
)]
pub struct Cli {
    /// Track folders to check, such as `tracks/stb_oval`.
    #[arg(required_unless_present = "list")]
    pub tracks: Vec<PathBuf>,
    /// Fail on warnings as well as errors.
    #[arg(long)]
    pub strict: bool,
    /// Run only these checks (comma separated ids; see --list).
    #[arg(long, value_delimiter = ',')]
    pub only: Vec<String>,
    /// List the checks and exit.
    #[arg(long)]
    pub list: bool,
}

/// The validator the options ask for.
///
/// # Errors
/// A message naming an id in `--only` that no check has.
pub fn validator(cli: &Cli) -> Result<Validator, String> {
    let validator = Validator::builtin();
    if cli.only.is_empty() {
        return Ok(validator);
    }
    let known = validator.ids();
    if let Some(bad) = cli.only.iter().find(|id| !known.contains(&id.as_str())) {
        return Err(format!("unknown check {bad}; known: {}", known.join(", ")));
    }
    let only: Vec<&str> = cli.only.iter().map(String::as_str).collect();
    Ok(validator.only(&only))
}

/// Opens and validates each track, returning the reports.
///
/// # Errors
/// A message if a folder cannot be opened.
pub fn validate_all(cli: &Cli, validator: &Validator) -> Result<Vec<Report>, String> {
    cli.tracks
        .iter()
        .map(|path| {
            let track = TrackFolder::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
            Ok(validator.run(&track))
        })
        .collect()
}

/// Runs the command, writing reports to `out`, and returns the process exit code.
///
/// # Errors
/// Only if writing to `out` fails.
pub fn run(cli: &Cli, out: &mut impl Write) -> std::io::Result<u8> {
    let validator = match validator(cli) {
        Ok(v) => v,
        Err(e) => return writeln!(out, "stb-validate: {e}").map(|()| EXIT_USAGE),
    };
    if cli.list {
        for check in Validator::builtin().descriptions() {
            writeln!(out, "{:<14} {}", check.0, check.1)?;
        }
        return Ok(EXIT_PASS);
    }
    let reports = match validate_all(cli, &validator) {
        Ok(r) => r,
        Err(e) => return writeln!(out, "stb-validate: {e}").map(|()| EXIT_USAGE),
    };
    for report in &reports {
        write!(out, "{}", report.to_text())?;
    }
    let passed = reports.iter().all(|r| r.passes(cli.strict));
    Ok(if passed { EXIT_PASS } else { EXIT_FAIL })
}

#[cfg(test)]
mod tests;
