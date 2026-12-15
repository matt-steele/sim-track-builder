use super::*;
use crate::pit::test_support::{ROAD_WIDTH_M, STRAIGHT_M, ids, stadium};
use crate::pit::{MOUTH_TIP_HALF_M, PIT_STEP_M, PitSample, Side};

/// Half the stadium road's width, metres.
const ROAD_HALF_M: f64 = ROAD_WIDTH_M / 2.0;
/// The main track is read between its samples, so places on it are this close, metres.
const EDGE_TOLERANCE_M: f64 = 0.05;

/// The default pit lane beside the stadium's first straight, on the inside (left).
fn lane() -> PitLaneSpec {
    PitLaneSpec::beside("e1", STRAIGHT_M, Side::Left)
}

/// `spec` built on the stadium.
fn built(spec: &PitLaneSpec) -> PitShape {
    build_pit(spec, &ids(), &stadium()).unwrap()
}

#[test]
fn the_default_lane_runs_from_edge_to_edge_through_the_body() {
    let spec = lane();
    let shape = built(&spec);
    let half = spec.elements[0].spec.width_m() / 2.0;
    // It starts and ends as a point on the left (north) edge of the straight.
    let (first, last) = (shape.samples[0], shape.samples[shape.samples.len() - 1]);
    let near = |p: PitSample, x: f64| {
        (p.pose.x - x).abs() < EDGE_TOLERANCE_M
            && (p.pose.y - (ROAD_HALF_M + MOUTH_TIP_HALF_M)).abs() < EDGE_TOLERANCE_M
    };
    assert!(near(first, 0.0), "{first:?}");
    assert!(near(last, STRAIGHT_M), "{last:?}");
    // The body sits the gap away, and is as long as its element.
    let body = shape.sample_at(f64::midpoint(shape.body_start_s, shape.body_end_s));
    assert_eq!(body.part, PitPart::Body);
    assert!((body.pose.y - (ROAD_HALF_M + spec.anchor.gap_m + half)).abs() < 1e-6);
    assert!((shape.body_end_s - shape.body_start_s - 0.5 * STRAIGHT_M).abs() < 0.5);
    assert_eq!(shape.element_starts, vec![shape.body_start_s]);
    assert_eq!((shape.entry_track_s, shape.exit_track_s), (0.0, STRAIGHT_M));
    assert!(shape.warnings.is_empty(), "{:?}", shape.warnings);
    assert!(shape.can_export());
}

#[test]
fn merges_keep_their_own_width_and_blend_into_the_body() {
    let mut spec = lane();
    (spec.entry.width_m, spec.exit.width_m) = (6.0, 14.0);
    (spec.entry.flare_m, spec.exit.flare_m) = (0.0, 0.0);
    let shape = built(&spec);
    let body_half = spec.elements[0].spec.width_m() / 2.0;
    let (first, last) = (shape.samples[0], shape.samples[shape.samples.len() - 1]);
    assert!((first.half_width - 3.0).abs() < 1e-9, "{first:?}");
    assert!((last.half_width - 7.0).abs() < 1e-9, "{last:?}");
    // Each merge sits its own half width outside the road edge.
    assert!((first.pose.y - (ROAD_HALF_M + 3.0)).abs() < EDGE_TOLERANCE_M);
    assert!((last.pose.y - (ROAD_HALF_M + 7.0)).abs() < EDGE_TOLERANCE_M);
    // The body keeps its width, and the width never jumps between samples.
    let body = shape.sample_at(f64::midpoint(shape.body_start_s, shape.body_end_s));
    assert!((body.half_width - body_half).abs() < 1e-9);
    assert!(
        shape
            .samples
            .windows(2)
            .all(|w| (w[1].half_width - w[0].half_width).abs() < 0.5)
    );
}

