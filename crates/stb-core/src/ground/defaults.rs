//! Default drivable areas (T-133): where an auto-generated run-off goes. Every corner
//! gets a gravel trap and, in front of it, a strip of asphalt run-off on its outside,
//! from halfway into the turn-in to a short run past the exit, which is where cars
//! leave the track. Like default kerbs, the plan is plain arithmetic on the layout's
//! corners; the editor turns each stretch into areas (see `Document::place_default_areas`).

use super::area::SurfaceKind;
use crate::layout::Layout;
use crate::pit::Side;

/// How far past the end of a corner the default areas run, metres.
pub const DEFAULT_EXIT_RUN_M: f64 = 25.0;
/// How far out the default gravel trap reaches from the road edge, metres.
pub const DEFAULT_GRAVEL_WIDTH_M: f64 = 22.0;
/// How far out the default asphalt run-off in front of the gravel reaches, metres.
pub const DEFAULT_RUNOFF_WIDTH_M: f64 = 8.0;
/// Shortest stretch a default area is placed on, metres; shorter ones are left out.
pub const DEFAULT_MIN_STRETCH_M: f64 = 20.0;
/// What each corner gets, bottom of the stack first: the gravel trap goes down first so
/// the asphalt run-off lies over its inner part. Each is a surface and its width out.
pub const DEFAULT_LAYERS: [(SurfaceKind, f64); 2] = [
    (SurfaceKind::Gravel, DEFAULT_GRAVEL_WIDTH_M),
    (SurfaceKind::Asphalt, DEFAULT_RUNOFF_WIDTH_M),
];
/// The shares of its width a default area is tried at, widest first, so a tight corner
/// (a kart hairpin, where the road doubles back close by) gets narrower areas that build
/// rather than none.
pub const DEFAULT_WIDTH_SHARES: [f64; 3] = [1.0, 0.5, 0.25];
/// Halfway between two distances.
const HALF: f64 = 0.5;

/// A stretch of the lap on one side that default areas cover.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stretch {
    /// Which road edge, looking in the driving direction.
    pub side: Side,
    /// Where it starts, metres along the centreline, within the lap.
    pub from_s: f64,
    /// Where it ends, metres along. On a circuit it may be less than `from_s` when the
    /// stretch runs through the start line.
    pub to_s: f64,
}

/// The stretches default areas cover on `layout`: the outside of each corner, in driving
/// order. A circuit wraps a stretch through the start line; an open layout holds them to
/// its ends. Stretches shorter than [`DEFAULT_MIN_STRETCH_M`] are left out.
#[must_use]
pub fn default_stretches(layout: &Layout) -> Vec<Stretch> {
    let length = layout.length_m;
    layout
        .corners
        .iter()
        .filter_map(|corner| {
            // Step 1: the outside is the side the corner turns away from.
            let side = if corner.side > 0.0 {
                Side::Right
            } else {
                Side::Left
            };
            // Step 2: from halfway into the turn-in to a run past the exit.
            let first = corner.apex_s.first().copied().unwrap_or(corner.start_s);
            let from = corner.start_s + (first - corner.start_s) * HALF;
            let to = corner.end_s + DEFAULT_EXIT_RUN_M;
            // Step 3: wrap on a circuit, clamp on an open layout, and drop short ones.
            let (from_s, to_s, span) = if layout.closed {
                let (f, t) = (from.rem_euclid(length), to.rem_euclid(length));
                (f, t, (t - f).rem_euclid(length))
            } else {
                let (f, t) = (from.clamp(0.0, length), to.clamp(0.0, length));
                (f, t, t - f)
            };
            (span >= DEFAULT_MIN_STRETCH_M).then_some(Stretch { side, from_s, to_s })
        })
        .collect()
}

#[cfg(test)]
mod tests;
