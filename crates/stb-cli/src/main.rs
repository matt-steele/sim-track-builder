//! `stb-export`: the command-line front end of the track builder core.

use std::process::ExitCode;

use clap::Parser;
use stb_cli::{Cli, run};

fn main() -> ExitCode {
    // Parse (clap prints usage errors and exits itself), run, and report failures on stderr.
    let cli = Cli::parse();
    match run(&cli, &mut std::io::stdout()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("stb-export: {e}");
            ExitCode::FAILURE
        }
    }
}
