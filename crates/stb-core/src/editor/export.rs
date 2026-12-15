//! Building a track folder from the editor's state: the one sequence (centreline →
//! prepare → racing line AI → build → verify) that the CLI and the Godot app share,
//! so both always export the same way.

use super::state::Editor;
use crate::export::{
    ExportError, ExportSpec, TrackFiles, build_track_files_with_ai, prepare_line, verify,
};
use crate::line::ai_centreline;

/// A built and checked track folder, ready to write.
#[derive(Debug)]
pub struct BuiltTrack {
    /// The folder's files.
    pub files: TrackFiles,
    /// The lap length of the exported road, in metres.
    pub length_m: f64,
}

impl Editor {
    /// Builds and checks the track folder for the current layout, with the AI on the
    /// racing line. `spec` may be adjusted (e.g. grass width) the way export needs.
    ///
    /// # Errors
    /// Returns an [`ExportError`] naming the stage that failed.
    pub fn build_export(&self, spec: &ExportSpec) -> Result<BuiltTrack, ExportError> {
        // Fit the road for export: start line on a straight, grass width that fits.
        let road = self.layout().centreline()?;
        let (road, spec) = prepare_line(&road, spec)?;
        // The AI drives the racing line, starting where the road's start line now is.
        let start = road.frames()[0].position;
        let ai_line = ai_centreline(self.layout(), self.racing_line(), start)?;
        let files = build_track_files_with_ai(&road, &ai_line, &spec)?;
        verify(&files)?;
        Ok(BuiltTrack {
            files,
            length_m: road.length(),
        })
    }
}

#[cfg(test)]
mod tests;
