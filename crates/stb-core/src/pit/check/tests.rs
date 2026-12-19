use super::*;
use crate::pit::{BlendPoint, PitElement, Side};

/// The main track's element ids used by these tests.
fn ids() -> Vec<String> {
    vec!["e1".to_owned(), "e2".to_owned()]
}

/// A valid pit lane beside `e1`.
fn lane() -> PitLaneSpec {
    PitLaneSpec::beside("e1", 300.0, Side::Right)
}

/// The `what` of an out-of-range error, or a panic for anything else.
fn what(result: Result<(), PitError>) -> &'static str {
    match result {
        Err(PitError::OutOfRange { what, .. }) => what,
        other => panic!("expected an out-of-range error, got {other:?}"),
    }
}

/// A blend point with this id and place.
fn point(id: &str, along: f64, offset_m: f64) -> BlendPoint {
    BlendPoint {
        id: id.to_owned(),
        along,
        offset_m,
    }
}

#[test]
fn a_valid_lane_passes() {
    assert_eq!(lane().check(&ids()), Ok(()));
}

#[test]
fn the_body_needs_an_element_and_not_too_many() {
    let mut spec = lane();
    spec.elements.clear();
    assert_eq!(spec.check(&ids()), Err(PitError::NoBody));
    let one = lane().elements[0].clone();
    spec.elements = (0..=MAX_PIT_ELEMENTS)
        .map(|i| PitElement {
            id: format!("p{i}"),
            ..one.clone()
        })
        .collect();
    assert_eq!(spec.check(&ids()), Err(PitError::TooManyElements));
}

#[test]
fn body_ids_must_be_unique() {
    let mut spec = lane();
    spec.elements.push(spec.elements[0].clone());
    assert_eq!(
        spec.check(&ids()),
        Err(PitError::DuplicateId("p1".to_owned()))
    );
}

#[test]
fn body_width_must_be_a_track_width() {
    let mut spec = lane();
    if let crate::layout::ElementSpec::Straight(s) = &mut spec.elements[0].spec {
        s.width_m = 1.0;
    }
    assert_eq!(what(spec.check(&ids())), "the pit lane width");
}

#[test]
fn every_track_point_must_name_a_main_element() {
    let mut spec = lane();
    spec.anchor.at.station.element = "e9".to_owned();
    assert_eq!(
        spec.check(&ids()),
        Err(PitError::UnknownElement("e9".to_owned()))
    );
    let mut spec = lane();
    spec.exit.at.station.element = "e7".to_owned();
    assert_eq!(
        spec.check(&ids()),
        Err(PitError::UnknownElement("e7".to_owned()))
    );
}

#[test]
fn fractions_gap_and_heading_must_be_in_range() {
    let mut spec = lane();
    spec.entry.at.station.fraction = 1.5;
    assert_eq!(what(spec.check(&ids())), "the place along the element");
    let mut spec = lane();
    spec.anchor.gap_m = -1.0;
    assert_eq!(what(spec.check(&ids())), "the gap to the track");
    let mut spec = lane();
    spec.anchor.heading_deg = f64::NAN;
    assert_eq!(what(spec.check(&ids())), "the body's turn");
}

#[test]
fn merge_taper_width_and_blend_points_must_be_valid() {
    let mut spec = lane();
    spec.exit.taper_m = MAX_MERGE_TAPER_M + 1.0;
    assert_eq!(what(spec.check(&ids())), "the merge taper");
    let mut spec = lane();
    spec.entry.width_m = 0.5;
    assert_eq!(what(spec.check(&ids())), "the merge width");
    let mut spec = lane();
    spec.entry.area_taper_m = 0.0;
    assert_eq!(what(spec.check(&ids())), "the taper into the pit area");
    let mut spec = lane();
    spec.exit.leave_deg = 45.0;
    assert_eq!(what(spec.check(&ids())), "the leave angle");
    let mut spec = lane();
    spec.entry.area_offset_m = 60.0;
    assert_eq!(
        what(spec.check(&ids())),
        "the road's offset in the pit area"
    );
    let mut spec = lane();
    spec.entry.points = vec![point("n1", 0.5, 0.0), point("n1", 0.6, 0.0)];
    assert_eq!(
        spec.check(&ids()),
        Err(PitError::DuplicateId("n1".to_owned()))
    );
    let mut spec = lane();
    spec.entry.points = vec![point("n1", 1.0, 0.0)];
    assert_eq!(what(spec.check(&ids())), "a blend point's place");
    let mut spec = lane();
    spec.exit.points = vec![point("n1", 0.5, f64::INFINITY)];
    assert_eq!(what(spec.check(&ids())), "a blend point's offset");
}

#[test]
fn the_same_point_id_may_appear_in_both_blends() {
    let mut spec = lane();
    spec.entry.points = vec![point("n1", 0.5, 1.0)];
    spec.exit.points = vec![point("n1", 0.5, -1.0)];
    assert_eq!(spec.check(&ids()), Ok(()));
}

