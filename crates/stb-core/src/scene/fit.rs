//! Fits scene settings to a user's layout: moves the start line onto the
//! straightest stretch, fits as many grid slots and pit boxes as that stretch
//! holds, and narrows the grass so tight turns do not fold it.

use super::build::{STRAIGHT_TOLERANCE_RAD, SceneError};
use super::markers::{MarkerLayout, marker_extent};
use crate::track::Centreline;

/// Candidate start lines are tried this far apart, metres.
const CANDIDATE_STEP_M: f64 = 2.0;
/// Share of the room inside the tightest turn the grass may use, so it never quite reaches the centre.
const GRASS_ROOM_SHARE: f64 = 0.9;
/// The fewest markers a track can have: one grid slot and one pit box.
const SMALLEST_MARKERS: MarkerLayout = MarkerLayout {
    grid_slots: 1,
    pit_boxes: 1,
};
/// Narrowest grass band produced, metres.
pub const MIN_GRASS_M: f64 = 0.5;

/// The same loop with lap distance 0 moved to the sample at or after `distance`.
///
/// # Errors
/// [`SceneError::Line`] if re-basing breaks the loop, which the same samples should never do.
pub fn starting_at(line: &Centreline, distance: f64) -> Result<Centreline, SceneError> {
    // Find the first sample at or past the new start, then rotate the list and re-base distances.
    let length = line.length();
    let at = distance.rem_euclid(length);
    let frames = line.frames();
    let first = frames.partition_point(|f| f.distance < at) % frames.len();
    let zero = frames[first].distance;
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

/// The loop restarted where the grid and pit boxes find the straightest road.
///
/// # Errors
/// [`SceneError::NotStraight`] (with the length needed) if no stretch of the lap is
/// straight enough for them.
pub fn start_on_straight(
    line: &Centreline,
    layout: MarkerLayout,
) -> Result<Centreline, SceneError> {
    start_within(line, layout, None)
}

/// Candidate start line distances: every [`CANDIDATE_STEP_M`] round the lap, or, inside
/// `within = (from, to)`, every step from where the grid fits behind to where the pits
/// fit ahead (both ends included). Empty when the span is too short.
fn candidates(
    line: &Centreline,
    (behind, ahead): (f64, f64),
    within: Option<(f64, f64)>,
) -> Vec<f64> {
    let Some((from, to)) = within else {
        let count = (line.length() / CANDIDATE_STEP_M).ceil() as usize;
        return (0..count).map(|i| i as f64 * CANDIDATE_STEP_M).collect();
    };
    let (first, last) = (from + behind, to - ahead);
    if last < first {
        return Vec::new();
    }
    let steps = ((last - first) / CANDIDATE_STEP_M).floor() as usize;
    (0..=steps)
        .map(|i| first + i as f64 * CANDIDATE_STEP_M)
        .chain([last])
        .collect()
}

/// The error for markers needing `needed_m` metres that did not fit: about the chosen
/// start/finish straight when there is one (`within`), else about the whole lap.
fn refusal(within: Option<(f64, f64)>, needed_m: f64) -> SceneError {
    if within.is_some() {
        SceneError::StartTooShort(needed_m)
    } else {
        SceneError::NotStraight(needed_m)
    }
}

/// As [`start_on_straight`], keeping the grid and pits inside lap distances `within`
/// when given (the chosen start/finish straight, T-073).
///
/// # Errors
/// [`SceneError::StartTooShort`] when the markers do not fit inside `within`;
/// otherwise as [`start_on_straight`].
pub fn start_within(
    line: &Centreline,
    layout: MarkerLayout,
    within: Option<(f64, f64)>,
) -> Result<Centreline, SceneError> {
    // Score every candidate by the most the heading changes over the markers' stretch.
    let (behind, ahead) = marker_extent(layout);
    let (best, bend) = candidates(line, (behind, ahead), within)
        .into_iter()
        .map(|d| (d, line.max_heading_change(d - behind, d + ahead)))
        .fold((0.0, f64::INFINITY), |a, b| if b.1 < a.1 { b } else { a });
    if bend > STRAIGHT_TOLERANCE_RAD {
        return Err(refusal(within, behind + ahead));
    }
    starting_at(line, best)
}

/// The loop restarted on its straightest stretch (inside `within`, the chosen
/// start/finish straight, when given), with the most grid slots and pit boxes, up to
/// `wanted`, that the stretch holds (TRK-12, T-073). Slots and boxes shrink
/// together, so there is always a pit box for every car on the grid.
///
/// # Errors
/// [`SceneError::NotStraight`] or, with `within`, [`SceneError::StartTooShort`], holding
/// the length one slot and one box need, if not even that fits; [`SceneError::Line`]
/// as [`starting_at`].
pub fn fit_markers(
    line: &Centreline,
    wanted: MarkerLayout,
    within: Option<(f64, f64)>,
) -> Result<(Centreline, MarkerLayout), SceneError> {
    // Try the full count first, then one fewer each time, down to one of each.
    let most = wanted.grid_slots.max(wanted.pit_boxes);
    for count in (1..=most).rev() {
        let layout = MarkerLayout {
            grid_slots: wanted.grid_slots.min(count),
            pit_boxes: wanted.pit_boxes.min(count),
        };
        match start_within(line, layout, within) {
            Ok(placed) => return Ok((placed, layout)),
            Err(SceneError::NotStraight(_) | SceneError::StartTooShort(_)) => {}
            Err(other) => return Err(other),
        }
    }
    // Not even one of each fits: report the length that would.
    let (behind, ahead) = marker_extent(SMALLEST_MARKERS);
    Err(refusal(within, behind + ahead))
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
