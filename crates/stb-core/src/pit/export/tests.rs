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
fn lanes_without_boxes_are_refused() {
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

#[test]
fn a_crossing_lane_exports_on_a_bridge_with_its_ai_line_over_the_road() {
    // The stadium's first straight as a crowned road along plan y = 0.
    let road = lane::test_ground::CrownedRoad {
        crest: 0.0,
        reach: crate::pit::test_support::ROAD_WIDTH_M / 2.0,
    };
    let spec = crate::pit::test_support::crossing_lane();
    let shape = build_pit(&spec, &ids(), &stadium()).unwrap();
    let export = pit_export(&spec, &shape, &racing_line(), &road).unwrap();
    let c = shape.crossings[0];
    // The lane and its AI line stand the clearance over the road where they cross it.
    let lane = export.scene.lane.frames();
    // The crown's crest, 0.3 m up, may fall between the lane's columns by a hair.
    let deck_m = 0.3 + spec.exit.clearance_m - 0.01;
    assert!(
        lane[c.first..=c.last]
            .iter()
            .all(|f| f.position.y >= deck_m)
    );
    let ai_top = export
        .ai
        .path
        .iter()
        .map(|f| f.position.y)
        .fold(0.0, f64::max);
    assert!(ai_top >= deck_m && ai_top < deck_m + 0.02, "{ai_top}");
    // The stretch over the road is a deck; the lane's ends and the boxes are on the ground.
    assert!(export.scene.decks[c.first..=c.last].iter().all(|&d| d));
    assert!(!export.scene.decks[0] && !export.scene.decks[lane.len() - 1]);
    let on_road = |f: &Frame| {
        (f.position.y - PIT_LIFT_M - road.height(f.position.x, -f.position.z)).abs() < 1e-9
    };
    assert!(export.scene.boxes.iter().all(on_road));
    // The bridge's slab, parapets and abutments stand on that raised stretch.
    let parts = |part| {
        export
            .scene
            .structure
            .iter()
            .filter(|b| b.part == part)
            .count()
    };
    assert_eq!(
        (
            parts(crate::pit::Part::Slab),
            parts(crate::pit::Part::Parapet)
        ),
        (1, 2)
    );
    assert_eq!(parts(crate::pit::Part::Abutment), 2);
    let no_room =
        |w: &crate::pit::PitWarning| matches!(w, crate::pit::PitWarning::NoRoomToCross { .. });
    assert!(!shape.warnings.iter().any(no_room));
}

#[test]
fn a_crossing_without_room_for_its_ramps_is_refused() {
    let mut cramped = crate::pit::test_support::crossing_lane();
    cramped.exit.points.clear();
    assert_eq!(
        exported(&cramped),
        Err(PitExportError::NoRoomToCross(PitEnd::Exit))
    );
    let text = PitExportError::NoRoomToCross(PitEnd::Entry).to_string();
    assert!(
        text.contains("pit entry crosses the track without room"),
        "{text}"
    );
}

#[test]
fn a_lane_that_crosses_nothing_has_no_bridge() {
    let export = exported(&lane()).unwrap();
    assert!(export.scene.structure.is_empty());
}

#[test]
fn a_merge_can_ask_for_a_plain_deck() {
    let road = lane::test_ground::CrownedRoad {
        crest: 0.0,
        reach: crate::pit::test_support::ROAD_WIDTH_M / 2.0,
    };
    let mut spec = crate::pit::test_support::crossing_lane();
    spec.exit.bridge = crate::pit::Bridge {
        deck_thickness_m: 0.0,
        parapet_height_m: 0.0,
        abutment_m: 0.0,
        ..crate::pit::Bridge::default()
    };
    let shape = build_pit(&spec, &ids(), &stadium()).unwrap();
    let export = pit_export(&spec, &shape, &racing_line(), &road).unwrap();
    assert!(export.scene.structure.is_empty());
}

#[test]
fn only_the_limiters_zone_is_marked_for_pit_road() {
    // The default zone runs from before the body to past it, so it sits inside the lane.
    let spec = lane();
    let shape = build_pit(&spec, &ids(), &stadium()).unwrap();
    let export = pit_export(&spec, &shape, &racing_line(), &flat).unwrap();
    let (first, last) = export.scene.limiter.expect("a limiter zone");
    assert!(shape.samples[first].s >= shape.limiter.0);
    assert!(shape.samples[last].s <= shape.limiter.1);
    // The zone ends before the lane does: the exit merge is outside it.
    assert!(last < shape.samples.len() - 1);
    assert!(first > 0);
}
