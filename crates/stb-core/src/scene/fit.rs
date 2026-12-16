//! Fits scene settings to a user's layout: moves the start line onto the
//! straightest stretch, fits as many grid slots and pit boxes as that stretch
//! holds, and narrows the grass so tight turns do not fold it.

use super::build::STRAIGHT_TOLERANCE_RAD;
use super::error::SceneError;
use super::markers::{MarkerLayout, marker_extent};
use super::straight::SMALLEST_MARKERS;
use crate::grid::GridShape;
use crate::track::Centreline;

/// Candidate start lines are tried this far apart, metres.
const CANDIDATE_STEP_M: f64 = 2.0;
/// Bends closer than this, radians (about 0.00006 degrees), count as equally straight,
/// so float noise in the samples (`acos` of a unit dot product is about 1.5e-8 off)
/// never moves the start off the first of two straight stretches.
const BEND_TIE_RAD: f64 = 1e-6;
/// Share of the room inside the tightest turn the grass may use, so it never quite reaches the centre.
const GRASS_ROOM_SHARE: f64 = 0.9;
/// Narrowest grass band produced, metres.
pub const MIN_GRASS_M: f64 = 0.5;

/// The lap distance [`starting_at`] moves lap distance 0 to for `distance`: that
/// of the first sample at or after it (wrapping round the loop). The 3D preview
/// measures its road from here too, so its texture atlas matches the export's.
#[must_use]
pub fn start_sample_distance(line: &Centreline, distance: f64) -> f64 {
    // The first sample at or past the wrapped distance, the first sample again past the last.
    let at = distance.rem_euclid(line.length());
    let frames = line.frames();
    let first = frames.partition_point(|f| f.distance < at) % frames.len();
    frames[first].distance
}

/// The same loop with lap distance 0 moved to the sample at or after `distance`.
///
/// # Errors
/// [`SceneError::Line`] if re-basing breaks the loop, which the same samples should never do.
pub fn starting_at(line: &Centreline, distance: f64) -> Result<Centreline, SceneError> {
    // Find the first sample at or past the new start, then rotate the list and re-base distances.
    let length = line.length();
    let zero = start_sample_distance(line, distance);
    let frames = line.frames();
    let first = frames.partition_point(|f| f.distance < zero);
    let rotated = frames[first..]
        .iter()
        .chain(&frames[..first])
        .map(|f| {
            let mut f = *f;
            f.distance = (f.distance - zero).rem_euclid(length);
            f
        })
        .collect();
    Centreline::new(rotated, length).map_err(SceneError::Line)
}

/// The loop restarted where the grid and pit boxes, placed in `shape`, find the
/// straightest road.
///
/// # Errors
/// [`SceneError::NotStraight`] (with the length needed) if no stretch of the lap is
/// straight enough for them.
pub fn start_on_straight(
    line: &Centreline,
    layout: MarkerLayout,
    shape: &GridShape,
) -> Result<Centreline, SceneError> {
    starting_at(line, straightest_start(line, layout, shape)?)
}

/// Lap distance of the start line on the straightest stretch for `layout`'s markers,
/// placed in `shape`.
///
/// # Errors
/// [`SceneError::NotStraight`] (with the length needed) if no stretch is straight enough.
pub fn straightest_start(
    line: &Centreline,
    layout: MarkerLayout,
    shape: &GridShape,
) -> Result<f64, SceneError> {
    // Score every candidate by the most the heading changes over the markers' stretch;
    // a later candidate wins only if it is clearly straighter.
    let (behind, ahead) = marker_extent(layout, shape);
    let candidates = (line.length() / CANDIDATE_STEP_M).ceil() as usize;
    let (best, bend) = (0..candidates)
        .map(|i| i as f64 * CANDIDATE_STEP_M)
        .map(|d| (d, line.max_heading_change(d - behind, d + ahead)))
        .fold((0.0, f64::INFINITY), |a, b| {
            if b.1 < a.1 - BEND_TIE_RAD { b } else { a }
        });
    if bend > STRAIGHT_TOLERANCE_RAD {
        return Err(SceneError::NotStraight(behind + ahead));
    }
    Ok(best)
}

/// The loop restarted on its straightest stretch, with the most grid slots and pit
/// boxes, up to `wanted` and placed in `shape`, that the stretch holds (TRK-12). Slots
/// and boxes shrink together, so there is always a pit box for every car on the grid.
///
/// # Errors
/// [`SceneError::NotStraight`], holding the length one slot and one box need, if
/// not even that fits; [`SceneError::Line`] as [`starting_at`].
pub fn fit_markers(
    line: &Centreline,
    wanted: MarkerLayout,
    shape: &GridShape,
) -> Result<(Centreline, MarkerLayout), SceneError> {
    let (distance, markers) = fit_markers_at(line, wanted, shape)?;
    Ok((starting_at(line, distance)?, markers))
}

/// As [`fit_markers`], giving the start line's lap distance instead of the restarted
/// loop, so the editor can show where export will put it.
///
/// # Errors
/// As [`fit_markers`].
pub fn fit_markers_at(
    line: &Centreline,
    wanted: MarkerLayout,
    shape: &GridShape,
) -> Result<(f64, MarkerLayout), SceneError> {
    // Try the full count first, then one fewer each time, down to one of each.
    let most = wanted.grid_slots.max(wanted.pit_boxes);
    for count in (1..=most).rev() {
        let layout = MarkerLayout {
            grid_slots: wanted.grid_slots.min(count),
            pit_boxes: wanted.pit_boxes.min(count),
        };
        match straightest_start(line, layout, shape) {
            Ok(distance) => return Ok((distance, layout)),
            Err(SceneError::NotStraight(_)) => {}
            Err(other) => return Err(other),
        }
    }
    let (behind, ahead) = marker_extent(SMALLEST_MARKERS, shape);
    Err(SceneError::NotStraight(behind + ahead))
}

/// The widest grass band, up to `wanted_m`, that the tightest turn leaves room for.
#[must_use]
pub fn fit_grass_width(line: &Centreline, wanted_m: f64) -> f64 {
    let widest_half = line
        .frames()
        .iter()
        .map(|f| f.half_width_left.max(f.half_width_right))
        .fold(0.0, f64::max);
    let room = (line.min_turn_radius() - widest_half) * GRASS_ROOM_SHARE;
    wanted_m.min(room).max(MIN_GRASS_M)
}

#[cfg(test)]
mod tests;
