//! Unit tests for the parent module.
use super::*;
use crate::editor::{Document, FileMeta};
use crate::layout::Station;
use crate::line::LinePoint;
use crate::pit::test_support::{ids, stadium_spec};

/// An editor holding the stadium circuit with a 6 m point half way along e1 and a 0 m one on e3.
fn hill() -> Editor {
    let mut editor = Editor::default();
    editor
        .open(
            Document::from_track(stadium_spec(), ids(), FileMeta::default()),
            0,
        )
        .unwrap();
    editor
        .add_elevation_point(Station::new("e1", 0.5), 6.0, 0)
        .unwrap();
    editor
        .add_elevation_point(Station::new("e3", 0.5), 0.0, 0)
        .unwrap();
    editor
}

/// A line point at `s` metres along, on track distance `track_s`, at `offset_m`.
fn sample(s: f64, track_s: f64, offset_m: f64) -> LinePoint {
    LinePoint {
        x: 0.0,
        y: 0.0,
        s,
        track_s,
        offset_m,
        heading: 0.0,
        curvature: 0.0,
    }
}

/// A line of the given points, `length_m` long.
fn line_of(points: Vec<LinePoint>, length_m: f64) -> RacingLine {
    RacingLine {
        points,
        length_m,
        handles: Vec::new(),
    }
}

#[test]
fn point_on_blends_between_samples() {
    // Half way between two samples gives the average track distance and offset.
    let line = line_of(vec![sample(0.0, 0.0, 1.0), sample(10.0, 10.0, 3.0)], 10.0);
    let (track_s, offset) = point_on(&line, 5.0, false, 100.0).unwrap();
    assert!((track_s - 5.0).abs() < 1e-9 && (offset - 2.0).abs() < 1e-9);
}

#[test]
fn point_on_holds_the_ends_of_an_open_line_and_wraps_a_circuit() {
    let line = line_of(vec![sample(0.0, 0.0, 0.0), sample(10.0, 10.0, 2.0)], 10.0);
    // An open line holds its ends.
    assert!((point_on(&line, -5.0, false, 100.0).unwrap().1).abs() < 1e-9);
    assert!((point_on(&line, 50.0, false, 100.0).unwrap().0 - 10.0).abs() < 1e-9);
    // A circuit wraps: 12 m round a 10 m line is 2 m along.
    assert!((point_on(&line, 12.0, true, 100.0).unwrap().0 - 2.0).abs() < 1e-9);
}

#[test]
fn point_on_an_empty_line_is_none() {
    assert!(point_on(&line_of(Vec::new(), 0.0), 1.0, true, 100.0).is_none());
}

#[test]
fn blend_distance_crosses_the_start_line_the_short_way() {
    // 98 m to 2 m on a 100 m lap is a 4 m step through the start line.
    let (a, b) = (sample(0.0, 98.0, 0.0), sample(4.0, 2.0, 0.0));
    assert!((blend_distance(&a, &b, 0.5, true, 100.0) - 0.0).abs() < 1e-9);
    assert!((blend_distance(&a, &b, 0.25, true, 100.0) - 99.0).abs() < 1e-9);
    // An open line has no start line to cross.
    assert!((blend_distance(&a, &b, 0.5, false, 100.0) - 50.0).abs() < 1e-9);
}

#[test]
fn a_laps_pose_is_continuous_and_wraps_at_the_line_length() {
    // The pose at the end of the line meets the pose at its start.
    let editor = hill();
    let length = editor.drive_length();
    assert!(length > 100.0);
    let start = editor.drive_pose(0.0, DRIVER_EYE_HEIGHT_M).unwrap();
    let wrapped = editor.drive_pose(length, DRIVER_EYE_HEIGHT_M).unwrap();
    assert!((start.eye - wrapped.eye).length() < 0.5);
    // Walking 1 m at a time never jumps the eye by more than the step plus a little.
    let mut previous = start.eye;
    let mut s = 1.0;
    while s < length {
        let pose = editor.drive_pose(s, DRIVER_EYE_HEIGHT_M).unwrap();
        assert!((pose.eye - previous).length() < 2.0, "jump at {s}");
        assert!((pose.forward.length() - 1.0).abs() < 1e-9);
        previous = pose.eye;
        s += 1.0;
    }
}

#[test]
fn the_eyes_sit_the_given_height_above_the_road() {
    // Raising the eye height by 1 m raises the eye 1 m along the road's up.
    let editor = hill();
    let low = editor.drive_pose(40.0, 1.0).unwrap();
    let high = editor.drive_pose(40.0, 2.0).unwrap();
    assert!(((high.eye - low.eye).length() - 1.0).abs() < 1e-9);
    assert!((low.up.length() - 1.0).abs() < 1e-9);
    assert!(low.up.y > 0.9, "a gentle road keeps up nearly vertical");
}

#[test]
fn the_pose_climbs_with_the_road() {
    // The road rises towards the 6 m point on e1, so some stretch of the line looks uphill.
    let editor = hill();
    let length = editor.drive_length();
    let steepest = (0..400)
        .map(|i| {
            editor
                .drive_pose(length * f64::from(i) / 400.0, 1.0)
                .unwrap()
                .forward
                .y
        })
        .fold(f64::MIN, f64::max);
    assert!(steepest > 0.005, "no climb found: {steepest}");
}

#[test]
fn the_line_length_is_the_racing_lines() {
    let editor = hill();
    assert_eq!(editor.drive_length(), editor.racing_line().length_m);
}
