//! Building a track folder from the editor's state: the one sequence (centreline →
//! prepare → racing line AI → build → verify) that the CLI and the Godot app share,
//! so both always export the same way.

use super::state::Editor;
use crate::export::{
    ExportError, ExportSpec, TrackFiles, build_track_files_with_ai, prepare_line, verify,
};
use crate::line::ai_centreline_on;
use crate::scene::{MarkerLayout, marker_extent};
use crate::surface::lift;

/// A built and checked track folder, ready to write.
#[derive(Debug)]
pub struct BuiltTrack {
    /// The folder's files.
    pub files: TrackFiles,
    /// The lap length of the exported road, in metres.
    pub length_m: f64,
    /// The grid slots and pit boxes written, which may be fewer than asked for
    /// when the longest straight is short.
    pub markers: MarkerLayout,
}

impl BuiltTrack {
    /// A note for the user when fewer grid slots or pit boxes were written than
    /// `spec` asked for, saying how long a straight the full count needs.
    #[must_use]
    pub fn marker_note(&self, spec: &ExportSpec) -> Option<String> {
        let wanted = MarkerLayout {
            grid_slots: spec.scene.grid_slots,
            pit_boxes: spec.scene.pit_boxes,
        };
        if self.markers == wanted {
            return None;
        }
        let (behind, ahead) = marker_extent(wanted);
        Some(format!(
            "The longest straight fits {} grid slots and {} pit boxes; {} and {} need a straight of {:.0} m.",
            self.markers.grid_slots,
            self.markers.pit_boxes,
            wanted.grid_slots,
            wanted.pit_boxes,
            behind + ahead
        ))
    }
}

impl Editor {
    /// Builds and checks the track folder for the current layout, with the AI on the
    /// racing line. `spec` may be adjusted (e.g. grass width) the way export needs.
    ///
    /// # Errors
    /// Returns an [`ExportError`] naming the stage that failed.
    pub fn build_export(&self, spec: &ExportSpec) -> Result<BuiltTrack, ExportError> {
        // Raise the road onto the elevation surface, measured from the layout's start.
        let surface = self.elevation_baseline()?;
        let road = lift(&self.layout().centreline()?, &surface)?;
        // Fit the road for export: start line on a straight, grass width that fits.
        let start = self.export_start()?;
        let (road, spec) = prepare_line(&road, spec, start)?;
        // The AI drives the racing line, starting where the road's start line now is.
        let start = road.frames()[0].position;
        let ai_line = ai_centreline_on(self.layout(), self.racing_line(), start, &surface)?;
        let files = build_track_files_with_ai(&road, &ai_line, &spec)?;
        verify(&files)?;
        Ok(BuiltTrack {
            files,
            length_m: road.length(),
            markers: MarkerLayout {
                grid_slots: spec.scene.grid_slots,
                pit_boxes: spec.scene.pit_boxes,
            },
        })
    }
}

#[cfg(test)]
mod tests;
