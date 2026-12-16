//! What the map draws at the start/finish (T-073): the start line's place on the lap,
//! how many grid slots and pit boxes fit, and where each grid slot sits. On a chosen
//! straight that is the user's (draggable) line; otherwise it is where export will
//! put the line, on the longest run of straights of a closed circuit (T-157). A
//! point-to-point track also has its finish gate (T-071).

use super::state::Editor;
use crate::acdata::AiParams;
use crate::scene::{MarkerLayout, START_MARGIN_M, fit_markers_at, marker_extent};

/// The start/finish as the map shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct StartMarks {
    /// Lap distance of the start line, metres.
    pub line_s: f64,
    /// The grid slots and pit boxes that fit.
    pub markers: MarkerLayout,
    /// What the full grid the design asks for would need, metres of straight.
    pub full_grid_m: f64,
    /// True on a straight the user chose, where the line can be dragged.
    pub chosen: bool,
    /// Each grid slot as `(lap distance, metres left of the centreline)`, pole first.
    pub slots: Vec<(f64, f64)>,
    /// Each pit box beside the road as `(lap distance, metres left of the centreline)`,
    /// first box first; empty when a pit lane holds the boxes (T-039).
    pub boxes: Vec<(f64, f64)>,
    /// Lap distance of the finish gate on a point-to-point track (T-071), where export
    /// puts it, metres; `None` on a circuit or when it would not lie past the start.
    pub finish_s: Option<f64>,
}

impl Editor {
    /// The start/finish to draw, or `None` when there is none yet: no straight chosen
    /// and the layout is not a closed circuit, or nothing fits.
    #[must_use]
    pub fn start_marks(&self) -> Option<StartMarks> {
        let doc = self.document();
        let (wanted, shape) = (self.start_wanted(), &doc.grid().shape);
        let chosen = doc.start_element().is_some();
        let (line_s, markers) = if chosen {
            let fit = self.start_fit()?.ok()?;
            (self.start_line_distance()?, fit.markers)
        } else if let Some((line_s, fit)) = self.auto_start_fit() {
            // Where export will put it: on the longest run of a closed circuit (T-157).
            (line_s, fit.markers)
        } else if doc.is_point_to_point() {
            // A road that starts with a bend: as export, the whole grid behind a line
            // near the bottom (T-071).
            let (behind, _) = marker_extent(wanted, shape);
            (behind + START_MARGIN_M, wanted)
        } else {
            // With no run long enough, the straightest stretch; needs a closed circuit.
            let road = self.layout().centreline().ok()?;
            fit_markers_at(&road, wanted, shape).ok()?
        };
        let length = self.layout().length_m;
        let slots = (0..markers.grid_slots)
            .map(|slot| shape.slot_offset(slot))
            .map(|(behind, lateral)| ((line_s - behind).rem_euclid(length), lateral))
            .collect();
        let (behind, ahead) = marker_extent(wanted, shape);
        Some(StartMarks {
            line_s,
            markers,
            full_grid_m: behind + ahead,
            chosen,
            slots,
            boxes: self.beside_road_boxes(line_s, markers.pit_boxes),
            finish_s: self.finish_s().filter(|&s| s > line_s),
        })
    }

    /// Where a point-to-point track's finish gate goes (T-071), as export puts it with
    /// the default AI settings the app's export uses: far enough before the road's end
    /// for a car at full speed to stop. `None` on a circuit.
    #[must_use]
    pub fn finish_s(&self) -> Option<f64> {
        let runout = self.finish_runout_m(&AiParams::default())?;
        Some(self.layout().length_m - runout)
    }

    /// Where `count` pit boxes go beside the road past the start line at lap distance
    /// `line_s`, as export places them; none when the track has a pit lane.
    fn beside_road_boxes(&self, line_s: f64, count: usize) -> Vec<(f64, f64)> {
        if self.document().pit_lane().is_some() {
            return Vec::new();
        }
        let (layout, shape) = (self.layout(), &self.document().grid().shape);
        (0..count)
            .map(|index| {
                let s = (line_s + shape.pit_ahead(index)).rem_euclid(layout.length_m);
                let half = layout.track_at(s).half_width;
                (s, shape.pit_lateral(index, half, half))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests;
