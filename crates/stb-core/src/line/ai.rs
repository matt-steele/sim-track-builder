//! The racing line as the frames the AC1 AI writer reads (`ai/fast_lane.ai`), for
//! Formula Libre and Assetto Corsa. A port of the web app's `core/line/ai-line.ts`,
//! shaped as a [`Centreline`] so the existing `.ai` writer takes it unchanged.

use super::LinePoint;
use super::contract::RacingLine;
use crate::layout::{Layout, to_world};
use crate::math::Vec3;
use crate::surface::{FlatSurface, RoadSurface, tilt_to_grade};
use crate::track::{Centreline, CentrelineError, Frame};

/// The racing line's frames, ready for the AI writer, starting at the line point nearest `start`.
///
/// Each frame sits on the line, heads along it, and carries its distances to the left and
/// right track edges (the line's offset is positive to the left). Distances count along the
/// line from that start, so the AI line begins at the start line as the road does. Plan
/// coordinates map into the AC1 Y-up world as the layout's do.
///
/// # Errors
/// [`CentrelineError`] if the line has too few points to form a loop.
pub fn ai_centreline(
    layout: &Layout,
    line: &RacingLine,
    start: Vec3,
) -> Result<Centreline, CentrelineError> {
    // A level road: every point at height zero.
    ai_centreline_on(layout, line, start, &FlatSurface)
}

/// As [`ai_centreline`], with each point raised onto `surface` (queried by layout
/// distance, so `surface` must be built on `layout`) at its offset across the road,
/// and each heading tilted to the line's own grade.
///
/// # Errors
/// [`CentrelineError`] if the line has too few points to form a loop.
pub fn ai_centreline_on(
    layout: &Layout,
    line: &RacingLine,
    start: Vec3,
    surface: &dyn RoadSurface,
) -> Result<Centreline, CentrelineError> {
    // Step 1: the last point sits a whole line length on (on a circuit it repeats the first), so it is left out.
    let points = match line.points.split_last() {
        Some((last, rest)) if last.s >= line.length_m => rest,
        _ => &line.points[..],
    };
    if points.is_empty() {
        return Err(CentrelineError::Empty);
    }
    // Step 2: begin at the point nearest the start, and count distances on from it round the lap.
    let near = |p: &LinePoint| (to_world(p.x, p.y) - start).length();
    let first = (0..points.len())
        .min_by(|&a, &b| near(&points[a]).total_cmp(&near(&points[b])))
        .unwrap_or(0);
    let base = points[first].s;
    let frames = (0..points.len())
        .map(|k| {
            let p = &points[(first + k) % points.len()];
            let distance = (p.s - base).rem_euclid(line.length_m);
            line_frame(layout, p, distance, surface)
        })
        .collect();
    // Step 3: tilt each heading with the climb between its neighbours.
    tilt_to_grade(&Centreline::new(frames, line.length_m)?)
}

/// The AI frame for the racing line point `p`, `distance` metres along the AI line: on
/// the line, heading along it, with its distances to the left and right track edges
/// (the line's offset is positive to the left) and raised onto `surface` there.
fn line_frame(layout: &Layout, p: &LinePoint, distance: f64, surface: &dyn RoadSurface) -> Frame {
    // Step 1: the road's half width there, split by the line's offset.
    let half = layout.track_at(p.track_s).half_width;
    let (sin, cos) = p.heading.sin_cos();
    let forward = Vec3::new(cos, 0.0, -sin);
    let (left, right) = ((half - p.offset_m).max(0.0), (half + p.offset_m).max(0.0));
    // Step 2: the road's height under the point, on its banked and profiled surface.
    let mut position = to_world(p.x, p.y);
    position.y = surface.height(p.track_s, p.offset_m, half, half);
    Frame::flat(position, forward, distance, left, right)
}

/// The racing line of a point-to-point road (T-071) as an open AI line from the road's
/// start to its end, raised onto `surface` as [`ai_centreline_on`] does: the frames
/// follow the line's own points in order, distances counted from the first.
///
/// # Errors
/// [`CentrelineError`] if the line has fewer than two points or no length.
pub fn ai_open_centreline_on(
    layout: &Layout,
    line: &RacingLine,
    surface: &dyn RoadSurface,
) -> Result<Centreline, CentrelineError> {
    // Step 1: every point in order, its distance measured from the first.
    let base = line.points.first().map_or(0.0, |p| p.s);
    let frames = line
        .points
        .iter()
        .map(|p| line_frame(layout, p, p.s - base, surface))
        .collect();
    // Step 2: tilt each heading with the climb between its neighbours.
    tilt_to_grade(&Centreline::open(frames)?)
}

#[cfg(test)]
mod tests;
