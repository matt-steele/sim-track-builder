//! A built pit lane made ready for export (T-039): its road and boxes for the scene,
//! and the AI line through it, which leaves the racing line before the entry and
//! rejoins it after the exit so AI cars can find it.

use std::fmt;

use super::blend::blend_curve;
use super::build::PIT_STEP_M;
use super::paint::pit_paint;
use super::shape::{PitShape, PitShapeError};
use super::spec::PitLaneSpec;
use crate::acdata::SpeedLimit;
use crate::export::PitAi;
use crate::layout::{PlanPoint, Pose, to_world};
use crate::math::{UP, Vec3};
use crate::scene::PitScene;
use crate::surface::CrossProfile;
use crate::track::{Centreline, CentrelineError, Frame};

/// How far the pit lane's road sits above the ground, metres, so it wins over the
/// grass it lies on (AC takes the top surface) without a step a car would feel.
pub const PIT_LIFT_M: f64 = 0.02;
/// How far along the racing line the AI line leaves it before the entry merge, and
/// rejoins it after the exit merge, metres.
pub const AI_LEAD_M: f64 = 50.0;
/// Kilometres per hour in one metre per second.
const KMH_PER_MS: f64 = 3.6;

/// A pit lane ready to export.
#[derive(Debug, Clone, PartialEq)]
pub struct PitExport {
    /// Its road and boxes, for the scene.
    pub scene: PitScene,
    /// Its AI line, for `ai/pit_lane.ai`.
    pub ai: PitAi,
}

/// Why a pit lane cannot be exported.
#[derive(Debug, Clone, PartialEq)]
pub enum PitExportError {
    /// A merge is on the far side of the track, so the lane crosses it; that needs a
    /// bridge or tunnel, which comes with elevation.
    CrossesTrack,
    /// No pit box fits on the lane's body.
    NoBoxes,
    /// The lane does not build.
    Shape(PitShapeError),
    /// The lane's centreline could not be made.
    Line(CentrelineError),
}

impl fmt::Display for PitExportError {
    /// A one-line description for logs and the UI.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // One message per case.
        match self {
            Self::CrossesTrack => write!(
                f,
                "the pit lane crosses the track; put both merges on the lane's side to export"
            ),
            Self::NoBoxes => write!(f, "no pit box fits on the pit lane; lengthen its body"),
            Self::Shape(e) => write!(f, "{e}"),
            Self::Line(e) => write!(f, "pit lane: {e}"),
        }
    }
}

impl std::error::Error for PitExportError {}

/// The ground's height at a plan point `(x east, y north)`, metres: the main road's
/// surface, so the pit lane follows the track's elevation.
pub type Ground<'a> = &'a dyn Fn(f64, f64) -> f64;

/// A plan point in world space, `lift_m` above the ground there.
fn world(at: PlanPoint, ground: Ground, lift_m: f64) -> Vec3 {
    to_world(at.0, at.1) + UP * (ground(at.0, at.1) + lift_m)
}

/// A plan heading as a level world direction.
fn forward(heading: f64) -> Vec3 {
    let (sin, cos) = heading.sin_cos();
    Vec3::new(cos, 0.0, -sin)
}

/// World frames through `points` with half widths `halves`: each heads from the point
/// before to the point after (so it climbs with the ground), and its distance is the
/// plan distance from the first point.
fn frames_through(points: &[Vec3], halves: &[f64]) -> Vec<Frame> {
    let last = points.len() - 1;
    let mut distance = 0.0;
    (0..=last)
        .map(|i| {
            if i > 0 {
                let step = points[i] - points[i - 1];
                distance += step.x.hypot(step.z);
            }
            let ahead = points[(i + 1).min(last)] - points[i.saturating_sub(1)];
            Frame::flat(points[i], ahead, distance, halves[i], halves[i])
        })
        .collect()
}

/// A world frame as a plan pose.
fn plan_pose(frame: &Frame) -> Pose {
    Pose {
        x: frame.position.x,
        y: -frame.position.z,
        heading: (-frame.forward.z).atan2(frame.forward.x),
    }
}

/// `frame` raised so the lower of its two edges sits where the frame was (on the ground
/// plus [`PIT_LIFT_M`]): a crowned lane then rises to a crest in the middle and meets the
/// ground at its edges, instead of sinking under the grass and leaving a step.
fn raised_to_edges(mut frame: Frame) -> Frame {
    let lowest_edge = frame
        .point_at(frame.half_width_left)
        .y
        .min(frame.point_at(-frame.half_width_right).y);
    frame.position.y += frame.position.y - lowest_edge;
    frame
}

/// The lane's centreline in world space, lifted onto the ground.
fn lane_line(
    shape: &PitShape,
    ground: Ground,
    profile: CrossProfile,
) -> Result<Centreline, CentrelineError> {
    let points: Vec<Vec3> = shape
        .samples
        .iter()
        .map(|p| world((p.pose.x, p.pose.y), ground, PIT_LIFT_M))
        .collect();
    let halves: Vec<f64> = shape.samples.iter().map(|p| p.half_width).collect();
    // Each frame carries the lane's cross-section; it scales with the frame's half
    // width, so it fades to nothing at a flared tip.
    let frames: Vec<Frame> = frames_through(&points, &halves)
        .into_iter()
        .map(|f| raised_to_edges(f.with_profile(profile)))
        .collect();
    // A centreline's distances stay below its length, so the open lane ends a step past its last sample.
    let length = frames.last().map_or(0.0, |f| f.distance) + PIT_STEP_M;
    Centreline::new(frames, length)
}

