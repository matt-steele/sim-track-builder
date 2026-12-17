//! The start and finish of a point-to-point (A-to-B) track (T-071). AC times such a
//! track from the `AC_AB_START_L/R` gate to the `AC_AB_FINISH_L/R` gate and has no
//! lap gate (`AC_TIME_0`). The grid and the hotlap start sit behind the start gate,
//! the pit boxes beside the road past it, and the road runs on past the finish so
//! cars can stop.

use super::error::SceneError;
use super::markers::{MarkerLayout, marker, marker_extent, placed};
use super::timing::GATE_MARGIN_M;
use crate::grid::GridShape;
use crate::kn5::Node;
use crate::track::{Centreline, Frame};

/// The least road kept past the finish gate of a point-to-point track, metres. Export
/// keeps more where cars reach the finish too fast to stop in this
/// ([`run_out_m`](crate::acdata::run_out_m)).
pub const MIN_FINISH_RUNOUT_M: f64 = 30.0;
/// Road kept behind the hotlap start when the start gate is placed automatically, metres.
pub const START_MARGIN_M: f64 = 5.0;
/// Name of the start gate's dummies, before the `_L`/`_R` side.
pub const AB_START: &str = "AC_AB_START";
/// Name of the finish gate's dummies, before the `_L`/`_R` side.
pub const AB_FINISH: &str = "AC_AB_FINISH";

/// How far past the start gate the pit AI line runs on a point-to-point road, metres.
pub const AB_PIT_AHEAD_M: f64 = 100.0;

/// Spacing of the frames of the pit AI path, metres.
const PIT_PATH_STEP_M: f64 = 5.0;

/// Where a point-to-point road starts and finishes timing, metres from its first frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RoadEnds {
    /// The start gate: the grid sits behind it, as behind a circuit's start line.
    pub start_m: f64,
    /// The finish gate, a run-out before the road's end.
    pub finish_m: f64,
}

/// The start and finish gates for an open road `length_m` long, with `markers` placed in
/// `shape` round the start: at `start_m` when given (a start line the user placed),
/// else as near the road's start as the grid and hotlap start allow. The finish is
/// `runout_m` (at least [`MIN_FINISH_RUNOUT_M`]) before the road's end.
///
/// # Errors
/// [`SceneError::OpenTooShort`], holding the length needed, when the grid, the pit
/// boxes, the stretch to the finish and the run-out do not fit, or the start is placed
/// too near the road's start for the grid behind it.
pub fn open_ends(
    length_m: f64,
    markers: MarkerLayout,
    shape: &GridShape,
    start_m: Option<f64>,
    runout_m: f64,
) -> Result<RoadEnds, SceneError> {
    // The grid and hotlap start need `behind` before the gate, the pits `ahead` after it.
    let (behind, ahead) = marker_extent(markers, shape);
    let start_m = start_m.unwrap_or(behind + START_MARGIN_M);
    let runout_m = runout_m.max(MIN_FINISH_RUNOUT_M);
    let finish_m = length_m - runout_m;
    // The finish must lie past the pit boxes (a length that is not a number never
    // does), and the grid on the road.
    let needed = start_m.max(behind) + ahead + runout_m;
    if start_m < behind || finish_m.is_nan() || finish_m <= start_m + ahead {
        return Err(SceneError::OpenTooShort(needed));
    }
    Ok(RoadEnds { start_m, finish_m })
}

/// The gate dummies for `ends` on the open road `line`: `AC_AB_START_L/R` then
/// `AC_AB_FINISH_L/R`, each marker a margin beyond its road edge, facing along the road.
#[must_use]
pub fn ab_gates(line: &Centreline, ends: RoadEnds, material: i32) -> Vec<Node> {
    let mut nodes = Vec::with_capacity(4);
    for (name, distance) in [(AB_START, ends.start_m), (AB_FINISH, ends.finish_m)] {
        // Each side's marker stands a margin beyond that side's road edge, as the lap gates do.
        let frame = line.sample_at(distance);
        for (suffix, lateral) in [
            ("L", frame.half_width_left + GATE_MARGIN_M),
            ("R", -(frame.half_width_right + GATE_MARGIN_M)),
        ] {
            let at = placed(line, distance, lateral);
            nodes.push(marker(&format!("{name}_{suffix}"), &at, material));
        }
    }
    nodes
}

/// The path of `pit_lane.ai` for a point-to-point road with no pit lane (T-193): a
/// short stretch of the AI line `line` from `behind_m` behind the start gate to
/// [`AB_PIT_AHEAD_M`] past it (cut at the road's end), with distances rising from 0.
/// Time Attack wants the file, and the boxes stand on the grid, which this stretch covers.
#[must_use]
pub fn ab_pit_path(line: &Centreline, ends: RoadEnds, behind_m: f64) -> Vec<Frame> {
    // Step 1: the stretch, kept inside the line.
    let from = (ends.start_m - behind_m).max(0.0);
    let to = (ends.start_m + AB_PIT_AHEAD_M).min(line.length());
    // Step 2: a frame every PIT_PATH_STEP_M, then the last, each measured from the first.
    let count = ((to - from) / PIT_PATH_STEP_M).ceil().max(1.0) as usize;
    (0..=count)
        .map(|i| {
            let at = (from + i as f64 * PIT_PATH_STEP_M).min(to);
            let mut frame = line.sample_at(at);
            frame.distance = at - from;
            frame
        })
        .collect()
}

#[cfg(test)]
mod tests;
