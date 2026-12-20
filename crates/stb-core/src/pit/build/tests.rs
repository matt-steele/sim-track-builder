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
fn flared_half_opens_from_the_tip_to_full_width() {
    let tip = MOUTH_TIP_HALF_M;
    assert!((flared_half(0.0, 10.0, 5.0) - tip).abs() < 1e-12);
    assert!((flared_half(10.0, 10.0, 5.0) - 5.0).abs() < 1e-12);
    assert!((flared_half(99.0, 10.0, 5.0) - 5.0).abs() < 1e-12);
    // Halfway along, the smooth ease is exactly halfway between.
    assert!((flared_half(5.0, 10.0, 5.0) - f64::midpoint(tip, 5.0)).abs() < 1e-12);
    // No flare means full width at once; a lane narrower than the tip keeps its width.
    assert_eq!(flared_half(0.0, 0.0, 5.0), 5.0);
    assert_eq!(flared_half(0.0, 10.0, 0.05), 0.05);
}

#[test]
fn flared_tapers_keep_the_near_edge_on_the_track_edge() {
    // The stadium's road is 12 m wide, so its left edge is at y = 6.
    let points = flared_taper(&stadium(), (10.0, 30.0), Side::Left, 5.0, 10.0);
    assert_eq!(points.len(), 21);
    for ((_, y), half) in points.iter().map(|(p, h)| (*p, *h)) {
        assert!((y - half - 6.0).abs() < 1e-6, "near edge at {}", y - half);
    }
    // Pointed at the merge, full width from the end of the flare on.
    assert!((points[0].1 - MOUTH_TIP_HALF_M).abs() < 1e-9);
    assert!((points[10].1 - 5.0).abs() < 1e-9);
    assert!((points[20].1 - 5.0).abs() < 1e-9);
}

#[test]
fn a_flare_longer_than_its_taper_is_still_opening_at_the_taper_end() {
    // A 50 m flare on a 4 m taper ends part open; the blend after it finishes the flare.
    let points = flared_taper(&stadium(), (10.0, 14.0), Side::Left, 5.0, 50.0);
    let end = points[points.len() - 1].1;
    assert!(end > MOUTH_TIP_HALF_M && end < 5.0);
    // A zero-length taper is one step with both ends at the merge.
    assert_eq!(
        flared_taper(&stadium(), (5.0, 5.0), Side::Left, 5.0, 10.0).len(),
        2
    );
}

#[test]
fn flared_tapers_run_backwards_for_an_exit() {
    let points = flared_taper(&stadium(), (30.0, 10.0), Side::Left, 5.0, 10.0);
    assert!(points[0].0.0 > points[20].0.0);
    assert!((points[0].1 - MOUTH_TIP_HALF_M).abs() < 1e-9);
}

#[test]
fn push_flared_gives_each_point_its_own_width() {
    let mut out = Vec::new();
    push_flared(
        &mut out,
        &[((0.0, 0.0), 1.0), ((1.0, 0.0), 2.0)],
        PitPart::Entry,
    );
    let halves: Vec<f64> = out.iter().map(|r| r.half_width).collect();
    assert_eq!(halves, [1.0, 2.0]);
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
    push_eased(
        &mut out,
        &points,
        (3.0, 5.0),
        (EaseOn::Last(4.0), PitPart::Entry),
    );
    let halves: Vec<f64> = out.iter().map(|r| r.half_width).collect();
    assert_eq!((halves[0], halves[3]), (3.0, 5.0));
    // Halfway along (2 m of 4) the smooth ease is exactly halfway between.
    assert!((halves[2] - 4.0).abs() < 1e-12);
    assert!(halves.windows(2).all(|w| w[1] >= w[0]));
    // A blend with no length takes the far width at once.
    let mut single = Vec::new();
    push_eased(
        &mut single,
        &[(0.0, 0.0)],
        (3.0, 5.0),
        (EaseOn::First(0.0), PitPart::Exit),
    );
    assert_eq!(single[0].half_width, 5.0);
}

#[test]
fn ease_window_clamps_to_the_blend() {
    assert_eq!(EaseOn::Last(3.0).window(10.0), (7.0, 10.0));
    assert_eq!(EaseOn::First(3.0).window(10.0), (0.0, 3.0));
    // A stretch longer than the blend covers all of it.
    assert_eq!(EaseOn::Last(30.0).window(10.0), (0.0, 10.0));
    assert_eq!(EaseOn::First(30.0).window(10.0), (0.0, 10.0));
}

#[test]
fn an_entry_road_keeps_its_width_until_the_pit_area_taper() {
    let mut out = Vec::new();
    let points: Vec<PlanPoint> = (0..=10).map(|i| (f64::from(i), 0.0)).collect();
    push_eased(
        &mut out,
        &points,
        (3.0, 5.0),
        (EaseOn::Last(4.0), PitPart::Entry),
    );
    let halves: Vec<f64> = out.iter().map(|r| r.half_width).collect();
    // Static for the first 6 m, full width at the end, and no jump in between.
    assert!(halves[..=6].iter().all(|h| (h - 3.0).abs() < 1e-12));
    assert!((halves[10] - 5.0).abs() < 1e-12);
    assert!(halves.windows(2).all(|w| w[1] >= w[0] && w[1] - w[0] < 1.0));
}

