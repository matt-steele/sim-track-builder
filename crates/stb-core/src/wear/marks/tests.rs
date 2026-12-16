//! Unit tests for the rare marks.

use super::*;
use crate::wear::{Layers, PointLoad};

/// A point's load with only the braking set.
fn load(braking_g: f64) -> PointLoad {
    PointLoad {
        cornering_g: 0.0,
        braking_g,
        accel_g: 0.0,
        speed: 40.0,
        turn: 0.0,
        left_m: 5.0,
        right_m: 5.0,
    }
}

/// A sample `along_m` round the lap and 0.5 m left of centre.
fn sample(along_m: f64) -> WearSample {
    WearSample {
        along_m,
        lateral_m: 0.5,
        layers: Layers::new(&load(0.0), 0.0, 0.0, &crate::acdata::AiParams::default()),
    }
}

/// `n` points 10 m apart with heavy stops ending at each of `stops`.
fn lap(n: usize, stops: &[usize]) -> (Vec<WearSample>, Vec<PointLoad>) {
    let samples = (0..n).map(|i| sample(i as f64 * 10.0)).collect();
    let loads = (0..n)
        .map(|i| load(if stops.contains(&i) { 0.9 } else { 0.0 }))
        .collect();
    (samples, loads)
}

#[test]
fn a_mark_is_a_span_that_thins_towards_its_end_and_wraps_the_lap() {
    let mark = Mark {
        along_m: 90.0,
        length_m: 20.0,
        lateral_m: 1.0,
        drift_m: 4.0,
        width_m: 1.0,
        alpha: 0.4,
    };
    let start = mark.at(90.0, 100.0).unwrap();
    assert_eq!(
        (start.centre_m, start.half_width_m, start.alpha),
        (1.0, 0.5, 0.4)
    );
    // Half way, over the start line: drifted half across and a quarter lighter.
    let mid = mark.at(0.0, 100.0).unwrap();
    assert!((mid.centre_m - 3.0).abs() < 1e-9);
    assert!((mid.alpha - 0.4 * (1.0 - MARK_TAPER * 0.5)).abs() < 1e-9);
    assert_eq!(mark.at(50.0, 100.0), None);
    assert_eq!(mark.at(89.9, 100.0), None, "before its start");
}

#[test]
fn a_span_darkens_only_inside_its_width() {
    let span = MarkSpan {
        centre_m: 1.0,
        half_width_m: 0.5,
        alpha: 0.3,
    };
    assert_eq!(span.darkness_at(1.4), 0.3);
    assert_eq!(span.darkness_at(1.6), 0.0);
}

#[test]
fn the_random_numbers_are_the_same_every_time_and_in_range() {
    let draw = |seed| {
        let mut rng = MarkRng(seed);
        (0..5).map(|_| rng.next()).collect::<Vec<_>>()
    };
    assert_eq!(draw(MARK_SEED), draw(MARK_SEED));
    assert_ne!(draw(MARK_SEED), draw(MARK_SEED + 1));
    assert!(draw(MARK_SEED).iter().all(|&r| r > 0.0 && r < 1.0));
}

#[test]
fn heavy_stops_get_streaks_and_every_lap_gets_one_slide() {
    // Six heavy stops on a 1,000 m lap: four streaks (the most) and the slide.
    let (samples, loads) = lap(100, &[10, 25, 40, 55, 70, 85]);
    let marks = rare_marks(&samples, &loads, 1000.0, false);
    assert_eq!(marks.len(), LOCKUP_MARKS + 1);
    for streak in &marks[..LOCKUP_MARKS] {
        assert_eq!(streak.length_m, LOCKUP_LENGTH_M);
        // Each starts 35 m before the end of one of the stops, within a metre of the line.
        let end = streak.along_m + LOCKUP_BACK_M;
        assert!(
            [10.0, 25.0, 40.0, 55.0, 70.0, 85.0]
                .iter()
                .any(|s| (s * 10.0 - end).abs() < 1e-9)
        );
        assert!((streak.lateral_m - 0.5).abs() <= LOCKUP_OFFSET_M);
        assert_eq!(streak.alpha, LOCKUP_ALPHA);
    }
    let slide = marks[LOCKUP_MARKS];
    assert!((slide.along_m - 370.0).abs() < 1e-9);
    assert_eq!(slide.drift_m, SLIDE_DRIFT_M);
    assert!((slide.lateral_m - (0.5 + SLIDE_START_M)).abs() < 1e-9);
    // The same lap gives the same marks.
    assert_eq!(marks, rare_marks(&samples, &loads, 1000.0, false));
}

#[test]
fn a_lap_with_no_heavy_stop_has_only_the_slide_and_no_samples_has_none() {
    let (samples, loads) = lap(20, &[]);
    assert_eq!(rare_marks(&samples, &loads, 200.0, false).len(), 1);
    assert!(rare_marks(&[], &[], 200.0, false).is_empty());
}

#[test]
fn the_end_of_a_heavy_stop_is_where_the_braking_stops() {
    let (_, loads) = lap(5, &[1, 2, 4]);
    assert!(!ends_heavy_stop(&loads, 1, false), "braking goes on");
    assert!(ends_heavy_stop(&loads, 2, false));
    // The last point: round a loop it ends the stop if the first point is not braking;
    // on an open road a stop at the end of the road ends there.
    assert!(ends_heavy_stop(&loads, 4, false));
    assert!(ends_heavy_stop(&loads, 4, true));
    let (_, wrapped) = lap(5, &[0, 4]);
    assert!(
        !ends_heavy_stop(&wrapped, 4, false),
        "braking goes on over the line"
    );
    assert!(ends_heavy_stop(&wrapped, 4, true));
}

#[test]
fn an_open_road_keeps_its_marks_on_the_road() {
    // A stop 30 m in would put a streak before the road starts, so only the slide
    // (at 37% of 100 m, 18 m long) is drawn; a stop at 80 m has room for its streak.
    let (samples, loads) = lap(10, &[3]);
    assert_eq!(rare_marks(&samples, &loads, 100.0, true).len(), 1);
    let (samples, loads) = lap(10, &[8]);
    assert_eq!(rare_marks(&samples, &loads, 100.0, true).len(), 2);
    // A road too short for the slide at its spot has none.
    let (samples, loads) = lap(3, &[]);
    assert!(rare_marks(&samples, &loads, 25.0, true).is_empty());
}
