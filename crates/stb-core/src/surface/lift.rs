//! Applies a road surface to a flat centreline, giving 3D frames.

use super::RoadSurface;
use crate::math::{UP, Vec3};
use crate::track::{Centreline, CentrelineError, Frame};

/// The centreline raised onto `surface`.
///
/// Each frame keeps its plan position, plan distance and widths. Its centre is
/// raised to the surface's height on the centreline, its heading tilts with the
/// grade, it is banked by the cross slope between the two edges, and it carries the
/// surface's cross-section on top. The side vector stays level, so the road's
/// footprint is unchanged (design choice 3). With a profile that is not pinned at
/// the centre the centre rises or falls by the profile's height there.
///
/// # Errors
/// Never in practice: the frames' distances are unchanged, so the result is as
/// valid as `line`. The error is passed on from [`Centreline::new`].
pub fn lift(line: &Centreline, surface: &dyn RoadSurface) -> Result<Centreline, CentrelineError> {
    // Lift the frames; their distances are unchanged, so the loop (or open road) stays valid.
    line.with_frames(lift_frames(line.frames(), surface))
}

/// `frames` raised onto `surface`, as [`lift`] does, for runs of frames that are not a
/// closed loop (an open section in the preview). `distance` is the plan distance the
/// surface is queried at.
#[must_use]
pub fn lift_frames(frames: &[Frame], surface: &dyn RoadSurface) -> Vec<Frame> {
    // Lift each frame on its own; the surface is smooth, so neighbours agree.
    frames
        .iter()
        .map(|frame| lift_frame(frame, surface))
        .collect()
}

/// One frame raised, tilted, banked and shaped to match `surface`.
///
/// The heading tilts with the baseline's grade only: a profile's change along the
/// lap moves the centre only for slices pinned at an edge, and then by centimetres.
fn lift_frame(frame: &Frame, surface: &dyn RoadSurface) -> Frame {
    // Heights and their rates along the lap, measured on the centreline.
    let (left, right) = (frame.half_width_left, frame.half_width_right);
    let section = surface.section(frame.distance);
    let rates = surface.section_slope(frame.distance);
    let profile = surface.profile(frame.distance);
    let mut position = frame.position;
    position.y = section.height_at(0.0, left, right) + profile.height_at(0.0, left, right);
    let grade = rates.height_at(0.0, left, right);
    graded(frame, position, grade)
        .with_cross_slope(section.cross_slope(left, right))
        .with_profile(profile)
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
    .with_profile(frame.profile)
}

/// The same loop with each heading tilted to the climb between its neighbours
/// (height change over plan distance), for lines whose points were raised one by
/// one, such as the AI line. Positions, distances, widths and banking are unchanged.
///
/// # Errors
/// Never in practice: the distances are unchanged. Passed on from [`Centreline::new`].
pub fn tilt_to_grade(line: &Centreline) -> Result<Centreline, CentrelineError> {
    // Central difference round the loop: the frames before and after each one. An
    // open road's ends have no frame beyond them, so they use their own instead.
    let (count, length) = (line.len(), line.length());
    let open = line.is_open();
    let tilted = (0..count)
        .map(|i| {
            let before_i = if open {
                i.saturating_sub(1)
            } else {
                i + count - 1
            };
            let after_i = if open { (i + 1).min(count - 1) } else { i + 1 };
            let (before, here, after) = (
                line.wrapped(before_i),
                line.wrapped(i),
                line.wrapped(after_i),
            );
            let run = (after.distance - before.distance).rem_euclid(length);
            let rise = after.position.y - before.position.y;
            let grade = if run > 0.0 { rise / run } else { 0.0 };
            graded(here, here.position, grade)
        })
        .collect();
    line.with_frames(tilted)
}

#[cfg(test)]
mod tests;
