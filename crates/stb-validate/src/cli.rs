//! The logic of the `stb-validate` command, kept in the library so it can be unit tested.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};

use clap::{Parser, ValueEnum};

use crate::checks::External;
use crate::output::{github_annotations, markdown_summary};
use crate::report::Report;
use crate::track::TrackFolder;
use crate::validator::Validator;

/// Process exit code when every track passes.
pub const EXIT_PASS: u8 = 0;
/// Process exit code when a track fails validation.
pub const EXIT_FAIL: u8 = 1;
/// Process exit code when the command itself cannot run (bad folder, unknown check).
pub const EXIT_USAGE: u8 = 2;

/// How reports are printed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Format {
    /// Plain text, one line per check.
    Text,
    /// Plain text plus GitHub Actions annotations, for CI.
    Github,
}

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
    /// Output format.
    #[arg(long, value_enum, default_value_t = Format::Text)]
    pub format: Format,
    /// Append a Markdown summary to this file (in CI, `$GITHUB_STEP_SUMMARY`).
    #[arg(long)]
    pub summary: Option<PathBuf>,
    /// Also run an external loader: `ID=PROGRAM [ARGS...]`, given the track folder last.
    /// It reports with `error:` and `warning:` lines and a non-zero exit (see `checks::External`).
    #[arg(long, value_name = "ID=COMMAND")]
    pub external: Vec<String>,
}

/// An `ID=PROGRAM ARGS...` option as an external check.
///
/// # Errors
/// A message if there is no `=`, no id or no program.
pub fn parse_external(spec: &str) -> Result<External, String> {
    let bad = || format!("--external {spec:?} must look like ID=PROGRAM [ARGS...]");
    let (id, command) = spec.split_once('=').ok_or_else(bad)?;
    let mut words = command.split_whitespace().map(str::to_owned);
    let program = words.next().ok_or_else(bad)?;
    if id.trim().is_empty() {
        return Err(bad());
    }
    Ok(External::new(
        id.trim(),
        &program,
        &words.collect::<Vec<_>>(),
    ))
}

/// The validator the options ask for.
///
/// # Errors
/// A message naming an id in `--only` that no check has, or a malformed `--external`.
pub fn validator(cli: &Cli) -> Result<Validator, String> {
    let mut validator = Validator::builtin();
    for spec in &cli.external {
        validator = validator.with(Box::new(parse_external(spec)?));
    }
    if cli.only.is_empty() {
        return Ok(validator);
    }
    let known: Vec<String> = validator.ids().iter().map(|s| (*s).to_owned()).collect();
    if let Some(bad) = cli.only.iter().find(|id| !known.contains(id)) {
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

/// Appends every report's Markdown summary to `path`.
fn append_summary(path: &Path, reports: &[Report]) -> std::io::Result<()> {
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    for report in reports {
        file.write_all(markdown_summary(report).as_bytes())?;
    }
    Ok(())
}

/// Runs the command, writing reports to `out`, and returns the process exit code.
///
/// # Errors
/// Only if writing to `out` or the summary file fails.
pub fn run(cli: &Cli, out: &mut impl Write) -> std::io::Result<u8> {
    let validator = match validator(cli) {
        Ok(v) => v,
        Err(e) => return writeln!(out, "stb-validate: {e}").map(|()| EXIT_USAGE),
    };
    if cli.list {
        for (id, description) in validator.descriptions() {
            writeln!(out, "{id:<14} {description}")?;
        }
        return Ok(EXIT_PASS);
    }
    let reports = match validate_all(cli, &validator) {
        Ok(r) => r,
        Err(e) => return writeln!(out, "stb-validate: {e}").map(|()| EXIT_USAGE),
    };
    for (report, folder) in reports.iter().zip(&cli.tracks) {
        write!(out, "{}", report.to_text())?;
        if cli.format == Format::Github {
            write!(out, "{}", github_annotations(report, folder))?;
        }
    }
    if let Some(path) = &cli.summary {
        append_summary(path, &reports)?;
    }
    let passed = reports.iter().all(|r| r.passes(cli.strict));
    Ok(if passed { EXIT_PASS } else { EXIT_FAIL })
}

#[cfg(test)]
mod tests;
