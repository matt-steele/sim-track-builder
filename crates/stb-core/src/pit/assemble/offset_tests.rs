//! Unit tests for a road's offset where it meets the pit area (T-135).
use super::*;
use crate::pit::test_support::{STRAIGHT_M, ids, stadium};
use crate::pit::{PitSample, Side};

/// The default pit lane beside the stadium's first straight, on the inside (left).
fn lane() -> PitLaneSpec {
    PitLaneSpec::beside("e1", STRAIGHT_M, Side::Left)
}

/// `spec` built on the stadium.
fn built(spec: &PitLaneSpec) -> PitShape {
    build_pit(spec, &ids(), &stadium()).unwrap()
}

/// The lateral position of a sample's left and right edges, metres (plan y on a straight along +x).
fn edges(sample: &PitSample) -> (f64, f64) {
    (
        sample.pose.y + sample.half_width,
        sample.pose.y - sample.half_width,
    )
}

#[test]
fn an_offset_road_keeps_one_edge_on_the_pit_areas_edge_while_it_widens() {
    // A 6 m road into a 10 m area, offset right by the difference of the half widths so
    // its right edge lines up with the area's right edge.
    let mut spec = lane();
    spec.entry.width_m = 6.0;
    spec.entry.flare_m = 0.0;
    spec.entry.area_taper_m = 4.0;
    spec.entry.area_offset_m = -2.0;
    let shape = built(&spec);
    let area = spec.elements[0].spec.width_m() / 2.0;
    let area_centre_y = built(&lane()).sample_at(built(&lane()).body_start_s).pose.y;
    let right_edge = area_centre_y - area;
    // Across the area taper, the right edge stays on the area's right edge.
    let start = shape.body_start_s - spec.entry.area_taper_m;
    for k in 0..=4 {
        let s = start + f64::from(k);
        let (_, right) = edges(&shape.sample_at(s));
        assert!(
            (right - right_edge).abs() < 0.3,
            "s={s}: {right} vs {right_edge}"
        );
    }
    // At the body the road is the area's width and centred on it, as with no offset.
    let at_body = shape.sample_at(shape.body_start_s);
    assert!((at_body.pose.y - area_centre_y).abs() < 0.05);
}

#[test]
fn an_offset_exit_road_starts_centred_and_slides_to_its_side() {
    let mut spec = lane();
    spec.exit.width_m = 6.0;
    spec.exit.flare_m = 0.0;
    spec.exit.area_taper_m = 4.0;
    spec.exit.area_offset_m = 2.0;
    let shape = built(&spec);
    let base = built(&lane());
    // At the body's end it is centred; past the taper its left edge is on the area's left edge.
    let end = shape.body_end_s;
    assert!((shape.sample_at(end).pose.y - base.sample_at(base.body_end_s).pose.y).abs() < 0.05);
    let (left, _) = edges(&shape.sample_at(end + 4.0));
    let area_left = base.sample_at(base.body_end_s).pose.y + 5.0;
    assert!((left - area_left).abs() < 0.3, "{left} vs {area_left}");
}

#[test]
fn a_zero_offset_builds_exactly_as_before() {
    let a = built(&lane());
    let mut spec = lane();
    spec.entry.area_offset_m = 0.0;
    assert_eq!(built(&spec), a);
}
