//! Applies a road surface to a flat centreline, giving 3D frames.

use super::RoadSurface;
use crate::math::{UP, Vec3};
use crate::track::{Centreline, CentrelineError, Frame};

/// The centreline raised onto `surface`.
///
/// Each frame keeps its plan position, plan distance and widths. Its centre is
/// raised to the surface's height on the centreline, its heading tilts with the
/// grade, and it is banked by the cross slope between the two edges. The side
/// vector stays level, so the road's footprint is unchanged (design choice 3).
///
/// # Errors
/// Never in practice: the frames' distances are unchanged, so the result is as
/// valid as `line`. The error is passed on from [`Centreline::new`].
pub fn lift(line: &Centreline, surface: &dyn RoadSurface) -> Result<Centreline, CentrelineError> {
    // Lift each frame on its own; the surface is smooth, so neighbours agree.
    let frames = line
        .frames()
        .iter()
        .map(|frame| lift_frame(frame, surface))
        .collect();
    Centreline::new(frames, line.length())
}

/// One frame raised, tilted and banked to match `surface`.
fn lift_frame(frame: &Frame, surface: &dyn RoadSurface) -> Frame {
    // Heights and their rates along the lap, measured on the centreline.
    let (left, right) = (frame.half_width_left, frame.half_width_right);
    let section = surface.section(frame.distance);
    let rates = surface.section_slope(frame.distance);
    let mut position = frame.position;
    position.y = section.height_at(0.0, left, right);
    let grade = rates.height_at(0.0, left, right);
    graded(frame, position, grade).with_cross_slope(section.cross_slope(left, right))
}

/// `frame` moved to `position` with its heading tilted to climb `grade` metres per
/// plan metre. The plan heading is levelled first, so an already tilted frame is
/// re-tilted rather than tilted twice.
fn graded(frame: &Frame, position: Vec3, grade: f64) -> Frame {
    // A level unit heading plus the grade upwards climbs exactly `grade` per plan metre.
    Frame::flat(
        position,
        frame.heading() + UP * grade,
        frame.distance,
        frame.half_width_left,
        frame.half_width_right,
    )
    .with_cross_slope(frame.cross_slope)
}

/// The same loop with each heading tilted to the climb between its neighbours
/// (height change over plan distance), for lines whose points were raised one by
/// one, such as the AI line. Positions, distances, widths and banking are unchanged.
///
/// # Errors
/// Never in practice: the distances are unchanged. Passed on from [`Centreline::new`].
pub fn tilt_to_grade(line: &Centreline) -> Result<Centreline, CentrelineError> {
    // Central difference round the loop: the frames before and after each one.
    let (count, length) = (line.len(), line.length());
    let tilted = (0..count)
        .map(|i| {
            let (before, here, after) = (
                line.wrapped(i + count - 1),
                line.wrapped(i),
                line.wrapped(i + 1),
            );
            let run = (after.distance - before.distance).rem_euclid(length);
            let rise = after.position.y - before.position.y;
            let grade = if run > 0.0 { rise / run } else { 0.0 };
            graded(here, here.position, grade)
        })
        .collect();
    Centreline::new(tilted, length)
}

#[cfg(test)]
mod tests;
