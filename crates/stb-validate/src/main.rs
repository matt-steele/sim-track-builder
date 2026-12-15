//! `stb-validate`: checks exported track folders and sets the exit code for CI.

use std::process::ExitCode;

use clap::Parser;
use stb_validate::cli::{Cli, EXIT_USAGE, run};

fn main() -> ExitCode {
    // Parse (clap prints usage errors and exits itself), run, and pass the verdict on as the exit code.
    let cli = Cli::parse();
    match run(&cli, &mut std::io::stdout()) {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            eprintln!("stb-validate: {e}");
            ExitCode::from(EXIT_USAGE)
        }
    }
}
