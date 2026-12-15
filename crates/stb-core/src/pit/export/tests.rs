//! Unit tests for making a pit lane ready for export.

use super::*;
use crate::pit::test_support::{STRAIGHT_M, ids, stadium};
use crate::pit::{PitEnd, Side, build_pit};
use crate::surface::ProfilePreset;

/// The default pit lane beside the stadium's first straight, on the inside (left).
fn lane() -> PitLaneSpec {
    PitLaneSpec::beside("e1", STRAIGHT_M, Side::Left)
}

/// The stadium's centreline, standing in for the racing line.
fn racing_line() -> Centreline {
    stadium().centreline().unwrap()
}

/// Flat ground at sea level.
fn flat(_x: f64, _y: f64) -> f64 {
    0.0
}

/// `spec` built on the stadium and made ready for export.
fn exported(spec: &PitLaneSpec) -> Result<PitExport, PitExportError> {
    let shape = build_pit(spec, &ids(), &stadium()).unwrap();
    pit_export(spec, &shape, &racing_line(), &flat)
}

#[test]
fn the_lane_and_boxes_sit_lifted_where_the_shape_put_them() {
    let spec = lane();
    let shape = build_pit(&spec, &ids(), &stadium()).unwrap();
    let export = pit_export(&spec, &shape, &racing_line(), &flat).unwrap();
    let lane = &export.scene.lane;
    assert_eq!(lane.len(), shape.samples.len());
    let first = lane.frames()[0];
    let sample = shape.samples[0];
    assert!((first.position.x - sample.pose.x).abs() < 1e-9);
    assert!((first.position.z + sample.pose.y).abs() < 1e-9);
    assert!((first.position.y - PIT_LIFT_M).abs() < 1e-12);
    assert_eq!(first.half_width_left, sample.half_width);
    // Boxes face along the lane: the straight body runs east.
    assert_eq!(export.scene.boxes.len(), shape.boxes.len());
    assert!((export.scene.boxes[0].forward.x - 1.0).abs() < 1e-6);
}

#[test]
fn the_ai_line_leaves_and_rejoins_the_racing_line() {
    let spec = lane();
    let export = exported(&spec).unwrap();
    let path = &export.ai.path;
    let racing = racing_line();
    let near_racing = |at: Vec3| {
        racing
            .frames()
            .iter()
            .map(|f| (f.position - at).length())
            .fold(f64::INFINITY, f64::min)
    };
    assert!(near_racing(path[0].position) < 1.0);
    assert!(near_racing(path[path.len() - 1].position) < 1.0);
    // Distances rise, steps stay small, and the limiter sits inside the path.
    assert!(path.windows(2).all(|w| w[1].distance > w[0].distance));
    assert!(
        path.windows(2)
            .all(|w| (w[1].position - w[0].position).length() < 2.0)
    );
    let limit = export.ai.limit;
    assert!(limit.from_m > AI_LEAD_M * 0.9 && limit.to_m < path[path.len() - 1].distance);
    assert!((limit.speed - spec.limiter.speed_kmh / 3.6).abs() < 1e-12);
}

#[test]
fn the_lane_boxes_and_ai_line_follow_the_ground() {
    // Ground rising 1 m for every 10 m east.
    let slope = |x: f64, _y: f64| x / 10.0;
    let spec = lane();
    let shape = build_pit(&spec, &ids(), &stadium()).unwrap();
    let export = pit_export(&spec, &shape, &racing_line(), &slope).unwrap();
    let on_ground =
        |f: &Frame, lift: f64| (f.position.y - (f.position.x / 10.0 + lift)).abs() < 1e-9;
    assert!(
        export
            .scene
            .lane
            .frames()
            .iter()
            .all(|f| on_ground(f, PIT_LIFT_M))
    );
    assert!(export.scene.boxes.iter().all(|f| on_ground(f, PIT_LIFT_M)));
    assert!(export.ai.path.iter().all(|f| on_ground(f, 0.0)));
    // Lane frames climb with the slope, but distances stay plan distances.
    let lane = export.scene.lane.frames();
    let middle = lane[lane.len() / 2];
    assert!(middle.forward.y > 0.0);
    let step = lane[1].position - lane[0].position;
    assert!((lane[1].distance - step.x.hypot(step.z)).abs() < 1e-9);
}

#[test]
fn crossings_and_lanes_without_boxes_are_refused() {
    let mut crossing = lane();
    crossing.merge_mut(PitEnd::Exit).at.side = Side::Right;
    assert_eq!(exported(&crossing), Err(PitExportError::CrossesTrack));
    let mut no_room = lane();
    no_room.boxes.first_m = 5000.0;
    assert_eq!(exported(&no_room), Err(PitExportError::NoBoxes));
}

#[test]
fn plan_poses_and_world_frames_agree() {
    let pose = Pose {
        x: 3.0,
        y: 4.0,
        heading: 0.5,
    };
    let at = world((pose.x, pose.y), &flat, 0.0);
    let frame = Frame::flat(at, forward(pose.heading), 0.0, 1.0, 1.0);
    let back = plan_pose(&frame);
    assert!((back.x - 3.0).abs() < 1e-12 && (back.y - 4.0).abs() < 1e-12);
    assert!((back.heading - 0.5).abs() < 1e-12);
}

#[test]
fn errors_describe_themselves() {
    assert!(PitExportError::CrossesTrack.to_string().contains("crosses"));
    assert!(PitExportError::NoBoxes.to_string().contains("box"));
    let shape = PitExportError::Shape(PitShapeError::UnknownElement("x".to_owned()));
    assert!(shape.to_string().contains("missing element x"));
    let line = PitExportError::Line(CentrelineError::Empty);
    assert!(line.to_string().starts_with("pit lane: "));
}

#[test]
fn a_flat_lane_has_flat_frames_and_a_crowned_one_falls_to_its_edges() {
    let mut spec = lane();
    let flat_lane = exported(&spec).unwrap().scene.lane;
    assert!(flat_lane.frames().iter().all(|f| f.profile.is_flat()));
    spec.profile = ProfilePreset::Crowned;
    let crowned = exported(&spec).unwrap().scene.lane;
    // Mid-lane the crest is above its edges, and the edges stay at the lane's lift
    // above the ground, so the crowned lane meets the ground with no step.
    let mid = crowned.frames()[crowned.len() / 2];
    for edge in [mid.half_width_left, -mid.half_width_right] {
        assert!((mid.point_at(edge).y - PIT_LIFT_M).abs() < 1e-9);
    }
    assert!(mid.position.y > PIT_LIFT_M + 0.05);
    // The pointed tip has next to no crown.
    let tip = crowned.frames()[0];
    assert!((tip.position.y - PIT_LIFT_M).abs() < 0.01);
}

#[test]
fn the_lane_scene_matches_the_exports_scene() {
    // The preview draws `pit_lane_scene`; the export must carry the same lane and boxes.
    let spec = lane();
    let shape = build_pit(&spec, &ids(), &stadium()).unwrap();
    let scene = pit_lane_scene(&spec, &shape, &flat).unwrap();
    let export = pit_export(&spec, &shape, &racing_line(), &flat).unwrap();
    assert_eq!(scene, export.scene);
}
