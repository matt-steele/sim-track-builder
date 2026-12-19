//! A built pit lane made ready for export (T-039): its road and boxes for the scene,
//! and the AI line through it, which leaves the racing line before the entry and
//! rejoins it after the exit so AI cars can find it.

use std::fmt;

mod deck;
mod lane;

use super::blend::blend_curve;
use super::paint::pit_paint;
use super::shape::{PitShape, PitShapeError};
use super::spec::{PitEnd, PitLaneSpec};
use super::structure::{StructureLane, bridge_beams};
use crate::acdata::SpeedLimit;
use crate::export::PitAi;
use crate::layout::{PlanPoint, Pose, to_world};
use crate::math::{UP, Vec3};
use crate::scene::PitScene;
use crate::track::{Centreline, CentrelineError, Frame};
use deck::{decks, raise_at};
use lane::lane_line;

/// How far the pit lane's road sits above the ground, metres, so it wins over the
/// grass it lies on (AC takes the top surface) without a step a car would feel.
pub const PIT_LIFT_M: f64 = 0.02;
/// How far along the racing line the AI line leaves it before the entry merge, and
/// rejoins it after the exit merge, metres.
pub const AI_LEAD_M: f64 = 50.0;
/// Kilometres per hour in one metre per second.
pub const KMH_PER_MS: f64 = 3.6;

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
    /// No pit box fits on the lane's body.
    NoBoxes,
    /// A blend crosses the track without room for the ramps over it (T-086).
    NoRoomToCross(PitEnd),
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
            Self::NoBoxes => write!(f, "no pit box fits on the pit lane; lengthen its body"),
            Self::NoRoomToCross(end) => write!(
                f,
                "the pit {} crosses the track without room for its ramps; take its blend further from the track first",
                if *end == PitEnd::Entry {
                    "entry"
                } else {
                    "exit"
                }
            ),
            Self::Shape(e) => write!(f, "{e}"),
            Self::Line(e) => write!(f, "pit lane: {e}"),
        }
    }
}

impl std::error::Error for PitExportError {}

/// What a pit lane is laid on: the main road's surface, held level with its edge
/// beyond it, so the lane follows the track's elevation.
pub trait PitGround {
    /// The height at plan point `(x east, y north)`, metres.
    fn height(&self, x: f64, y: f64) -> f64;

    /// How far plan point `(x east, y north)` lies beyond the main road's edge,
    /// metres; 0 on the road. A lane takes the road's own shape where it touches the
    /// road and grows its own cross-section as it draws clear of it (T-144).
    fn off_road_m(&self, x: f64, y: f64) -> f64;
}

/// Ground given by its heights alone, with no main road on it.
impl<F: Fn(f64, f64) -> f64> PitGround for F {
    /// The function's value at `(x, y)`.
    fn height(&self, x: f64, y: f64) -> f64 {
        self(x, y)
    }

    /// Infinitely far: there is no road.
    fn off_road_m(&self, _x: f64, _y: f64) -> f64 {
        f64::INFINITY
    }
}

/// The ground a pit lane is laid on.
pub type Ground<'a> = &'a dyn PitGround;

