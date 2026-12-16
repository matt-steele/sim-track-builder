//! Adding a verge band from the map (T-021, SURF-2): two clicks beside the road mark
//! where a band of one surface starts and ends, and it is added as a drivable area
//! of one even width along that stretch of edge.

use stb_core::editor::OFFSET_STEP_M;
use stb_core::ground::{
    BAND_POINT_SPACING_M, DEFAULT_BAND_WIDTH_M, MAX_OFFSET_M, MIN_OFFSET_M, locate, locate_side,
};
use stb_core::layout::Layout;

use super::line::to_plan;
use super::runoff_edit::{station, surface_kind};
use super::{Session, describe_error};

/// What the band tool offers the UI: the width a new band starts at and the range
/// the width field allows, metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BandDefaults {
    /// Width a new band starts at.
    pub width_m: f64,
    /// Narrowest band.
    pub min_m: f64,
    /// Widest band.
    pub max_m: f64,
    /// Step of the width control, the same as a boundary point's distance out.
    pub step_m: f64,
    /// Most distance along the road between a band's boundary points.
    pub spacing_m: f64,
}

/// The band tool's defaults and limits, so the UI copies no number.
pub const BAND_DEFAULTS: BandDefaults = BandDefaults {
    width_m: DEFAULT_BAND_WIDTH_M,
    min_m: MIN_OFFSET_M,
    max_m: MAX_OFFSET_M,
    step_m: OFFSET_STEP_M,
    spacing_m: BAND_POINT_SPACING_M,
};

/// Puts two centreline distances in driving order. On an open section that is
/// simply the smaller first; on a circuit the band takes the shorter way round,
/// so clicking its end before its start still marks the stretch between them.
fn driving_order(a: f64, b: f64, layout: &Layout) -> (f64, f64) {
    if !layout.closed {
        return (a.min(b), a.max(b));
    }
    let forward = (b - a).rem_euclid(layout.length_m);
    if forward <= layout.length_m / 2.0 {
        (a, b)
    } else {
        (b, a)
    }
}

impl Session {
    /// Adds a band of surface `surface_name`, `width_m` out from the edge, between
    /// map positions `from` and `to`. The side is the one `from` was clicked on; `to`
    /// is measured along that same edge. Returns the new area's id.
    ///
    /// # Errors
    /// An unknown surface, or a band the editor refuses (too short, too wide, or one
    /// that does not fit there), as text for the UI.
    pub fn add_runoff_band_at(
        &mut self,
        surface_name: &str,
        width_m: f64,
        (from, to): ([f64; 2], [f64; 2]),
    ) -> Result<String, String> {
        let surface = surface_kind(surface_name)?;
        let (doc, layout) = (self.editor.document(), self.editor.layout());
        // The first click picks the side; the second is found along the same edge.
        let (side, first) = locate_side(layout, to_plan(from));
        let second = locate(layout, side, to_plan(to), None);
        let (start, end) = driving_order(first.s, second.s, layout);
        let anchors = (
            station(start, doc.ids(), layout)?,
            station(end, doc.ids(), layout)?,
        );
        let now = self.now();
        self.editor
            .add_runoff_band(surface, side, anchors, width_m, now)
            .map_err(describe_error)
    }

    /// Drops the boundary points area `id` does not need (T-130, one undo step) and
    /// returns how many went.
    ///
    /// # Errors
    /// An unknown area, or one that does not build, as text for the UI.
    pub fn simplify_runoff_area(&mut self, id: &str) -> Result<usize, String> {
        let now = self.now();
        self.editor.simplify_runoff(id, now).map_err(describe_error)
    }

    /// Replaces every area with the defaults for the current corners (a gravel trap
    /// with asphalt run-off over its inner part, outside each corner); one undo step.
    /// Returns how many areas it made.
    ///
    /// # Errors
    /// A layout with no corner to put areas beside, as text for the UI.
    pub fn place_default_areas(&mut self) -> Result<usize, String> {
        let now = self.now();
        self.editor.place_default_areas(now).map_err(describe_error)
    }
}

#[cfg(test)]
mod tests;
