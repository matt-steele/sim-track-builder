//! Unit tests for the pit lane's paint geometry.
use super::*;
use crate::pit::markings::LIMIT_LINE_LENGTH_M;
use crate::pit::test_support::{ROAD_WIDTH_M, STRAIGHT_M, ids, stadium};
use crate::pit::{PIT_LIFT_M, Side, build_pit, pit_lane_scene};

/// Flat ground at sea level.
fn flat(_x: f64, _y: f64) -> f64 {
    0.0
}

/// The default pit lane beside the stadium's first straight, with `edit` applied.
fn paint_of(edit: impl FnOnce(&mut PitLaneSpec)) -> (PitLaneSpec, PitPaint) {
    let mut spec = PitLaneSpec::beside("e1", STRAIGHT_M, Side::Left);
    edit(&mut spec);
    let shape = build_pit(&spec, &ids(), &stadium()).unwrap();
    let scene = pit_lane_scene(&spec, &shape, &flat).unwrap();
    (spec, scene.paint)
}

/// The two white lines across the lane at the ends of the speed limit zone.
const LIMIT_LINES: usize = 2;

/// The plan y (north) of a quad's first corner; the stadium's straight runs along +x.
fn y_of(quad: &PaintQuad) -> f64 {
    -quad[0].z
}

#[test]
fn a_new_lane_paints_a_yellow_hot_lane_line_and_white_for_the_rest() {
    let (spec, paint) = paint_of(|_| {});
    // One yellow quad per pair of body rows; white has the secondary line and four per box.
    assert!(paint.yellow.len() > 100);
    assert_eq!(
        paint.white.len(),
        paint.yellow.len() + 4 * spec.boxes.count.min(paint.white.len()) + LIMIT_LINES
    );
    assert!(!paint.is_empty());
    assert_eq!(paint.of(Paint::Yellow).len(), paint.yellow.len());
    assert_eq!(paint.of(Paint::White).len(), paint.white.len());
}

#[test]
fn markings_off_paint_nothing() {
    let (_, paint) = paint_of(|s| s.markings.line_width_m = 0.0);
    assert!(paint.is_empty());
}

#[test]
fn the_hot_lane_line_lies_that_far_from_the_track_side_edge() {
    // The lane is on the track's left with garages on its left, so its track side is its
    // right: a 4 m hot lane in a 10 m lane puts the line 1 m right of the lane's centre.
    let (spec, paint) = paint_of(|_| {});
    let centre_y = ROAD_WIDTH_M / 2.0 + spec.anchor.gap_m + 5.0;
    let line = paint.yellow[paint.yellow.len() / 2];
    assert!(
        (y_of(&line) - (centre_y - 1.0 + 0.075)).abs() < 0.01,
        "{}",
        y_of(&line)
    );
    // It is a stripe 15 cm wide, lifted just above the lane's surface.
    assert!((line[0].z - line[1].z).abs() - 0.15 < 1e-9);
    assert!((line[0].y - (PIT_LIFT_M + PAINT_LIFT_M)).abs() < 1e-9);
}

#[test]
fn garages_on_the_other_side_swap_the_lines_across_the_lane() {
    let (_, left) = paint_of(|_| {});
    let (_, right) = paint_of(|s| s.boxes.side = Side::Right);
    let (a, b) = (left.yellow[10], right.yellow[10]);
    // Mirrored about the lane's centre line.
    let centre = ROAD_WIDTH_M / 2.0 + 12.0 + 5.0;
    assert!(((y_of(&a) - centre) + (y_of(&b) - centre)).abs() < 0.2);
}

#[test]
fn zero_lane_widths_leave_those_lines_out() {
    let (_, no_hot) = paint_of(|s| s.markings.hot_lane_m = 0.0);
    assert!(no_hot.yellow.is_empty() && !no_hot.white.is_empty());
    let (spec, no_second) = paint_of(|s| s.markings.secondary_lane_m = 0.0);
    // Only the boxes' outlines remain white.
    assert_eq!(
        no_second.white.len(),
        4 * spec.boxes.count.min(no_second.white.len() / 4) + LIMIT_LINES
    );
}

#[test]
fn a_line_that_would_leave_the_lane_is_not_painted() {
    let (_, paint) = paint_of(|s| {
        s.markings.hot_lane_m = 30.0;
        s.markings.secondary_lane_m = 30.0;
    });
    assert!(paint.yellow.is_empty());
    assert!(paint.white.iter().all(|q| q.len() == 4));
    // The boxes' outlines are still there: 4 stripes each.
    assert!(paint.white.len() > LIMIT_LINES && (paint.white.len() - LIMIT_LINES).is_multiple_of(4));
}

#[test]
fn box_outlines_have_four_stripes_round_the_cars_spot() {
    let (spec, paint) = paint_of(|s| {
        s.markings.hot_lane_m = 0.0;
        s.markings.secondary_lane_m = 0.0;
    });
    assert_eq!((paint.white.len() - LIMIT_LINES) % 4, 0);
    assert!((paint.white.len() - LIMIT_LINES) / 4 >= 1);
    // The first box's stripes lie within its length and width of its spot, which is on
    // the garage (left) side: 0.5 of the 5 m half width.
    let shape = build_pit(&spec, &ids(), &stadium()).unwrap();
    let first = shape.boxes[0];
    let spot_y = first.pose.y;
    let (half_l, half_w) = (
        spec.markings.box_length_m / 2.0,
        spec.markings.box_width_m / 2.0,
    );
    for quad in &paint.white[..4] {
        for p in quad {
            assert!((p.x - first.pose.x).abs() <= half_l + 0.2, "{p:?}");
            assert!((-p.z - spot_y).abs() <= half_w + 0.2, "{p:?}");
        }
    }
}

#[test]
fn box_outlines_are_left_out_without_a_box_size() {
    let (_, paint) = paint_of(|s| {
        s.markings.hot_lane_m = 0.0;
        s.markings.secondary_lane_m = 0.0;
        s.markings.box_width_m = 0.0;
    });
    // Only the two speed limit lines remain.
    assert_eq!(paint.white.len(), LIMIT_LINES);
}

#[test]
fn a_white_line_crosses_the_lane_at_each_end_of_the_speed_limit_zone() {
    let (_, paint) = paint_of(|_| {});
    let lines = &paint.white[paint.white.len() - LIMIT_LINES..];
    for line in lines {
        // It spans the lane edge to edge and is the set length along it.
        let across = (line[0] - line[1]).length();
        assert!((across - 10.0).abs() < 0.5, "{across}");
        let along = (line[1].x - line[2].x).abs();
        assert!((along - LIMIT_LINE_LENGTH_M).abs() < 0.05, "{along}");
    }
    assert!(lines[0][0].x < lines[1][0].x);
}

#[test]
fn no_markings_paint_no_speed_limit_lines() {
    let (_, paint) = paint_of(|s| s.markings.line_width_m = 0.0);
    assert!(paint.white.is_empty());
}

#[test]
fn colours_are_named_in_lower_case() {
    assert_eq!(Paint::ALL.map(Paint::name), ["yellow", "white"]);
}
