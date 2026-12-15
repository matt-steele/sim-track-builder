use super::*;
use crate::pit::test_support::{STRAIGHT_M, ids, stadium};

/// A raw point at `(x, 0)`.
fn raw(x: f64, part: PitPart) -> Raw {
    Raw {
        at: (x, 0.0),
        half_width: 5.0,
        part,
    }
}

#[test]
fn wrap_angle_folds_into_a_half_turn() {
    assert!((wrap_angle(3.0 * PI) - -PI).abs() < 1e-12);
    assert!((wrap_angle(-0.5) + 0.5).abs() < 1e-12);
}

#[test]
fn tapers_follow_the_track_edge() {
    let points = taper(&stadium(), 10.0, 20.0, Side::Left, 0.0);
    assert_eq!(points.len(), 11);
    assert!(points.iter().all(|p| (p.1 - 6.0).abs() < 1e-6));
    assert_eq!(taper(&stadium(), 5.0, 5.0, Side::Left, 0.0).len(), 2);
}

#[test]
fn push_skips_a_repeated_join() {
    let mut out = Vec::new();
    push(&mut out, &[(0.0, 0.0), (1.0, 0.0)], 5.0, PitPart::Entry);
    push(&mut out, &[(1.0, 0.0), (2.0, 0.0)], 4.0, PitPart::Body);
    assert_eq!(out.len(), 3);
    // The shared point joins the body; a later part does not take it back.
    assert_eq!((out[1].part, out[1].half_width), (PitPart::Body, 4.0));
    push(&mut out, &[(2.0, 0.0), (3.0, 0.0)], 4.0, PitPart::Exit);
    assert_eq!((out[2].part, out[3].part), (PitPart::Body, PitPart::Exit));
}

#[test]
fn push_eased_eases_the_width_by_distance() {
    let mut out = Vec::new();
    let points = [(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (4.0, 0.0)];
    push_eased(&mut out, &points, (3.0, 5.0), PitPart::Entry);
    let halves: Vec<f64> = out.iter().map(|r| r.half_width).collect();
    assert_eq!((halves[0], halves[3]), (3.0, 5.0));
    // Halfway along (2 m of 4) the smooth ease is exactly halfway between.
    assert!((halves[2] - 4.0).abs() < 1e-12);
    assert!(halves.windows(2).all(|w| w[1] >= w[0]));
    // A blend with no length takes the far width at once.
    let mut single = Vec::new();
    push_eased(&mut single, &[(0.0, 0.0)], (3.0, 5.0), PitPart::Exit);
    assert_eq!(single[0].half_width, 5.0);
}

#[test]
fn resample_spaces_points_a_step_apart() {
    let points = [
        raw(0.0, PitPart::Entry),
        raw(2.5, PitPart::Body),
        raw(2.5, PitPart::Body),
        raw(4.0, PitPart::Exit),
    ];
    assert_eq!(running(&points), vec![0.0, 2.5, 2.5, 4.0]);
    let samples = resample(&points);
    assert_eq!(samples.len(), 5);
    assert_eq!(samples[4].pose.x, 4.0);
    assert_eq!(samples[4].part, PitPart::Exit);
    assert!(samples.iter().all(|p| p.pose.heading == 0.0));
}

#[test]
fn the_body_starts_beside_its_anchor() {
    let spec = PitLaneSpec::beside("e1", STRAIGHT_M, Side::Right);
    let body = build_body(&spec, &ids(), &stadium()).unwrap();
    let start = body.samples[0].pose;
    assert!((start.x - 0.25 * STRAIGHT_M).abs() < 1e-6);
    assert!((start.y + 6.0 + spec.anchor.gap_m + 5.0).abs() < 1e-6);
    let mut turned = spec;
    turned.anchor.heading_deg = 10.0;
    let body = build_body(&turned, &ids(), &stadium()).unwrap();
    assert!((body.samples[0].pose.heading - 10f64.to_radians()).abs() < 1e-9);
}

#[test]
fn no_box_fits_when_the_first_is_past_the_body() {
    let mut spec = PitLaneSpec::beside("e1", STRAIGHT_M, Side::Left);
    spec.boxes.first_m = 1000.0;
    let shape = crate::pit::build_pit(&spec, &ids(), &stadium()).unwrap();
    assert!(place_boxes(&spec, &shape).is_empty());
}
