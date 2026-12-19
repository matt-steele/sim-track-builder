//! Entry point of `stbg-pack`; the work is in [`stb_stbg::pack_cli`].

use std::process::ExitCode;

use clap::Parser;
use stb_stbg::pack_cli::{PackCli, execute};

fn main() -> ExitCode {
    // Parse the arguments, run, and hand the exit code to the shell.
    ExitCode::from(execute(&PackCli::parse()))
}
