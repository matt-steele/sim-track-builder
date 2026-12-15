//! The separate timing and scoring line as the UI sees and edits it (T-140): where to
//! draw it, picking it under the pointer, placing or dragging it, and putting it back
//! on the start line. Also placing the start/finish by a click (T-139), which lives
//! with the Timing card.

use stb_core::ground::locate;
use stb_core::layout::station_at;
use stb_core::pit::Side;

use super::line::to_plan;
use super::sector::ends;
use super::{Session, describe_error};

/// The separate timing line as the map draws it: gate marker to gate marker.
#[derive(Debug, Clone, PartialEq)]
pub struct TimingLineView {
    /// Map position of its left end.
    pub left: [f32; 2],
    /// Map position of its right end.
    pub right: [f32; 2],
    /// Distance past the start line, metres round the lap.
    pub past_start_m: f64,
}

impl Session {
    /// The separate timing line to draw, or `None` when the start line is the timing line.
    #[must_use]
    pub fn timing_line_view(&self) -> Option<TimingLineView> {
        let s = self.editor.timing_line_s()?;
        let (left, right) = ends(self.editor.layout(), s);
        let lap_m = self.editor.layout().length_m;
        Some(TimingLineView {
            left,
            right,
            past_start_m: (s - self.editor.start_line_s()).rem_euclid(lap_m),
        })
    }

    /// Whether map position `at` is within `reach_m` along the road of the separate
    /// timing line, and across the road or just outside its gates.
    #[must_use]
    pub fn timing_line_at(&self, at: [f64; 2], reach_m: f64) -> bool {
        let Some(line_s) = self.editor.timing_line_s() else {
            return false;
        };
        // Measure the point along and across the track once.
        let layout = self.editor.layout();
        let (x, y) = to_plan(at);
        let (s, offset) = layout.position_of(x, y, None);
        let across = layout.track_at(s).half_width + stb_core::scene::GATE_MARGIN_M + reach_m;
        let d = (line_s - s).abs();
        let along = if layout.closed {
            d.min(layout.length_m - d)
        } else {
            d
        };
        offset.abs() <= across && along <= reach_m
    }

    /// Puts the timing line across the road at the place nearest map position `at`,
    /// apart from the start line; searches near the line's current place when it has
    /// one, so a drag never jumps across the infield. One drag is one undo step.
    ///
    /// # Errors
    /// The reason, as text.
    pub fn set_timing_line_at(&mut self, at: [f64; 2]) -> Result<(), String> {
        let near = self.editor.timing_line_s();
        let place = locate(self.editor.layout(), Side::Left, to_plan(at), near);
        let ids = self.editor.document().ids();
        // An editor always keeps elements, so this only guards the type.
        let Some(station) = station_at(place.s, ids, self.editor.layout()) else {
            return Err("the track has no elements".to_owned());
        };
        let now = self.now();
        self.editor
            .set_timing_line(station, now)
            .map_err(describe_error)
    }

    /// Makes the start line the timing line again.
    ///
    /// # Errors
    /// Never in practice; kept as text like the other edits.
    pub fn clear_timing_line(&mut self) -> Result<(), String> {
        let now = self.now();
        self.editor.clear_timing_line(now).map_err(describe_error)
    }

    /// Makes the straight under map position `at` the start/finish and puts the start
    /// line at the place nearest it, in one undo step (T-139).
    ///
    /// # Errors
    /// The reason, as text (for example, the click is on a corner).
    pub fn place_start_at(&mut self, at: [f64; 2]) -> Result<(), String> {
        let (x, y) = to_plan(at);
        let (s, _) = self.editor.layout().position_of(x, y, None);
        let now = self.now();
        self.editor.place_start_at(s, now).map_err(describe_error)
    }
}

#[cfg(test)]
mod tests;
