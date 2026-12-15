//! What the map draws at the start/finish (T-073): the start line's place on the lap,
//! how many grid slots and pit boxes fit, and where each grid slot sits. On a chosen
//! straight that is the user's (draggable) line; otherwise it is where export will
//! put the line, on the straightest stretch of a closed circuit.

use super::start::WANTED_MARKERS;
use super::state::Editor;
use crate::scene::{MarkerLayout, fit_markers_at, grid_slot_offset, marker_extent};

/// The start/finish as the map shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct StartMarks {
    /// Lap distance of the start line, metres.
    pub line_s: f64,
    /// The grid slots and pit boxes that fit.
    pub markers: MarkerLayout,
    /// What the full default grid would need, metres of straight.
    pub full_grid_m: f64,
    /// True on a straight the user chose, where the line can be dragged.
    pub chosen: bool,
    /// Each grid slot as `(lap distance, metres left of the centreline)`, pole first.
    pub slots: Vec<(f64, f64)>,
}

impl Editor {
    /// The start/finish to draw, or `None` when there is none yet: no straight chosen
    /// and the layout is not a closed circuit, or nothing fits.
    #[must_use]
    pub fn start_marks(&self) -> Option<StartMarks> {
        let chosen = self.document().start_element().is_some();
        let (line_s, markers) = if chosen {
            let fit = self.start_fit()?.ok()?;
            (self.start_line_distance()?, fit.markers)
        } else {
            // Where export would put it: needs a closed circuit.
            let road = self.layout().centreline().ok()?;
            fit_markers_at(&road, WANTED_MARKERS).ok()?
        };
        let length = self.layout().length_m;
        let slots = (0..markers.grid_slots)
            .map(grid_slot_offset)
            .map(|(behind, lateral)| ((line_s - behind).rem_euclid(length), lateral))
            .collect();
        let (behind, ahead) = marker_extent(WANTED_MARKERS);
        Some(StartMarks {
            line_s,
            markers,
            full_grid_m: behind + ahead,
            chosen,
            slots,
        })
    }
}

#[cfg(test)]
mod tests;