#[test]
fn samples_are_even_and_in_part_order() {
    let shape = built(&lane());
    for w in shape.samples.windows(2) {
        let step = (w[1].pose.x - w[0].pose.x).hypot(w[1].pose.y - w[0].pose.y);
        assert!(step <= PIT_STEP_M + 1e-6);
        assert!(w[1].s > w[0].s);
    }
    let parts: Vec<PitPart> = shape.samples.iter().map(|p| p.part).collect();
    let entry_end = parts.iter().rposition(|p| *p == PitPart::Entry).unwrap();
    let exit_start = parts.iter().position(|p| *p == PitPart::Exit).unwrap();
    assert!(
        parts[entry_end + 1..exit_start]
            .iter()
            .all(|p| *p == PitPart::Body)
    );
}

#[test]
fn boxes_and_limiter_follow_the_body() {
    let spec = lane();
    let shape = built(&spec);
    // 200 m of body: the first box at 20 m, then every 10 m, so all 12 fit.
    assert_eq!(shape.boxes.len(), spec.boxes.count);
    let first = shape.boxes[0];
    assert!((first.s - shape.body_start_s - spec.boxes.first_m).abs() < 1e-9);
    // Garages are on the left, away from the track: boxes sit left of the lane's centre.
    let centre = shape.sample_at(first.s);
    assert!(first.pose.y > centre.pose.y);
    assert_eq!(
        shape.limiter,
        (shape.body_start_s - 10.0, shape.body_end_s + 10.0)
    );
}

#[test]
fn too_many_boxes_are_cut_and_flagged() {
    let mut spec = lane();
    spec.boxes.count = 24;
    let shape = built(&spec);
    assert_eq!(
        shape.boxes.len(),
        19,
        "{} {}",
        shape.body_start_s,
        shape.body_end_s
    );
    assert!(shape.warnings.contains(&PitWarning::BoxesDontFit {
        fit: 19,
        wanted: 24
    }));
}

#[test]
fn a_merge_on_the_far_side_crosses_the_track() {
    let mut spec = lane();
    spec.exit.at.side = Side::Right;
    let shape = built(&spec);
    assert!(
        shape
            .warnings
            .contains(&PitWarning::CrossesTrack(PitEnd::Exit))
    );
    assert!(!shape.can_export());
    let last = shape.samples[shape.samples.len() - 1];
    assert!(last.pose.y < -ROAD_HALF_M);
}

#[test]
fn a_short_blend_is_flagged_as_tight() {
    let mut spec = lane();
    spec.exit.at.station.fraction = 0.8;
    spec.exit.taper_m = 0.0;
    let shape = built(&spec);
    assert!(shape.warnings.iter().any(|w| matches!(
        w,
        PitWarning::TightBlend {
            end: PitEnd::Exit,
            ..
        }
    )));
}

#[test]
fn blend_points_reshape_the_entry() {
    let mut spec = lane();
    let plain = built(&spec);
    spec.entry.points.push(crate::pit::BlendPoint {
        id: "n1".to_owned(),
        along: 0.5,
        offset_m: 8.0,
    });
    let pushed = built(&spec);
    let peak = |s: &PitShape| {
        s.samples
            .iter()
            .filter(|p| p.part == PitPart::Entry)
            .map(|p| p.pose.y)
            .fold(f64::MIN, f64::max)
    };
    assert!(peak(&pushed) > peak(&plain) + 1.0);
}

#[test]
fn missing_elements_and_bad_bodies_are_errors() {
    let mut spec = lane();
    spec.exit.at.station.element = "e9".to_owned();
    assert_eq!(
        build_pit(&spec, &ids(), &stadium()),
        Err(PitShapeError::UnknownElement("e9".to_owned()))
    );
    let mut spec = lane();
    spec.anchor.at.station.element = "e8".to_owned();
    assert_eq!(
        build_pit(&spec, &ids(), &stadium()),
        Err(PitShapeError::UnknownElement("e8".to_owned()))
    );
    let mut spec = lane();
    if let crate::layout::ElementSpec::Straight(s) = &mut spec.elements[0].spec {
        s.width_m = f64::NAN;
    }
    assert!(matches!(
        build_pit(&spec, &ids(), &stadium()),
        Err(PitShapeError::Body(_))
    ));
}

