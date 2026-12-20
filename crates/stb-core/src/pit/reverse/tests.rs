//! Unit tests for reversing a pit lane.

use super::*;
use crate::pit::PitBoxes;
use crate::pit::test_support::{STRAIGHT_M, ids, stadium};

/// The default lane beside the stadium's first straight, on the inside (left).
fn lane() -> PitLaneSpec {
    PitLaneSpec::beside("e1", STRAIGHT_M, Side::Left)
}

/// A blend point.
fn point(id: &str, along: f64, offset_m: f64) -> BlendPoint {
    BlendPoint {
        id: id.to_owned(),
        along,
        offset_m,
    }
}

#[test]
fn a_track_point_counts_from_the_other_end_on_the_other_side() {
    let at = TrackPoint {
        station: Station::new("e1", 0.25),
        side: Side::Left,
    };
    let back = reversed_point(&at);
    assert_eq!(back.station, Station::new("e1", 0.75));
    assert_eq!(back.side, Side::Right);
    assert_eq!(reversed_point(&back), at);
}

#[test]
fn a_merge_is_read_from_its_other_end() {
    let mut merge = lane().entry;
    merge.area_offset_m = 1.5;
    merge.points = vec![point("n1", 0.25, 2.0)];
    let back = reversed_merge(&merge);
    assert_eq!(back.points, vec![point("n1", 0.75, -2.0)]);
    assert!((back.area_offset_m + 1.5).abs() < f64::EPSILON);
    // Its widths and angles are the same road.
    assert_eq!(
        (back.width_m, back.taper_m, back.leave_deg),
        (merge.width_m, merge.taper_m, merge.leave_deg)
    );
    assert_eq!(reversed_merge(&back), merge);
}

#[test]
fn the_speed_limit_zone_swaps_its_ends() {
    let limiter = Limiter {
        speed_kmh: 80.0,
        start_m: -20.0,
        end_m: 35.0,
    };
    let back = reversed_limiter(&limiter);
    assert_eq!((back.start_m, back.end_m), (-35.0, 20.0));
    assert_eq!(reversed_limiter(&back), limiter);
}

#[test]
fn boxes_are_counted_from_the_other_end() {
    let spec = lane();
    let shape = build_pit(&spec, &ids(), &stadium()).unwrap();
    let back = reversed_boxes(&spec.boxes, &shape);
    assert_eq!(back.side, Side::Right);
    assert_eq!(back.count, shape.boxes.len());
    // P1 sat nearest the old exit, so its row is where the new first box row starts, and
    // the old last number's row is where the new rows end.
    let rel = |s: f64| s - shape.body_start_s;
    let body = shape.body_end_s - shape.body_start_s;
    let (first, last) = (rel(shape.boxes[0].s), rel(shape.boxes[back.count - 1].s));
    assert!((back.first_m - (body - first)).abs() < 1e-9);
    let new_last = back.first_m + (back.count - 1) as f64 * back.spacing_m;
    assert!((new_last - (body - last)).abs() < 1e-9);
}

#[test]
fn a_lane_with_no_box_that_fits_keeps_its_settings() {
    let mut spec = lane();
    spec.boxes.first_m = 5000.0;
    let shape = build_pit(&spec, &ids(), &stadium()).unwrap();
    assert!(shape.boxes.is_empty());
    let back = reversed_boxes(&spec.boxes, &shape);
    assert_eq!(
        back,
        PitBoxes {
            side: Side::Right,
            ..spec.boxes
        }
    );
}

#[test]
fn the_anchor_is_where_the_body_used_to_end() {
    let spec = lane();
    let back = reversed_pit(&spec, &ids(), &stadium()).unwrap();
    // The body ran from 40 % to 90 % of the straight; driven backwards it starts at 90 %,
    // which counted from the other end is 10 %, on the other side, the same gap out.
    assert_eq!(back.anchor.at.side, Side::Right);
    let old = spec.anchor.at.station.fraction;
    assert!((back.anchor.at.station.fraction - (1.0 - (old + 0.5))).abs() < 0.01);
    assert!((back.anchor.gap_m - spec.anchor.gap_m).abs() < 0.05);
    assert!(back.anchor.heading_deg.abs() < 0.5);
}

#[test]
fn the_body_runs_the_other_way_round() {
    let mut spec = lane();
    spec.elements.push(PitElement {
        id: "p2".to_owned(),
        spec: spec.elements[0].spec.clone(),
    });
    let back = reversed_pit(&spec, &ids(), &stadium()).unwrap();
    let order: Vec<&str> = back.elements.iter().map(|e| e.id.as_str()).collect();
    assert_eq!(order, ["p2", "p1"]);
}

#[test]
fn a_lane_on_a_missing_element_cannot_be_reversed() {
    let spec = lane();
    let few = vec!["e9".to_owned()];
    let err = reversed_pit(&spec, &few, &stadium()).unwrap_err();
    assert!(matches!(err, PitReverseError::Shape(_)), "{err:?}");
    assert!(err.to_string().contains("missing element"));
}

#[test]
fn a_body_that_ends_too_far_from_the_track_names_the_limit_it_breaks() {
    let mut spec = lane();
    // Starts 480 m out on the far side and angles away: its far end is past the 500 m limit.
    spec.anchor.at.side = Side::Right;
    spec.anchor.gap_m = 480.0;
    spec.anchor.heading_deg = -20.0;
    spec.elements[0].spec = crate::layout::ElementSpec::Straight(crate::layout::StraightSpec {
        width_m: 12.0,
        length_m: Some(300.0),
    });
    let err = reversed_pit(&spec, &ids(), &stadium()).unwrap_err();
    assert!(matches!(err, PitReverseError::Limit(_)), "{err:?}");
    assert!(err.to_string().contains("reversed pit lane"));
}

#[test]
fn the_no_station_message_says_what_is_wrong() {
    let text = PitReverseError::NoStation.to_string();
    assert!(text.contains("beside the track"));
}

#[test]
fn two_columns_keep_their_rows_and_swap_sides_in_reverse() {
    let mut spec = lane();
    spec.boxes.columns = 2;
    spec.boxes.count = 6;
    let shape = build_pit(&spec, &ids(), &stadium()).unwrap();
    let back = reversed_boxes(&spec.boxes, &shape);
    // The column count carries over and P1's column is now on the other side.
    assert_eq!(back.columns, 2);
    assert_eq!(back.side, spec.boxes.side.opposite());
    // The three rows span the same stretch of body from the other end.
    let body = shape.body_end_s - shape.body_start_s;
    let last_row = shape.boxes[5].s - shape.body_start_s;
    let new_end = back.first_m + 2.0 * back.spacing_m;
    assert!((new_end - (body - last_row)).abs() < 1e-9);
}
