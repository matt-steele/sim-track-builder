//! `stbg-check`: checks `.stbg` packages and sets the exit code for scripts and CI.

use std::process::ExitCode;

use clap::Parser;
use stb_stbg::cli::{Cli, EXIT_ERROR, run};

fn main() -> ExitCode {
    // Parse (clap prints usage errors and exits itself), run, and pass the verdict on.
    let cli = Cli::parse();
    match run(&cli, &mut std::io::stdout()) {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            eprintln!("stbg-check: {e}");
            ExitCode::from(EXIT_ERROR)
        }
    }
}
