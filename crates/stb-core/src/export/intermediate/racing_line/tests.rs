//! Tests for the racing line's g-loads.

use super::*;
use crate::export::intermediate::test_support::{open_road, rich};

/// The array at `key` of the document's racing line.
fn array<'a>(line: &'a Value, key: &str) -> &'a Vec<Value> {
    line[key].as_array().expect("an array")
}

#[test]
fn every_column_has_one_value_per_point() {
    let line = racing_line(&rich().detail.ai_line, &rich().detail.spec.ai).expect("a line");
    let count = usize::try_from(line["count"].as_u64().unwrap()).unwrap();
    assert!(line["closed"].as_bool().unwrap());
    for key in ["speedMs", "lateralG", "longitudinalG"] {
        assert_eq!(array(&line, key).len(), count, "{key}");
    }
    assert_eq!(array(&line, "positionsM").len(), count * 3);
    assert!(line["spacingM"].as_f64().unwrap() > 0.0);
}

#[test]
fn the_lap_corners_and_brakes() {
    let line = racing_line(&rich().detail.ai_line, &rich().detail.spec.ai).expect("a line");
    let max = |key: &str, sign: f64| {
        array(&line, key)
            .iter()
            .map(|v| v.as_f64().unwrap() * sign)
            .fold(f64::MIN, f64::max)
    };
    // Corners pull lateral g either way; braking is negative, driving away positive.
    assert!(max("lateralG", 1.0) > 0.3 && max("lateralG", -1.0) > 0.3);
    assert!(max("longitudinalG", -1.0) > 0.3, "braking");
    assert!(max("longitudinalG", 1.0) > 0.0, "accelerating");
}

#[test]
fn a_point_to_point_road_is_open() {
    let line =
        racing_line(&open_road().detail.ai_line, &open_road().detail.spec.ai).expect("a line");
    assert!(!line["closed"].as_bool().unwrap());
}

#[test]
fn values_are_rounded_to_a_thousandth() {
    let line = racing_line(&rich().detail.ai_line, &rich().detail.spec.ai).expect("a line");
    for v in array(&line, "lateralG") {
        let x = v.as_f64().unwrap();
        assert!((x * 1000.0 - (x * 1000.0).round()).abs() < 1e-6);
    }
}