/// A plan point in world space, `lift_m` above the ground there.
fn world(at: PlanPoint, ground: Ground, lift_m: f64) -> Vec3 {
    to_world(at.0, at.1) + UP * (ground.height(at.0, at.1) + lift_m)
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

/// One point of the AI path in plan: where it is, the lane's half width there, and
/// the lane's height there where it is raised to cross the track (T-086), metres;
/// `None` on the ground.
type PathPoint = (PlanPoint, f64, Option<f64>);

/// The AI path's plan points: from the racing line into the lane's start, along the
/// lane (at `raised` heights where it crosses the track, one per lane sample), and out
/// of its end back onto the racing line; and the index of the lane's first sample.
fn ai_points(
    shape: &PitShape,
    ai_line: &Centreline,
    raised: &[Option<f64>],
) -> (Vec<PathPoint>, usize) {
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
    let mut points: Vec<PathPoint> = lead_in[..lead_in.len() - 1]
        .iter()
        .map(|p| (*p, first.half_width, None))
        .collect();
    let lane_start = points.len();
    points.extend(
        shape
            .samples
            .iter()
            .zip(raised)
            .map(|(p, height)| ((p.pose.x, p.pose.y), p.half_width, *height)),
    );
    points.extend(lead_out[1..].iter().map(|p| (*p, last.half_width, None)));
    (points, lane_start)
}

/// World frames along the AI path's plan `points`, on the ground or raised with the lane.
fn path_frames(points: &[PathPoint], ground: Ground) -> Vec<Frame> {
    let at: Vec<Vec3> = points
        .iter()
        .map(|(p, _, height)| match height {
            Some(y) => to_world(p.0, p.1) + UP * *y,
            None => world(*p, ground, 0.0),
        })
        .collect();
    let halves: Vec<f64> = points.iter().map(|(_, h, _)| *h).collect();
    frames_through(&at, &halves)
}

/// The pit lane's road and boxes for the scene, built from `shape` (made from `spec`)
/// on the `ground` (the main road's heights). The export and the 3D preview both draw
/// this, so what you see is what is written.
///
/// # Errors
/// [`PitExportError`] if the lane holds no box, crosses the track without room for its
/// ramps, or has no usable line.
pub fn pit_lane_scene(
    spec: &PitLaneSpec,
    shape: &PitShape,
    ground: Ground,
) -> Result<PitScene, PitExportError> {
    raised_scene(spec, shape, ground).map(|(scene, _)| scene)
}

/// [`pit_lane_scene`], and per lane sample the height of the lane's surface (less its
/// lift) where it is raised to cross the track, for the AI line.
fn raised_scene(
    spec: &PitLaneSpec,
    shape: &PitShape,
    ground: Ground,
) -> Result<(PitScene, Vec<Option<f64>>), PitExportError> {
    // A lane that holds no box, or crosses the track with no room to climb over it,
    // cannot be exported or drawn.
    if shape.boxes.is_empty() {
        return Err(PitExportError::NoBoxes);
    }
    if let Some(end) = shape.cramped_crossing() {
        return Err(PitExportError::NoRoomToCross(end));
    }
    let lane =
        lane_line(shape, ground, spec.profile.cross_profile()).map_err(PitExportError::Line)?;
    // Boxes stand on the lane, raised with it where it climbs to a crossing.
    let boxes = shape
        .boxes
        .iter()
        .map(|b| {
            let lift = PIT_LIFT_M + raise_at(shape, &lane.raises, b.s);
            let at = world((b.pose.x, b.pose.y), ground, lift);
            Frame::flat(at, forward(b.pose.heading), b.s, 0.0, 0.0)
        })
        .collect();
    let paint = pit_paint(spec, shape, &lane.line);
    let decks = decks(shape, &lane.raises, ground);
    let raised = lane
        .line
        .frames()
        .iter()
        .zip(&lane.raises)
        .map(|(f, &r)| (r > 0.0).then_some(f.position.y - PIT_LIFT_M))
        .collect();
    // The bridges' solid parts stand on the lane, measured from the main road's edge.
    let clear_of_road: Vec<f64> = shape
        .samples
        .iter()
        .map(|p| ground.off_road_m(p.pose.x, p.pose.y) - p.half_width)
        .collect();
    let structure = bridge_beams(
        &StructureLane {
            frames: lane.line.frames(),
            raises: &lane.raises,
            decks: &decks,
            clear_of_road_m: &clear_of_road,
        },
        &shape.crossings,
        &|end| spec.merge(end).bridge,
    );
    let scene = PitScene {
        lane: lane.line,
        boxes,
        paint,
        decks,
        structure,
        limiter: Some(limiter_frames(shape)),
    };
    Ok((scene, raised))
}

/// The first and last lane sample inside the limiter's zone: the stretch built as `PIT`
/// road, so AC's limiter starts and ends where the zone does.
fn limiter_frames(shape: &PitShape) -> (usize, usize) {
    let (from_s, to_s) = shape.limiter;
    // Step 1: the first sample at or past the zone's start.
    let first = shape
        .samples
        .iter()
        .position(|p| p.s >= from_s)
        .unwrap_or(0);
    // Step 2: the last sample at or before its end, never before the first.
    let last = shape
        .samples
        .iter()
        .rposition(|p| p.s <= to_s)
        .unwrap_or(first);
    (first, last.max(first))
}

/// `shape` (built from `spec`) ready to export beside the racing line `ai_line`, on
/// the `ground` (the main road's heights).
///
/// # Errors
/// [`PitExportError`] if the lane holds no box, crosses the track without room for its
/// ramps, or has no usable line.
pub fn pit_export(
    spec: &PitLaneSpec,
    shape: &PitShape,
    ai_line: &Centreline,
    ground: Ground,
) -> Result<PitExport, PitExportError> {
    let (scene, raised) = raised_scene(spec, shape, ground)?;
    let (points, lane_start) = ai_points(shape, ai_line, &raised);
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
