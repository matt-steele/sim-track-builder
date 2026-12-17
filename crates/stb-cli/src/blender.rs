//! The `blender` command: a Blender Toolkit work packet for a saved layout (T-244).

use std::error::Error;
use std::io::Write;
use std::path::PathBuf;

use clap::Args;
use stb_core::export::{ExportSpec, write_files};

use super::{DEFAULT_LAYOUT_ID, open_editor};

/// The time stamped on the photo-free save when none is given: the Unix epoch, so the
/// same layout always writes the same packet.
pub const FIXED_TIMESTAMP: &str = "1970-01-01T00:00:00.000Z";

/// Settings for the `blender` command.
#[derive(Debug, Args)]
pub struct BlenderArgs {
    /// The track file to read.
    #[arg(long)]
    pub file: PathBuf,
    /// Folder to write the packet into; `<out>/<id>_blender/` is created.
    #[arg(long)]
    pub out: PathBuf,
    /// Track id: the AC folder name, the `.kn5` name and the packet's file names.
    #[arg(long, default_value = DEFAULT_LAYOUT_ID)]
    pub id: String,
    /// Side of the generated textures, pixels.
    #[arg(long)]
    pub texture_size: Option<u32>,
}

/// Builds the packet for the layout in `args.file` and writes it, reporting where.
///
/// # Errors
/// Any error from reading the file, building the track or writing the packet.
pub fn export_blender(args: &BlenderArgs, out: &mut impl Write) -> Result<(), Box<dyn Error>> {
    // Step 1: the layout, and the export settings.
    let editor = open_editor(&args.file)?;
    let mut spec = ExportSpec::new(&args.id);
    if let Some(side) = args.texture_size {
        spec.texture_side = side;
    }
    // Step 2: the packet, built from the photo-free copy of the layout.
    let packet = editor.build_blender_packet(&spec, "", FIXED_TIMESTAMP)?;
    // Step 3: write it and say where.
    let folder = write_files(&args.out, &packet.files)?;
    writeln!(
        out,
        "Wrote the Blender Toolkit packet ({} files, {:.0} m lap) to {}",
        packet.files.files.len(),
        packet.length_m,
        folder.display()
    )?;
    // Say so when the longest straight held fewer grid slots than asked for.
    if let Some(note) = packet.note {
        writeln!(out, "{note}")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
