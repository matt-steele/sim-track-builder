//! The `stbg-pack` command: packs a handoff folder into a `.stbg` without an engine (so the
//! engine's load check is skipped; the headless Godot tool runs the same job with it).

use std::path::PathBuf;

use clap::Parser;

use crate::tool::{NoEngine, run};

/// The command line.
#[derive(Debug, Parser)]
#[command(
    name = "stbg-pack",
    version,
    about = "Pack a handoff folder into a .stbg track package (docs/stbg/handoff/)"
)]
pub struct PackCli {
    /// The handoff folder headless Blender wrote.
    pub handoff: PathBuf,
    /// The package folder to create, such as `out/cholla_ridge.stbg` (must not hold files).
    pub out: PathBuf,
    /// A file to append progress lines to while the job runs.
    #[arg(long)]
    pub progress: Option<PathBuf>,
}

/// Runs the command and returns its exit code (0 passed, 1 failed, 2 could not run).
#[must_use]
pub fn execute(cli: &PackCli) -> u8 {
    // No engine here, so loading is skipped; the report still carries the checker's findings.
    run(&cli.handoff, &cli.out, cli.progress.as_deref(), &NoEngine)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::write_example_handoff;

    #[test]
    fn execute_packs_the_handoff_named_on_the_command_line() {
        let handoff = write_example_handoff(1);
        let work = tempfile::tempdir().expect("temp dir");
        let out = work.path().join("t.stbg");
        let progress = work.path().join("p.txt");
        let args = [
            "stbg-pack",
            handoff.path().to_str().expect("utf8"),
            out.to_str().expect("utf8"),
            "--progress",
            progress.to_str().expect("utf8"),
        ];
        let cli = PackCli::try_parse_from(args).expect("parses");
        assert_eq!(execute(&cli), 0);
        assert!(out.join("manifest.json").is_file());
        assert!(
            std::fs::read_to_string(progress)
                .expect("reads")
                .contains("DONE")
        );
    }
}