#[test]
fn an_exit_road_eases_straight_away_then_stays_static() {
    let mut out = Vec::new();
    let points: Vec<PlanPoint> = (0..=10).map(|i| (f64::from(i), 0.0)).collect();
    push_eased(
        &mut out,
        &points,
        (5.0, 3.0),
        (EaseOn::First(4.0), PitPart::Exit),
    );
    let halves: Vec<f64> = out.iter().map(|r| r.half_width).collect();
    assert!((halves[0] - 5.0).abs() < 1e-12);
    assert!(halves[4..].iter().all(|h| (h - 3.0).abs() < 1e-12));
}

#[test]
fn a_zero_length_taper_is_a_step_at_the_end() {
    let mut out = Vec::new();
    let points: Vec<PlanPoint> = (0..=3).map(|i| (f64::from(i), 0.0)).collect();
    push_eased(
        &mut out,
        &points,
        (3.0, 5.0),
        (EaseOn::Last(0.0), PitPart::Entry),
    );
    let halves: Vec<f64> = out.iter().map(|r| r.half_width).collect();
    assert_eq!(halves, vec![3.0, 3.0, 3.0, 5.0]);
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

#[test]
fn a_merge_tip_is_pointed_only_when_it_flares() {
    let mut merge = crate::pit::PitLaneSpec::beside("e1", 100.0, Side::Left).entry;
    merge.width_m = 8.0;
    merge.flare_m = 10.0;
    assert_eq!(merge_tip_half_m(&merge), MOUTH_TIP_HALF_M);
    merge.flare_m = 0.0;
    assert_eq!(merge_tip_half_m(&merge), 4.0);
}

#[test]
fn settled_into_area_slides_the_road_back_to_the_centre_over_the_ease() {
    // A straight blend along +x that meets the area 2 m to the left (+y) of its centre.
    let points: Vec<PlanPoint> = (0..=10).map(|i| (f64::from(i), 2.0)).collect();
    let entry = settled_into_area(&points, 2.0, EaseOn::Last(4.0));
    // Before the ease the road keeps its offset; at the end it is back on the centre.
    assert!((entry[0].1 - 2.0).abs() < 1e-12);
    assert!((entry[6].1 - 2.0).abs() < 1e-12);
    assert!(entry[10].1.abs() < 1e-12);
    // It moves monotonically across the ease.
    assert!(entry[6..].windows(2).all(|w| w[1].1 <= w[0].1));
    // An exit blend starts 2 m left of the centre; it is on the centre where the road leaves
    // the area and has slid out to the offset by the end of the ease.
    let exit = settled_into_area(&points, 2.0, EaseOn::First(4.0));
    assert!(exit[0].1.abs() < 1e-12);
    assert!((exit[4].1 - 2.0).abs() < 1e-12);
    assert!((exit[10].1 - 2.0).abs() < 1e-12);
}

#[test]
fn settled_into_area_with_no_offset_or_one_point_changes_nothing() {
    let points: Vec<PlanPoint> = (0..=5).map(|i| (f64::from(i), 1.0)).collect();
    assert_eq!(settled_into_area(&points, 0.0, EaseOn::Last(3.0)), points);
    assert_eq!(
        settled_into_area(&points[..1], 2.0, EaseOn::Last(3.0)),
        points[..1].to_vec()
    );
    // A zero-length ease is a step at the end of the blend.
    let step = settled_into_area(&points, 1.0, EaseOn::Last(0.0));
    assert!((step[4].1 - 1.0).abs() < 1e-12 && (step[5].1 - 0.0).abs() < 1e-12);
}

#[test]
fn boxes_sit_one_row_spacing_apart_in_the_first_column() {
    let mut spec = PitLaneSpec::beside("e1", STRAIGHT_M, Side::Left);
    spec.boxes.count = 3;
    spec.boxes.spacing_m = 12.0;
    let shape = crate::pit::build_pit(&spec, &ids(), &stadium()).unwrap();
    let boxes = place_boxes(&spec, &shape);
    assert_eq!(boxes.len(), 3);
    // Front to front: neighbouring rows are the row spacing apart along the lane, and the
    // numbers run back from the exit, so each box is one spacing before the one ahead of it.
    for pair in boxes.windows(2) {
        assert!((pair[0].s - pair[1].s - 12.0).abs() < 1e-9);
    }
    // Every box sits at the first column's share of the half width, whatever its size.
    let at = shape.sample_at(boxes[0].s);
    let (cx, cy) = (at.pose.x, at.pose.y);
    let across = (boxes[0].pose.x - cx).hypot(boxes[0].pose.y - cy);
    assert!((across - at.half_width * crate::pit::column_share(0)).abs() < 1e-6);
}
