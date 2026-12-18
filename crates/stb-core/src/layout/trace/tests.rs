//! Unit tests for fitting a trace.

use super::*;
use crate::layout::{ElementSpec, StraightSpec, TurnDirection, parse_track_file};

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
    assert!(fit.track.closed);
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
    assert!(fit.max_error_m < 1.5, "{}", fit.max_error_m);
    // Straight first and last, and between them left corners that turn 90° in all.
    let elements = &fit.track.elements;
    assert!(matches!(elements[0], ElementSpec::Straight(_)));
    assert!(matches!(
        elements[elements.len() - 1],
        ElementSpec::Straight(_)
    ));
    let turn: f64 = elements[1..elements.len() - 1]
        .iter()
        .map(|e| match e {
            ElementSpec::Corner(c) if c.direction == TurnDirection::Left => c.turn_deg,
            _ => panic!("not a left corner: {e:?}"),
        })
        .sum();
    assert!((turn - 90.0).abs() < 3.0, "{turn}");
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
    assert!(TraceError::TooLong(60_000.0).to_string().contains("scale"));
    assert!(TraceError::TooManyElements(600).to_string().contains("600"));
    assert!(TraceError::NotALoop.to_string().contains("Closed circuit"));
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
    // Clicks spanning more than a track may (a wrong photo scale) stop before any work.
    let huge = [(0.0, 0.0), (1e7, 0.0), (1e7, 1e7)];
    assert!(matches!(
        distinct_clicks(&huge, false),
        Err(TraceError::TooLong(_))
    ));
    let absurd = [(0.0, 0.0), (1e300, 0.0), (1e300, 1e300)];
    assert!(matches!(
        distinct_clicks(&absurd, true),
        Err(TraceError::TooLong(_))
    ));
    let many = vec![(0.0, 0.0); MAX_TRACE_POINTS + 1];
    assert_eq!(
        distinct_clicks(&many, false),
        Err(TraceError::TooManyPoints(MAX_TRACE_POINTS + 1))
    );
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
    // Past the open end, the distance is to that end.
    assert!((distance_to_layout(&layout, (103.0, 4.0)) - 5.0).abs() < 1e-6);
}

#[test]
fn clicked_length_adds_the_closing_span_on_a_loop() {
    let clicks = [(0.0, 0.0), (3.0, 0.0), (3.0, 4.0)];
    assert_eq!(clicked_length(&clicks, false), 7.0);
    assert_eq!(clicked_length(&clicks, true), 12.0);
}

#[test]
fn check_element_count_refuses_more_than_a_layout_may_have() {
    let corner = Piece {
        start: 0,
        length_m: 10.0,
        turn_rad: 1.0,
        heading_rad: 0.0,
    };
    assert!(check_element_count(&vec![corner; MAX_ELEMENTS]).is_ok());
    // A corner past 270° is two elements, so one more piece is one too many.
    let mut pieces = vec![corner; MAX_ELEMENTS - 1];
    pieces[0].turn_rad = 5.0;
    assert!(check_element_count(&pieces).is_ok());
    pieces.push(corner);
    assert_eq!(
        check_element_count(&pieces),
        Err(TraceError::TooManyElements(MAX_ELEMENTS + 1))
    );
}

#[test]
fn dense_noisy_clicks_still_fit_closely() {
    // Clicks every 3 m, each up to a metre off: averaged before the spline (T-147 review).
    let track = parse_track_file(LAGUNA).expect("fixture");
    let truth = build_layout(&track).expect("builds");
    let fit = fit_trace(&clicks_along(&truth, 3.0, 1.0), true, 12.0).expect("fits");
    assert!(fit.track.closed);
    assert!(fit.max_error_m < 8.0, "max {}", fit.max_error_m);
    assert!(fit.track.elements.len() < MAX_ELEMENTS);
}

#[test]
fn a_closed_trace_that_does_not_go_round_is_refused() {
    let line: Vec<PlanPoint> = (0..10).map(|i| (f64::from(i) * 20.0, 0.0)).collect();
    assert_eq!(fit_trace(&line, true, 10.0), Err(TraceError::NotALoop));
}

#[test]
fn a_closed_trace_that_cannot_be_shut_says_it_is_open() {
    // Three clicks: a triangle whose corners are too tight to join into a lap of
    // straights and corners; the fit is left open for Auto-close.
    let fit = fit_trace(&[(0.0, 0.0), (40.0, 0.0), (20.0, 30.0)], true, 12.0).expect("fits");
    let layout = build_layout(&fit.track).expect("builds");
    assert_eq!(fit.track.closed, layout.closed);
}

#[test]
fn a_hairpin_tighter_than_a_corner_may_be_is_held_at_the_tightest() {
    // A 4 m radius hairpin on 12 m track: the tightest corner has a one foot inside edge,
    // 6.3048 m on the centreline, so the fit holds the radius there and the straights take
    // up the difference.
    let mut clicks: Vec<PlanPoint> = (0..=10).map(|i| (f64::from(i) * 10.0, 0.0)).collect();
    clicks.extend((1..6).map(|i| {
        let a = f64::from(i) * std::f64::consts::PI / 6.0;
        (100.0 + 4.0 * a.sin(), 4.0 - 4.0 * a.cos())
    }));
    clicks.extend((0..=10).map(|i| (100.0 - f64::from(i) * 10.0, 8.0)));
    let fit = fit_trace(&clicks, false, 12.0).expect("fits");
    for element in &fit.track.elements {
        if let ElementSpec::Corner(c) = element {
            assert!(crate::layout::default_corner_radius(c) >= 6.3048 - 1e-6);
        }
    }
    assert!(fit.max_error_m < 8.0, "{}", fit.max_error_m);
}

#[test]
fn minor_spread_is_zero_along_a_line_and_wide_round_a_loop() {
    assert!(minor_spread(&[(0.0, 0.0), (10.0, 10.0), (20.0, 20.0)]) < 1e-9);
    let square = [(0.0, 0.0), (20.0, 0.0), (20.0, 20.0), (0.0, 20.0)];
    assert!((minor_spread(&square) - 10.0).abs() < 1e-9);
}

#[test]
fn trace_path_averages_dense_clicks_and_refuses_a_flat_loop() {
    let line: Vec<PlanPoint> = (0..20).map(|i| (f64::from(i) * 2.0, 0.0)).collect();
    assert_eq!(
        trace_path(&line, true).map(|_| ()),
        Err(TraceError::NotALoop)
    );
    // Twenty clicks 2 m apart become a few averaged ones, too few to trace.
    let short: Vec<PlanPoint> = (0..10).map(|i| (f64::from(i) * 2.0, 0.0)).collect();
    assert_eq!(
        trace_path(&short, false).map(|_| ()),
        Err(TraceError::TooFewPoints(2))
    );
    assert!(trace_path(&line, false).is_ok());
}
