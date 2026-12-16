//! Unit tests for fitting a trace.

use super::*;
use crate::layout::parse_track_file;

/// The Laguna Seca layout from the usability review, used as a real circuit to trace.
const LAGUNA: &str =
    include_str!("../../../../stb-validate/tests/fixtures/laguna-seca-circuit.stbtrack");

/// A small, repeatable wobble in -1..1 for click `i` (no random source in tests).
fn wobble(i: usize, salt: f64) -> f64 {
    (i as f64 * 12.9898 + salt).sin()
}

/// Clicks along `layout` every `spacing_m`, each moved up to `noise_m` off the centreline.
fn clicks_along(layout: &Layout, spacing_m: f64, noise_m: f64) -> Vec<PlanPoint> {
    let count = (layout.length_m / spacing_m).floor() as usize;
    (0..count)
        .map(|i| {
            let pose = layout.track_at(i as f64 * spacing_m).pose;
            (
                pose.x + noise_m * wobble(i, 1.0),
                pose.y + noise_m * wobble(i, 7.0),
            )
        })
        .collect()
}

#[test]
fn a_trace_of_laguna_seca_closes_and_follows_the_clicks() {
    // Clicks every 25 m, each up to a metre off the centreline, as a careful user would.
    let track = parse_track_file(LAGUNA).expect("fixture");
    let truth = build_layout(&track).expect("builds");
    let clicks = clicks_along(&truth, 25.0, 1.0);
    let fit = fit_trace(&clicks, true, 12.0).expect("fits");
    let layout = build_layout(&fit.track).expect("builds");
    assert!(layout.closed);
    assert!((layout.length_m - truth.length_m).abs() < 0.01 * truth.length_m);
    assert!(fit.max_error_m < 6.0, "max {}", fit.max_error_m);
    assert!(fit.mean_error_m < 2.0, "mean {}", fit.mean_error_m);
    // About as many elements as building it by hand took (61), not one per click.
    assert!(
        fit.track.elements.len() < 90,
        "{}",
        fit.track.elements.len()
    );
    // Its fast sweepers are wider than the old 70 m limit.
    let widest = fit
        .track
        .elements
        .iter()
        .filter_map(|e| match e {
            ElementSpec::Corner(c) => Some(crate::layout::default_corner_radius(c)),
            ElementSpec::Straight(_) => None,
        })
        .fold(0.0, f64::max);
    assert!(widest > 70.0, "{widest}");
}

#[test]
fn an_open_trace_is_a_straight_a_corner_and_a_straight() {
    // 100 m east, a quarter turn left of radius 40 m, 100 m north.
    let mut clicks: Vec<PlanPoint> = (0..=10).map(|i| (f64::from(i) * 10.0, 0.0)).collect();
    clicks.extend((1..10).map(|i| {
        let a = f64::from(i) * std::f64::consts::FRAC_PI_2 / 10.0;
        (100.0 + 40.0 * a.sin(), 40.0 - 40.0 * a.cos())
    }));
    clicks.extend((0..=10).map(|i| (140.0, 40.0 + f64::from(i) * 10.0)));
    let fit = fit_trace(&clicks, false, 10.0).expect("fits");
    assert!(!fit.track.closed);
    assert_eq!(fit.track.elements.len(), 3, "{:?}", fit.track.elements);
    assert!(fit.max_error_m < 1.5, "{}", fit.max_error_m);
    let ElementSpec::Corner(c) = &fit.track.elements[1] else {
        panic!("not a corner");
    };
    assert_eq!(c.direction, TurnDirection::Left);
    assert!((c.turn_deg - 90.0).abs() < 3.0, "{}", c.turn_deg);
}

#[test]
fn trace_errors_say_what_is_wrong() {
    assert!(
        TraceError::TooFewPoints(2)
            .to_string()
            .contains("at least 3")
    );
    assert!(TraceError::TooManyPoints(5000).to_string().contains("5000"));
    assert!(TraceError::BadPoint(0).to_string().contains("point 1"));
    let layout = TraceError::Layout(LayoutError::BadElementCount(0));
    assert!(layout.to_string().contains("does not build"));
}

#[test]
fn distinct_clicks_drops_repeats_and_refuses_bad_input() {
    let clicks = [
        (0.0, 0.0),
        (0.5, 0.0),
        (10.0, 0.0),
        (10.0, 10.0),
        (0.2, 0.0),
    ];
    assert_eq!(distinct_clicks(&clicks, true).expect("ok").len(), 3);
    assert_eq!(distinct_clicks(&clicks, false).expect("ok").len(), 4);
    assert_eq!(
        distinct_clicks(&clicks[..2], false),
        Err(TraceError::TooFewPoints(1))
    );
    assert_eq!(
        distinct_clicks(&[(0.0, f64::NAN)], false),
        Err(TraceError::BadPoint(0))
    );
    let many = vec![(0.0, 0.0); MAX_TRACE_POINTS + 1];
    assert_eq!(
        distinct_clicks(&many, false),
        Err(TraceError::TooManyPoints(MAX_TRACE_POINTS + 1))
    );
}

#[test]
fn piece_elements_splits_a_corner_past_the_most_one_may_turn() {
    let straight = Piece {
        start: 0,
        length_m: 50.0,
        turn_rad: 0.0,
        heading_rad: 0.0,
    };
    assert_eq!(
        piece_elements(&straight, 10.0),
        vec![ElementSpec::Straight(StraightSpec {
            width_m: 10.0,
            length_m: Some(50.0)
        })]
    );
    // 300° right at radius 30 m: two corners of 150°.
    let turn = -300.0_f64.to_radians();
    let spiral = Piece {
        start: 0,
        length_m: 30.0 * turn.abs(),
        turn_rad: turn,
        heading_rad: 0.0,
    };
    let parts = piece_elements(&spiral, 10.0);
    assert_eq!(parts.len(), 2);
    let ElementSpec::Corner(c) = &parts[0] else {
        panic!("not a corner");
    };
    assert_eq!(c.direction, TurnDirection::Right);
    assert!((c.turn_deg - 150.0).abs() < 1e-9);
    assert!((crate::layout::default_corner_radius(c) - 30.0).abs() < 1e-6);
}

#[test]
fn distance_to_layout_is_the_nearest_sample() {
    let track = TrackSpec {
        elements: vec![ElementSpec::Straight(StraightSpec {
            width_m: 10.0,
            length_m: Some(100.0),
        })],
        ..TrackSpec::default()
    };
    let layout = build_layout(&track).expect("builds");
    assert!((distance_to_layout(&layout, (50.0, 7.0)) - 7.0).abs() < 1e-6);
}
