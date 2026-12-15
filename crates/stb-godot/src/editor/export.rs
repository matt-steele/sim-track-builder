//! Writes the edited layout as an Assetto Corsa track folder.

use std::path::Path;

use stb_core::export::{ExportSpec, build_track_files, prepare_line, verify, write_files};
use stb_core::layout::Layout;

/// An error as the text the UI shows.
fn describe(error: impl std::fmt::Display) -> String {
    error.to_string()
}

/// Builds, checks and writes `layout` to `<out_dir>/<id>/`; returns that folder.
/// The start line goes on the straightest stretch and the grass is fitted to the turns.
///
/// # Errors
/// The reason the export failed, as text for the UI: no folder, an open layout,
/// no straight long enough for the grid, or a file problem.
pub fn export_layout(layout: &Layout, out_dir: &Path, id: &str) -> Result<String, String> {
    if out_dir.as_os_str().is_empty() {
        return Err("choose a folder to export into".to_owned());
    }
    let line = layout.centreline().map_err(describe)?;
    let (line, spec) = prepare_line(&line, &ExportSpec::new(id)).map_err(describe)?;
    let files = build_track_files(&line, &spec).map_err(describe)?;
    verify(&files).map_err(describe)?;
    let folder = write_files(out_dir, &files).map_err(describe)?;
    Ok(folder.display().to_string())
}

#[cfg(test)]
mod tests;
