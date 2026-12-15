//! Applies a road surface to a flat centreline, giving 3D frames.

use super::RoadSurface;
use crate::math::UP;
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
    let height = section.height_at(0.0, left, right);
    let grade = rates.height_at(0.0, left, right);
    // The plan heading is level and unit length, so adding the grade upwards tilts it.
    let level_forward = (frame.forward - UP * frame.forward.dot(UP)).normalized();
    let mut position = frame.position;
    position.y = height;
    Frame::flat(
        position,
        level_forward + UP * grade,
        frame.distance,
        left,
        right,
    )
    .with_cross_slope(section.cross_slope(left, right))
}

#[cfg(test)]
mod tests;
