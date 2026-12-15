//! Unit tests for reversing the driving direction.

use super::*;
use crate::editor::{ElementKind, open_file};
use crate::layout::{ChicaneDirection, ChicaneSpec, StraightSpec};

/// A closed stadium: two 300 m straights joined by left 180° corners.
const STADIUM: &str = r#"{"format": "stb-track", "version": 2, "track": {"closed": true, "elements": [
    {"kind": "straight", "widthM": 10, "lengthM": 300},
    {"kind": "corner", "widthM": 10, "direction": "left", "tightness": 0.5, "turnDeg": 180,
      "radiusChange": 0, "widthChange": 0, "apexType": "single"},
    {"kind": "straight", "widthM": 10, "lengthM": 300},
    {"kind": "corner", "widthM": 10, "direction": "left", "tightness": 0.5, "turnDeg": 180,
      "radiusChange": 0, "widthChange": 0, "apexType": "single"}]}}"#;
/// How close two points of the same road must be, metres.
const SAME_PLACE_M: f64 = 1e-6;

/// An editor holding the stadium.
fn stadium() -> Editor {
    let mut editor = Editor::default();
    editor.open(open_file(STADIUM).unwrap(), 0).unwrap();
    editor
}

/// A corner with the given direction and sliders.
fn corner(direction: TurnDirection, radius_change: f64, width_change: f64) -> CornerSpec {
    CornerSpec {
        width_m: 10.0,
        direction,
        tightness: 0.5,
        turn_deg: 90.0,
        radius_change,
        width_change,
        apex_type: crate::layout::ApexType::Multi,
    }
}

