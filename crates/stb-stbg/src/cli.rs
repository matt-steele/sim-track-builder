//! The `stbg-check` command, kept in the library so it can be unit tested. Exit codes match
//! stb-plus (0 passed, 1 failed, 2 could not run), so the editor reads both the same way.

use std::io::{self, Write};
use std::path::PathBuf;

use clap::Parser;

use crate::finding::Severity;
use crate::package::check_package;

/// Exit code when every package passes.
pub const EXIT_OK: u8 = 0;
/// Exit code when a package has errors (or warnings, with `--strict`).
pub const EXIT_FAILED: u8 = 1;
/// Exit code when a package cannot be read at all.
pub const EXIT_ERROR: u8 = 2;

/// The command line.
#[derive(Debug, Parser)]
#[command(
    name = "stbg-check",
    version,
    about = "Check .stbg track packages against the format spec (docs/stbg/)"
)]
pub struct Cli {
    /// Package folders to check, such as `out/cholla_ridge.stbg`.
    #[arg(required = true)]
    pub packages: Vec<PathBuf>,
    /// Fail on warnings as well as errors.
    #[arg(long)]
    pub strict: bool,
}

/// Checks every package, printing one line per finding and a verdict per package; returns
/// the exit code (the worst over all packages).
///
/// # Errors
/// When writing to `out` fails.
pub fn run(cli: &Cli, out: &mut impl Write) -> io::Result<u8> {
    // Check each package in turn; an unreadable one is the worst outcome.
    let mut code = EXIT_OK;
    for root in &cli.packages {
        let report = match check_package(root) {
            Ok(report) => report,
            Err(why) => {
                writeln!(out, "error: {why}")?;
                code = EXIT_ERROR;
                continue;
            }
        };
        for finding in &report.findings {
            writeln!(out, "{finding}")?;
        }
        let errors = report
            .findings
            .iter()
            .filter(|f| f.severity == Severity::Error)
            .count();
        let warnings = report.findings.len() - errors;
        let failed = errors > 0 || (cli.strict && warnings > 0);
        let verdict = if failed { "failed" } else { "passed" };
        writeln!(
            out,
            "{}: {verdict} ({errors} errors, {warnings} warnings)",
            root.display()
        )?;
        if failed {
            code = code.max(EXIT_FAILED);
        }
    }
    Ok(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs the command on `args` and returns its exit code and output.
    fn run_args(args: &[&str]) -> (u8, String) {
        let cli = Cli::try_parse_from(std::iter::once("stbg-check").chain(args.iter().copied()))
            .expect("parses");
        let mut out = Vec::new();
        let code = run(&cli, &mut out).expect("writes");
        (code, String::from_utf8(out).expect("utf8"))
    }

    #[test]
    fn run_reports_an_unreadable_package_with_exit_code_2() {
        let (code, out) = run_args(&["/no/such/package.stbg"]);
        assert_eq!(code, EXIT_ERROR);
        assert!(out.starts_with("error: /no/such/package.stbg is not a folder"));
    }

    #[test]
    fn run_passes_warnings_unless_strict_and_fails_errors() {
        let dir = crate::testing::write_example_package();
        std::fs::write(dir.path().join("textures/spare.png"), b"x").expect("write");
        let path = dir.path().to_str().expect("utf8 path");
        let (code, out) = run_args(&[path]);
        assert_eq!(code, EXIT_OK, "{out}");
        assert!(out.contains("passed (0 errors, 1 warnings)"));
        assert_eq!(run_args(&["--strict", path]).0, EXIT_FAILED);
        std::fs::remove_file(dir.path().join("meshes/road_x0_z0.glb")).expect("remove");
        let (code, out) = run_args(&[path]);
        assert_eq!(code, EXIT_FAILED);
        assert!(out.contains("not in the package"));
    }
}
