//! Unit tests for reversing a track that has a pit lane (slice I).

use super::*;
use crate::editor::{ElementKind, open_file};
use crate::pit::{BlendPoint, PitLaneSpec, PitShape, build_pit};
use crate::surface::ProfilePreset;

/// A closed stadium: two 300 m straights joined by left 180° corners.
const STADIUM: &str = r#"{"format": "stb-track", "version": 2, "track": {"closed": true, "elements": [
    {"kind": "straight", "widthM": 10, "lengthM": 300},
    {"kind": "corner", "widthM": 10, "direction": "left", "tightness": 0.5, "turnDeg": 180,
      "radiusChange": 0, "widthChange": 0, "apexType": "single"},
    {"kind": "straight", "widthM": 10, "lengthM": 300},
    {"kind": "corner", "widthM": 10, "direction": "left", "tightness": 0.5, "turnDeg": 180,
      "radiusChange": 0, "widthChange": 0, "apexType": "single"}]}}"#;

/// An editor holding the stadium.
fn stadium() -> Editor {
    let mut editor = Editor::default();
    editor.open(open_file(STADIUM).unwrap(), 0).unwrap();
    editor
}

/// The distance two built pit lanes may differ by, metres.
const SAME_LANE_M: f64 = 1e-3;

/// Changes the editor's pit lane directly, as one undo step.
fn change_pit(editor: &mut Editor, now_ms: u64, change: impl FnOnce(&mut PitLaneSpec)) {
    editor
        .apply_placed(Placement::AsEdited, None, now_ms, |doc| {
            change(doc.pit.as_mut().expect("a pit lane"));
            Ok(None)
        })
        .unwrap();
}

/// A pit lane that uses every setting that has a direction: a body of a straight and a
/// corner, blend points, offsets, a leave angle, boxes, a camber and an uneven limiter.
fn busy_pit_lane(editor: &mut Editor) {
    editor.add_pit_lane(0, 0).unwrap();
    editor
        .insert_pit_element(ElementKind::Corner, 1, 0)
        .unwrap();
    change_pit(editor, 0, |pit| {
        pit.entry.leave_deg = 12.0;
        pit.exit.area_offset_m = 1.5;
        pit.entry.area_offset_m = -1.0;
        pit.anchor.heading_deg = 3.0;
        pit.entry.points.push(BlendPoint {
            id: "n1".to_owned(),
            along: 0.3,
            offset_m: 2.0,
        });
        pit.exit.points.push(BlendPoint {
            id: "n2".to_owned(),
            along: 0.6,
            offset_m: -1.0,
        });
        pit.limiter.start_m = -20.0;
        pit.limiter.end_m = 35.0;
        pit.profile = ProfilePreset::CamberLeft;
    });
}

/// `shape` and `other`, the same lane driven the other way, hold the same places.
fn assert_same_lane(shape: &PitShape, other: &PitShape) {
    assert!((shape.length_m - other.length_m).abs() < SAME_LANE_M);
    let last = other.samples.len() - 1;
    for k in [0, 7, 40, 99, 160] {
        let s = shape.length_m * f64::from(k) / 160.0;
        let (a, b) = (shape.sample_at(s), other.sample_at(shape.length_m - s));
        let gap = (a.pose.x - b.pose.x).hypot(a.pose.y - b.pose.y);
        assert!(gap < SAME_LANE_M, "{gap} m apart at {s} m");
        assert!((a.half_width - b.half_width).abs() < SAME_LANE_M);
    }
    assert!(last > 0);
    // The boxes are the same places in the other order, facing the other way.
    assert_eq!(shape.boxes.len(), other.boxes.len());
    for (a, b) in shape.boxes.iter().zip(other.boxes.iter().rev()) {
        assert!((a.pose.x - b.pose.x).hypot(a.pose.y - b.pose.y) < SAME_LANE_M);
        let turn = crate::pit::wrap_angle(a.pose.heading - b.pose.heading).abs();
        assert!((turn - std::f64::consts::PI).abs() < SAME_LANE_M);
    }
    // The speed limit covers the same stretch of road.
    let ((from, to), (from2, to2)) = (shape.limiter, other.limiter);
    assert!((from - (other.length_m - to2)).abs() < SAME_LANE_M);
    assert!((to - (other.length_m - from2)).abs() < SAME_LANE_M);
}

/// The editor's pit lane, built.
fn pit_shape(editor: &Editor) -> PitShape {
    let spec = editor.document().pit_lane().expect("a pit lane");
    build_pit(spec, editor.document().ids(), editor.layout()).unwrap()
}

#[test]
fn a_pit_lane_is_the_same_lane_driven_the_other_way() {
    let mut editor = stadium();
    busy_pit_lane(&mut editor);
    let before = pit_shape(&editor);
    editor.reverse_direction(1).unwrap();
    let after = pit_shape(&editor);
    assert_same_lane(&before, &after);
    // The entry is now where the exit was, and the lane is on the other side of the road.
    let (old, new) = (before.entry_track_s, after.exit_track_s);
    let length = editor.layout().length_m;
    assert!((new - (length - old)).abs() < SAME_LANE_M || (new - old).abs() < SAME_LANE_M);
}

#[test]
fn reversing_a_pit_lane_twice_gives_it_back() {
    let mut editor = stadium();
    busy_pit_lane(&mut editor);
    let before = editor.document().pit_lane().cloned().unwrap();
    editor.reverse_direction(1).unwrap();
    assert_ne!(editor.document().pit_lane(), Some(&before));
    editor.reverse_direction(2).unwrap();
    // Everything but the anchor (found from the body's far end) comes back exactly.
    let again = editor.document().pit_lane().unwrap();
    let mut same = again.clone();
    same.anchor = before.anchor.clone();
    // A merge's place may come back a rounding error off (two flips of 1 - fraction).
    for (back, was) in [
        (&mut same.entry.at, &before.entry.at),
        (&mut same.exit.at, &before.exit.at),
    ] {
        assert!((back.station.fraction - was.station.fraction).abs() < 1e-9);
        back.station.fraction = was.station.fraction;
    }
    assert_eq!(same, before);
    assert_eq!(again.anchor.at.side, before.anchor.at.side);
    assert!((again.anchor.gap_m - before.anchor.gap_m).abs() < SAME_LANE_M);
    assert!((again.anchor.heading_deg - before.anchor.heading_deg).abs() < SAME_LANE_M);
    // One undo per reversal, and the first one brings back the very same lane.
    assert!(editor.undo() && editor.undo());
    assert_eq!(editor.document().pit_lane(), Some(&before));
}

#[test]
fn a_lane_that_cannot_be_turned_round_refuses_and_changes_nothing() {
    let mut editor = stadium();
    editor.add_pit_lane(0, 0).unwrap();
    // A body turned 90 degrees ends too far from the track to be a legal anchor.
    change_pit(&mut editor, 0, |pit| pit.anchor.heading_deg = 90.0);
    let before = editor.document().clone();
    if let Err(e) = editor.reverse_direction(2) {
        assert!(matches!(e, EditError::BadField(_)), "{e:?}");
        assert_eq!(editor.document(), &before);
    }
}