#[test]
fn shape_warnings_need_both_checks() {
    let spec = lane();
    let straight = vec![(0.0, 0.0), (1.0, 0.0), (2.0, 0.0)];
    let blends = Blends {
        entry: straight.clone(),
        exit: straight,
    };
    assert!(shape_warnings(&spec, &blends).is_empty());
}

#[test]
fn flared_merges_open_from_a_point_on_the_track_edge() {
    let mut spec = lane();
    (spec.entry.width_m, spec.exit.width_m) = (6.0, 14.0);
    let shape = built(&spec);
    let (first, last) = (shape.samples[0], shape.samples[shape.samples.len() - 1]);
    // Both ends start as points on the edge, not squared off at the full width.
    assert!((first.half_width - MOUTH_TIP_HALF_M).abs() < 1e-9);
    assert!((last.half_width - MOUTH_TIP_HALF_M).abs() < 1e-9);
    // The near edge stays on the track edge all the way along the flare.
    for p in shape
        .samples
        .iter()
        .filter(|p| p.pose.x < spec.entry.flare_m)
    {
        assert!((p.pose.y - p.half_width - ROAD_HALF_M).abs() < EDGE_TOLERANCE_M);
    }
    // Full width by the end of the flare, and no jump between samples.
    let after = shape.sample_at(spec.entry.flare_m + 1.0);
    assert!((after.half_width - 3.0).abs() < 1e-9);
    assert!(
        shape
            .samples
            .windows(2)
            .all(|w| (w[1].half_width - w[0].half_width).abs() < 1.0)
    );
}

#[test]
fn a_zero_flare_starts_square_as_before() {
    let mut spec = lane();
    (spec.entry.flare_m, spec.exit.flare_m) = (0.0, 0.0);
    let first = built(&spec).samples[0];
    assert!((first.half_width - spec.entry.width_m / 2.0).abs() < 1e-9);
}

#[test]
fn a_narrow_entry_road_keeps_its_width_until_the_pit_area_taper() {
    let mut spec = lane();
    (spec.entry.width_m, spec.entry.flare_m) = (6.0, 0.0);
    spec.entry.area_taper_m = 5.0;
    let shape = built(&spec);
    // Static through the middle of the blend, well clear of the taper into the area.
    for s in [spec.entry.taper_m + 5.0, shape.body_start_s - 10.0] {
        assert!((shape.sample_at(s).half_width - 3.0).abs() < 1e-9, "{s}");
    }
    // The body's full width is reached where the blend meets it.
    let start = shape.sample_at(shape.body_start_s);
    assert!((start.half_width - 5.0).abs() < 0.05, "{start:?}");
    // Half way into the taper the width is part way between the two.
    let mid = shape.sample_at(shape.body_start_s - 2.5).half_width;
    assert!(mid > 3.0 && mid < 5.0, "{mid}");
}

#[test]
fn a_narrow_exit_road_eases_next_to_the_body_then_stays_static() {
    let mut spec = lane();
    (spec.exit.width_m, spec.exit.flare_m) = (6.0, 0.0);
    spec.exit.area_taper_m = 5.0;
    let shape = built(&spec);
    assert!((shape.sample_at(shape.body_end_s).half_width - 5.0).abs() < 0.05);
    let past = shape.sample_at(shape.body_end_s + 10.0);
    assert!((past.half_width - 3.0).abs() < 1e-9, "{past:?}");
}

#[test]
fn a_leave_angle_turns_the_road_off_the_edge_and_back() {
    let mut straight = lane();
    straight.entry.flare_m = 0.0;
    let mut angled = straight.clone();
    (angled.entry.leave_deg, angled.exit.leave_deg) = (20.0, 20.0);
    let (a, b) = (built(&straight), built(&angled));
    // Just after the entry taper the angled road has turned toward the pit (left, +y).
    let at = |shape: &PitShape, s: f64| shape.sample_at(s).pose.y;
    let s = straight.entry.taper_m + 6.0;
    assert!(at(&b, s) > at(&a, s));
    // Both still build and join the body at its start.
    assert!(b.can_export());
    assert!((b.sample_at(b.body_start_s).pose.y - a.sample_at(a.body_start_s).pose.y).abs() < 0.5);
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