/// The racing line frame nearest the plan point `at` (measured in plan, so heights do
/// not matter), then `lead_m` further along it (negative goes back).
fn on_racing_line(ai_line: &Centreline, at: PlanPoint, lead_m: f64) -> Frame {
    let target = to_world(at.0, at.1);
    let plan_gap = |f: &Frame| (f.position.x - target.x).hypot(f.position.z - target.z);
    let nearest = ai_line
        .frames()
        .iter()
        .min_by(|a, b| plan_gap(a).total_cmp(&plan_gap(b)))
        .map_or(0.0, |f| f.distance);
    ai_line.sample_at(nearest + lead_m)
}

/// The AI path's plan points with their half widths: from the racing line into the
/// lane's start, along the lane, and out of its end back onto the racing line; and
/// the index of the lane's first sample among them.
fn ai_points(shape: &PitShape, ai_line: &Centreline) -> (Vec<(PlanPoint, f64)>, usize) {
    let (first, last) = (shape.samples[0], shape.samples[shape.samples.len() - 1]);
    let leave = plan_pose(&on_racing_line(
        ai_line,
        (first.pose.x, first.pose.y),
        -AI_LEAD_M,
    ));
    let rejoin = plan_pose(&on_racing_line(
        ai_line,
        (last.pose.x, last.pose.y),
        AI_LEAD_M,
    ));
    let lead_in = blend_curve(leave, first.pose, &[]);
    let lead_out = blend_curve(last.pose, rejoin, &[]);
    // Each lead curve shares its lane end with the lane, so that point is taken once.
    let mut points: Vec<(PlanPoint, f64)> = lead_in[..lead_in.len() - 1]
        .iter()
        .map(|p| (*p, first.half_width))
        .collect();
    let lane_start = points.len();
    points.extend(
        shape
            .samples
            .iter()
            .map(|p| ((p.pose.x, p.pose.y), p.half_width)),
    );
    points.extend(lead_out[1..].iter().map(|p| (*p, last.half_width)));
    (points, lane_start)
}

/// World frames along the AI path's plan `points`, on the ground.
fn path_frames(points: &[(PlanPoint, f64)], ground: Ground) -> Vec<Frame> {
    let at: Vec<Vec3> = points.iter().map(|(p, _)| world(*p, ground, 0.0)).collect();
    let halves: Vec<f64> = points.iter().map(|(_, h)| *h).collect();
    frames_through(&at, &halves)
}

/// The pit lane's road and boxes for the scene, built from `shape` (made from `spec`)
/// on the `ground` (the main road's heights). The export and the 3D preview both draw
/// this, so what you see is what is written.
///
/// # Errors
/// [`PitExportError`] if the lane crosses the track, holds no box, or has no usable line.
pub fn pit_lane_scene(
    spec: &PitLaneSpec,
    shape: &PitShape,
    ground: Ground,
) -> Result<PitScene, PitExportError> {
    // A lane that crosses the track or holds no box cannot be exported or drawn.
    if !shape.can_export() {
        return Err(PitExportError::CrossesTrack);
    }
    if shape.boxes.is_empty() {
        return Err(PitExportError::NoBoxes);
    }
    let lane =
        lane_line(shape, ground, spec.profile.cross_profile()).map_err(PitExportError::Line)?;
    let boxes = shape
        .boxes
        .iter()
        .map(|b| {
            let at = world((b.pose.x, b.pose.y), ground, PIT_LIFT_M);
            Frame::flat(at, forward(b.pose.heading), b.s, 0.0, 0.0)
        })
        .collect();
    let paint = pit_paint(spec, shape, &lane);
    Ok(PitScene { lane, boxes, paint })
}

/// `shape` (built from `spec`) ready to export beside the racing line `ai_line`, on
/// the `ground` (the main road's heights).
///
/// # Errors
/// [`PitExportError`] if the lane crosses the track, holds no box, or has no usable line.
pub fn pit_export(
    spec: &PitLaneSpec,
    shape: &PitShape,
    ai_line: &Centreline,
    ground: Ground,
) -> Result<PitExport, PitExportError> {
    let scene = pit_lane_scene(spec, shape, ground)?;
    let (points, lane_start) = ai_points(shape, ai_line);
    let path = path_frames(&points, ground);
    // The limiter is measured along the lane; the AI path starts a lead-in earlier.
    let lead_in = path[lane_start].distance;
    Ok(PitExport {
        scene,
        ai: PitAi {
            path,
            limit: SpeedLimit {
                from_m: lead_in + shape.limiter.0,
                to_m: lead_in + shape.limiter.1,
                speed: spec.limiter.speed_kmh / KMH_PER_MS,
            },
        },
    })
}

#[cfg(test)]
mod tests;