#[test]
fn boxes_must_be_in_range() {
    let mut spec = lane();
    spec.boxes.count = 0;
    assert_eq!(what(spec.check(&ids())), "the number of pit boxes");
    spec.boxes.count = MAX_SLOTS + 1;
    assert_eq!(what(spec.check(&ids())), "the number of pit boxes");
    let mut spec = lane();
    spec.boxes.first_m = -5.0;
    assert_eq!(what(spec.check(&ids())), "the first box's place");
    let mut spec = lane();
    spec.boxes.spacing_m = 1.0;
    assert_eq!(what(spec.check(&ids())), "the row spacing");
}

#[test]
fn limiter_must_be_in_range() {
    let mut spec = lane();
    spec.limiter.speed_kmh = 0.0;
    assert_eq!(what(spec.check(&ids())), "the pit speed limit");
    let mut spec = lane();
    spec.limiter.start_m = -2000.0;
    assert_eq!(what(spec.check(&ids())), "the limiter start");
    let mut spec = lane();
    spec.limiter.end_m = 2000.0;
    assert_eq!(what(spec.check(&ids())), "the limiter end");
}

#[test]
fn errors_read_as_one_line_each() {
    let cases = [
        (PitError::NoBody, "at least one element"),
        (PitError::TooManyElements, "at most 50"),
        (PitError::DuplicateId("p1".to_owned()), "p1 is used twice"),
        (
            PitError::UnknownElement("e9".to_owned()),
            "missing element e9",
        ),
        (
            PitError::OutOfRange {
                what: "the row spacing",
                value: 1.0,
                min: 4.0,
                max: 50.0,
            },
            "the row spacing must be 4 to 50, not 1",
        ),
    ];
    for (error, text) in cases {
        assert!(error.to_string().contains(text), "{error}");
    }
}

#[test]
fn marking_sizes_are_range_checked() {
    for (edit, what_it_is) in [
        (
            (|s: &mut PitLaneSpec| s.markings.line_width_m = 1.0) as fn(&mut PitLaneSpec),
            "the marking line width",
        ),
        (|s| s.markings.hot_lane_m = -1.0, "the hot pit lane width"),
        (
            |s| s.markings.secondary_lane_m = 40.0,
            "the secondary lane width",
        ),
        (|s| s.markings.box_length_m = 25.0, "the pit box length"),
        (|s| s.markings.box_width_m = -2.0, "the pit box width"),
    ] {
        let mut spec = lane();
        edit(&mut spec);
        assert_eq!(what(spec.check(&ids())), what_it_is);
    }
    // The standard markings, and none at all, pass.
    let mut spec = lane();
    assert!(spec.check(&ids()).is_ok());
    spec.markings = crate::pit::PitMarkings::default();
    assert!(spec.check(&ids()).is_ok());
}

#[test]
fn a_crossing_clearance_must_be_tall_enough_and_not_absurd() {
    for clearance_m in [4.4, 20.5, f64::NAN] {
        let mut spec = lane();
        spec.exit.clearance_m = clearance_m;
        assert_eq!(what(spec.check(&ids())), "the clearance over the track");
    }
    let mut spec = lane();
    spec.entry.clearance_m = *CLEARANCE_RANGE_M.start();
    assert_eq!(spec.check(&ids()), Ok(()));
}

/// A kilometre-long taper, flare and taper into the pit area are accepted (T-224).
#[test]
fn long_merge_tapers_up_to_the_limit_are_valid() {
    let mut spec = lane();
    for merge in [&mut spec.entry, &mut spec.exit] {
        merge.taper_m = MAX_MERGE_TAPER_M;
        merge.flare_m = MAX_MERGE_TAPER_M;
        merge.area_taper_m = MAX_MERGE_TAPER_M;
    }
    assert!(spec.check(&ids()).is_ok());
}

#[test]
fn boxes_whose_rows_would_touch_are_refused_with_a_sentence() {
    // The spacing is front to front, so it must exceed the box length by the least gap.
    let mut spec = lane();
    spec.markings.box_length_m = 8.0;
    spec.boxes.spacing_m = 8.0 + MIN_BOX_GAP_M - 0.5;
    let err = spec.check(&ids()).unwrap_err();
    assert!(matches!(err, PitError::BoxesOverlap { .. }));
    assert_eq!(
        err.to_string(),
        "the pit boxes would overlap: a 8 m box needs at least 9 m between fronts (row spacing), not 8.5 m"
    );
    // Exactly the least gap is accepted.
    spec.boxes.spacing_m = 8.0 + MIN_BOX_GAP_M;
    assert_eq!(spec.check(&ids()), Ok(()));
}

#[test]
fn box_size_must_be_inside_its_ranges() {
    let mut spec = lane();
    spec.markings.box_length_m = 2.0;
    assert_eq!(what(spec.check(&ids())), "the pit box length");
    spec.markings.box_length_m = 6.0;
    spec.markings.box_width_m = 9.0;
    assert_eq!(what(spec.check(&ids())), "the pit box width");
}
