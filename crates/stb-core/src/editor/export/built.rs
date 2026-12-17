//! A built and checked track folder, with what the editor learned while building it.

use crate::export::{TrackFile, TrackFiles};
use crate::grid::GridShape;
use crate::scene::{MarkerLayout, marker_extent};

use super::SOURCE_EXTENSION;

/// A built and checked track folder, ready to write.
#[derive(Debug)]
pub struct BuiltTrack {
    /// The folder's files.
    pub files: TrackFiles,
    /// The lap length of the exported road, in metres.
    pub length_m: f64,
    /// The grid slots and pit boxes written, which may be fewer than asked for
    /// when the longest straight is short (or, with a pit lane, its body).
    pub markers: MarkerLayout,
    /// Whether the folder has a pit lane, whose boxes are its own and not cut to the straight.
    pub has_pit_lane: bool,
    /// The grid slots and pit boxes that were asked for (with a pit lane, its boxes).
    pub wanted: MarkerLayout,
    /// Where the slots and boxes were placed (T-023).
    pub grid: GridShape,
}

impl BuiltTrack {
    /// A note for the user when fewer grid slots or pit boxes were written than were
    /// asked for, saying how long a straight the full count needs.
    #[must_use]
    pub fn marker_note(&self) -> Option<String> {
        let wanted = self.wanted;
        if self.markers == wanted {
            return None;
        }
        let (behind, ahead) = marker_extent(wanted, &self.grid);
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

impl BuiltTrack {
    /// Adds the track's own save file (`<id>.stbtrack`) to the folder, so the export can
    /// be opened again for editing (T-041). AC ignores files it does not know.
    pub fn embed_source(&mut self, save_text: String) {
        self.files.files.push(TrackFile {
            path: format!("{}.{SOURCE_EXTENSION}", self.files.id),
            bytes: save_text.into_bytes(),
        });
    }
}