/// Distance between two plan points, metres.
fn apart(a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// Checks that `after` is the road `before` driven the other way: same length, and the
/// point `s` metres in is the point `s` metres from the other end (circuits keep their start).
fn assert_same_road(before: &Layout, after: &Layout) {
    assert!((before.length_m - after.length_m).abs() < SAME_PLACE_M);
    for k in 0..=10 {
        let s = before.length_m * f64::from(k) / 10.0;
        let back = if before.closed {
            (before.length_m - s).rem_euclid(before.length_m)
        } else {
            before.length_m - s
        };
        let gap = apart(before.point_at(s), after.point_at(back));
        assert!(gap < 1e-3, "{gap} m apart at {s} m");
    }
}

#[test]
fn straights_and_chicanes_read_the_same_both_ways() {
    let straight = ElementSpec::Straight(StraightSpec {
        width_m: 9.0,
        length_m: Some(80.0),
    });
    let chicane = ElementSpec::Chicane(ChicaneSpec {
        width_m: 9.0,
        length_m: None,
        direction: ChicaneDirection::LeftRight,
        restriction: 0.7,
    });
    assert_eq!(reversed_element(&straight), straight);
    assert_eq!(reversed_element(&chicane), chicane);
}

#[test]
fn a_corner_turns_the_other_way_with_its_sliders_mirrored() {
    let before = corner(TurnDirection::Left, 0.6, 0.5);
    let ElementSpec::Corner(after) = reversed_element(&ElementSpec::Corner(before.clone())) else {
        panic!("not a corner");
    };
    assert_eq!(after.direction, TurnDirection::Right);
    assert!((after.radius_change + 0.6).abs() < 1e-12);
    // It starts 15 % wider and narrows back to the old entry width.
    assert!((after.width_m - 11.5).abs() < 1e-9);
    let exit = exit_width_m(&ElementSpec::Corner(after.clone()));
    assert!((exit - 10.0).abs() < 1e-9, "{exit}");
    assert_eq!(after.apex_type, before.apex_type);
    // Twice is the corner it started as.
    let twice = reversed_element(&ElementSpec::Corner(after));
    let ElementSpec::Corner(twice) = twice else {
        panic!("not a corner");
    };
    assert_eq!(twice.direction, before.direction);
    assert!((twice.width_change - before.width_change).abs() < 1e-9);
    assert!((twice.width_m - before.width_m).abs() < 1e-9);
}

#[test]
fn a_corner_narrowing_past_the_slider_range_widens_as_far_as_it_can() {
    let ElementSpec::Corner(after) = reversed_element(&ElementSpec::Corner(corner(
        TurnDirection::Right,
        0.0,
        -1.0,
    ))) else {
        panic!("not a corner");
    };
    assert_eq!(after.direction, TurnDirection::Left);
    assert!((after.width_change - 1.0).abs() < 1e-12 && (after.width_m - 7.0).abs() < 1e-9);
}

#[test]
fn an_open_layout_keeps_its_road_and_starts_at_the_old_end() {
    let mut editor = Editor::default();
    editor.select(Some(0)).unwrap();
    let (before, ids) = (editor.layout().clone(), editor.document().ids().to_vec());
    editor.reverse_direction(0).unwrap();
    assert_same_road(&before, editor.layout());
    let reversed: Vec<String> = ids.into_iter().rev().collect();
    assert_eq!(editor.document().ids(), reversed.as_slice());
    // The selection follows its element, now last.
    assert_eq!(editor.selected(), Some(reversed.len() - 1));
    let (old_end, new_start) = (
        before.samples.last().unwrap().pose,
        editor.layout().samples[0].pose,
    );
    assert!((old_end.heading + PI - new_start.heading).abs() < 1e-9);
}

#[test]
fn a_rotated_circuit_keeps_its_road_and_its_start_point() {
    let mut editor = stadium();
    editor.rotate_to(0.7, 0).unwrap();
    let before = editor.layout().clone();
    editor.reverse_direction(0).unwrap();
    let after = editor.layout();
    assert!(after.closed);
    assert_same_road(&before, after);
    assert!(apart(before.point_at(0.0), after.point_at(0.0)) < SAME_PLACE_M);
}

#[test]
fn reversing_twice_and_undo_give_back_the_layout() {
    let mut editor = stadium();
    let before = editor.document().clone();
    editor.reverse_direction(0).unwrap();
    assert_ne!(editor.document().track().elements, before.track().elements);
    editor.reverse_direction(1).unwrap();
    assert_eq!(editor.document().track().elements, before.track().elements);
    assert_eq!(editor.document().ids(), before.ids());
    assert!(editor.undo() && editor.undo());
    assert_eq!(editor.document(), &before);
}

#[test]
fn the_start_line_keeps_its_place_on_the_start_straight() {
    let mut editor = stadium();
    editor.set_start_element(Some(0), 0).unwrap();
    editor.set_start_line(30.0, 0).unwrap();
    let id = editor.document().ids()[0].clone();
    editor.reverse_direction(0).unwrap();
    let doc = editor.document();
    let index = doc.start_element().expect("still chosen");
    assert_eq!(doc.ids()[index], id);
    assert!((doc.start_line_m().unwrap() - 270.0).abs() < 1e-6);
}

#[test]
fn the_start_line_keeps_its_place_on_a_run_of_straights() {
    let mut editor = stadium();
    // Make the first element and its neighbour one run of straights.
    editor.change_kind(1, ElementKind::Straight, 0).unwrap();
    editor.set_start_element(Some(1), 0).unwrap();
    editor.set_start_line(100.0, 0).unwrap();
    let (_, run_length) = editor.start_straight().expect("chosen");
    assert!(run_length > 300.0, "more than one element: {run_length}");
    editor.reverse_direction(0).unwrap();
    // 100 m from the run's start is now that far from its other end.
    let (_, reversed_length) = editor.start_straight().expect("still chosen");
    assert!((reversed_length - run_length).abs() < 1e-6);
    let line = editor.document().start_line_m().unwrap();
    assert!((line - (run_length - 100.0)).abs() < 1e-6, "{line}");
}

#[test]
fn an_element_remembers_its_other_kinds_mirrored() {
    let mut editor = stadium();
    editor.change_kind(1, ElementKind::Straight, 0).unwrap();
    editor.reverse_direction(0).unwrap();
    // The old element 1 is now element 2; as a corner it now turns right.
    editor.change_kind(2, ElementKind::Corner, 0).unwrap();
    let ElementSpec::Corner(c) = &editor.document().track().elements[2] else {
        panic!("not a corner");
    };
    assert_eq!(c.direction, TurnDirection::Right);
}

#[test]
fn a_layout_with_a_pit_lane_is_not_reversed() {
    let mut editor = stadium();
    editor.add_pit_lane(0, 0).unwrap();
    let before = editor.document().clone();
    assert_eq!(
        editor.reverse_direction(0),
        Err(EditError::BadField(PIT_LANE_REFUSAL.to_owned()))
    );
    assert_eq!(editor.document(), &before);
}
