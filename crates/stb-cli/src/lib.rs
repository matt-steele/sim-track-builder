//! The logic of `stb-export`, kept in a library so it can be unit tested;
//! `main.rs` only parses arguments, calls [`run`] and sets the exit code.

// Tests are exempt from the function length limit, as in the TypeScript lint rules.
#![cfg_attr(test, allow(clippy::too_many_lines))]

use std::error::Error;
use std::io::Write;
use std::path::{Path, PathBuf};

use clap::{Args, Parser, Subcommand, ValueEnum};
use stb_core::editor::{Editor, open_file};
use stb_core::export::{ExportSpec, build_track_files_with_ai, prepare_line, verify, write_files};
use stb_core::layout::{FileError, MAX_FILE_BYTES};
use stb_core::line::ai_centreline;
use stb_core::track::{Centreline, CentrelineSource, OvalSpec, Turn};

/// Track id used by `oval` when none is given.
pub const DEFAULT_OVAL_ID: &str = "stb_oval";
/// Track id used by `layout` when none is given.
pub const DEFAULT_LAYOUT_ID: &str = "stb_layout";

/// The command line.
#[derive(Debug, Parser)]
#[command(
    name = "stb-export",
    version,
    about = "Export a track folder for Assetto Corsa"
)]
pub struct Cli {
    /// What to export. With none, the program prints its version and stops.
    #[command(subcommand)]
    pub command: Option<Command>,
}

/// The things the tool can export.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// A flat oval: two straights joined by two half-circle turns.
    Oval(OvalArgs),
    /// A closed layout saved by the editor (`.stbtrack` or a save file).
    Layout(LayoutArgs),
}

/// Settings for the `layout` command.
#[derive(Debug, Args)]
pub struct LayoutArgs {
    /// The track file to read.
    #[arg(long)]
    pub file: PathBuf,
    /// Folder to write the track folder into; `<out>/<id>/` is created.
    #[arg(long)]
    pub out: PathBuf,
    /// Track id: the folder name and the `.kn5` name.
    #[arg(long, default_value = DEFAULT_LAYOUT_ID)]
    pub id: String,
    /// Side of the generated textures, pixels.
    #[arg(long)]
    pub texture_size: Option<u32>,
}

/// Which way the oval's turns go.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum TurnArg {
    /// Towards the left of the direction of travel.
    Left,
    /// Towards the right.
    Right,
}

/// Settings for the `oval` command. Anything left out uses the core's default.
#[derive(Debug, Args)]
#[command(allow_negative_numbers = true)]
pub struct OvalArgs {
    /// Folder to write the track folder into; `<out>/<id>/` is created.
    #[arg(long)]
    pub out: PathBuf,
    /// Track id: the folder name and the `.kn5` name.
    #[arg(long, default_value = DEFAULT_OVAL_ID)]
    pub id: String,
    /// Length of each straight, metres.
    #[arg(long)]
    pub straight: Option<f64>,
    /// Turn radius to the centreline, metres.
    #[arg(long)]
    pub radius: Option<f64>,
    /// Road width, metres.
    #[arg(long)]
    pub width: Option<f64>,
    /// Direction of the turns.
    #[arg(long, value_enum)]
    pub turn: Option<TurnArg>,
    /// Side of the generated textures, pixels.
    #[arg(long)]
    pub texture_size: Option<u32>,
}

impl OvalArgs {
    /// The oval these arguments describe, with the core's defaults for anything not given.
    #[must_use]
    pub fn oval_spec(&self) -> OvalSpec {
        let base = OvalSpec::default();
        OvalSpec {
            straight_m: self.straight.unwrap_or(base.straight_m),
            radius_m: self.radius.unwrap_or(base.radius_m),
            width_m: self.width.unwrap_or(base.width_m),
            turn: match self.turn {
                Some(TurnArg::Left) => Turn::Left,
                Some(TurnArg::Right) => Turn::Right,
                None => base.turn,
            },
            ..base
        }
    }
}

/// Runs the parsed command, writing progress to `out`.
///
/// # Errors
/// Any error from building, checking or writing the track, as a boxed error.
pub fn run(cli: &Cli, out: &mut impl Write) -> Result<(), Box<dyn Error>> {
    match &cli.command {
        None => writeln!(out, "stb-export {}", stb_core::VERSION)?,
        Some(Command::Oval(args)) => export_oval(args, out)?,
        Some(Command::Layout(args)) => export_layout(args, out)?,
    }
    Ok(())
}

/// Reads a layout file, fits the start line and grass to it, then builds, checks and writes it.
fn export_layout(args: &LayoutArgs, out: &mut impl Write) -> Result<(), Box<dyn Error>> {
    // Check the size before reading, so a huge or endless file is refused rather than loaded.
    if std::fs::metadata(&args.file)?.len() > MAX_FILE_BYTES as u64 {
        return Err(Box::new(FileError::TooLarge));
    }
    let text = std::fs::read_to_string(&args.file)?;
    // The editor model reads the layout and the file's racing line edits, and builds the line.
    let mut editor = Editor::default();
    editor.open(open_file(&text)?, 0)?;
    let line = editor.layout().centreline()?;
    let mut spec = ExportSpec::new(&args.id);
    if let Some(side) = args.texture_size {
        spec.texture_side = side;
    }
    let (line, spec) = prepare_line(&line, &spec)?;
    // The AI drives the racing line, starting where the road's start line now is.
    let ai_line = ai_centreline(
        editor.layout(),
        editor.racing_line(),
        line.frames()[0].position,
    )?;
    write_track(&line, &ai_line, &spec, &args.out, out)
}

/// Builds, checks and writes a track whose AI follows `ai_line`, then reports where.
fn write_track(
    line: &Centreline,
    ai_line: &Centreline,
    spec: &ExportSpec,
    out_dir: &Path,
    out: &mut impl Write,
) -> Result<(), Box<dyn Error>> {
    let files = build_track_files_with_ai(line, ai_line, spec)?;
    verify(&files)?;
    let folder = write_files(out_dir, &files)?;
    writeln!(
        out,
        "Wrote {} files to {} ({:.0} m lap)",
        files.files.len(),
        folder.display(),
        line.length()
    )?;
    Ok(())
}

/// Builds, checks and writes an oval.
fn export_oval(args: &OvalArgs, out: &mut impl Write) -> Result<(), Box<dyn Error>> {
    let line = args.oval_spec().centreline()?;
    let mut spec = ExportSpec::new(&args.id);
    if let Some(side) = args.texture_size {
        spec.texture_side = side;
    }
    write_track(&line, &line, &spec, &args.out, out)
}

#[cfg(test)]
mod tests;
