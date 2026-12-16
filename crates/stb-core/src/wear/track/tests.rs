//! Unit tests for placing the AI points on the road and the wear profile.

use super::*;
use crate::acdata::{AiParams, fast_lane_points};
use crate::math::Vec3;
use crate::track::{CentrelineSource, OvalSpec};
use crate::wear::Mark;

/// The default oval, 500 m straights and 150 m turns, starting on a straight.
fn oval() -> Centreline {
    OvalSpec::default().centreline().unwrap()
}

/// Layers with only the cornering strength set.
fn layers(corner: f64) -> Layers {
    Layers {
        corner,
        corner_spread_m: 1.0,
        brake: 0.0,
        brake_spread_m: 2.0,
        tail_m: 0.0,
        inside: 1.0,
        throttle: 0.0,
        throttle_spread_m: 1.5,
    }
}

/// A sample at `along_m`, `lateral_m` across, with cornering strength `corner`.
fn sample(along_m: f64, lateral_m: f64, corner: f64) -> WearSample {
    WearSample {
        along_m,
        lateral_m,
        layers: layers(corner),
    }
}

#[test]
fn points_on_the_road_are_placed_along_it_and_across_it() {
    // AI points moved 2 m to the left of the oval's centre are found 2 m across,
    // at the distance round the lap they were taken from.
    let road = oval();
    let params = AiParams::default();
    let mut points = fast_lane_points(&road, &params).unwrap();
    for p in &mut points {
        let frame = road.sample_at(f64::from(p.distance));
        p.position = frame.position + frame.side * 2.0;
    }
    let all = vec![layers(0.5); points.len()];
    let placed = wear_samples(&road, &points, &all);
    assert_eq!(placed.len(), points.len());
    for (w, p) in placed.iter().zip(&points) {
        assert!((w.lateral_m - 2.0).abs() < 0.05, "{w:?}");
        let gap = (w.along_m - f64::from(p.distance)).abs();
        assert!(
            gap.min(road.length() - gap) < 0.1,
            "{w:?} vs {}",
            p.distance
        );
        assert_eq!(w.layers, layers(0.5));
    }
}

#[test]
fn the_first_point_may_lie_just_behind_the_start_line() {
    // A point a metre before the start counts from the end of the lap.
    let road = oval();
    let params = AiParams::default();
    let mut points = fast_lane_points(&road, &params).unwrap();
    points.rotate_right(1);
    let none = vec![layers(0.0); points.len()];
    let placed = wear_samples(&road, &points, &none);
    assert!(placed[0].along_m > road.length() - 3.0);
    assert!(placed[1].along_m < 0.1);
}

#[test]
fn the_profile_follows_the_samples_round_the_start_line() {
    // Two samples on a 100 m lap: the profile eases between them both ways round.
    let profile = WearProfile::new(&[sample(75.0, -2.0, 0.0), sample(25.0, 2.0, 1.0)], 100.0);
    assert_eq!(profile.layers.len(), (100.0 / PROFILE_STEP_M) as usize);
    let (line, at_25) = profile.at(25.0).unwrap();
    assert!((line - 2.0).abs() < 1e-9);
    assert!((at_25.corner - 1.0).abs() < 1e-9);
    // Half way from 25 m to 75 m, and half way from 75 m round to 125 m (the start).
    let (mid, half) = profile.at(50.0).unwrap();
    assert!(mid.abs() < 1e-9);
    assert!((half.corner - 0.5).abs() < 1e-9);
    let (wrapped, _) = profile.at(100.0).unwrap();
    assert!(wrapped.abs() < 1e-9);
    assert_eq!(profile.at(0.0), profile.at(-100.0));
    assert_eq!(profile.at(75.0).unwrap().1.corner, 0.0);
    assert_eq!(WearProfile::new(&[], 100.0).at(10.0), None);
}

#[test]
fn samples_at_one_place_do_not_divide_by_zero() {
    // Every sample at the same distance: the profile holds their values.
    let profile = WearProfile::new(&[sample(10.0, 1.0, 1.0); 2], 40.0);
    let (line, there) = profile.at(10.0).unwrap();
    assert!((line - 1.0).abs() < 1e-9);
    assert!((there.corner - 1.0).abs() < 1e-9);
}

#[test]
fn an_open_profile_holds_its_end_samples_instead_of_wrapping() {
    // The same two samples on a 100 m open road: before the first and after the last
    // the profile holds that sample, never blending with the other end.
    let profile = WearProfile::open(&[sample(75.0, -2.0, 0.0), sample(25.0, 2.0, 1.0)], 100.0);
    assert!((profile.at(0.0).unwrap().0 - 2.0).abs() < 1e-9);
    assert!((profile.at(95.0).unwrap().0 + 2.0).abs() < 1e-9);
    assert!(profile.at(50.0).unwrap().0.abs() < 1e-9);
}

#[test]
fn the_last_point_of_an_open_road_is_found_at_its_end_not_its_start() {
    // From the last frame of an open straight, even a point beside the road's start
    // is not looked for round the end (as it would be on a lap).
    let frames: Vec<Frame> = (0..=20)
        .map(|i| {
            let d = f64::from(i) * 5.0;
            Frame::flat(
                Vec3::new(d, 0.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                d,
                5.0,
                5.0,
            )
        })
        .collect();
    let road = Centreline::open(frames).unwrap();
    let last = road.frames().len() - 1;
    assert_eq!(nearest_ahead(&road, last, Vec3::new(0.5, 0.0, 0.0)), last);
    assert_eq!(
        nearest_ahead(&road, last - 1, Vec3::new(99.0, 0.0, 0.0)),
        last
    );
}

#[test]
fn a_profile_lists_the_marks_across_the_road_at_a_distance() {
    let mut profile = WearProfile::new(&[sample(10.0, 0.0, 0.0)], 100.0);
    assert!(profile.mark_spans(10.0).is_empty());
    profile.marks = vec![Mark {
        along_m: 90.0,
        length_m: 20.0,
        lateral_m: 1.0,
        drift_m: 0.0,
        width_m: 0.5,
        alpha: 0.3,
    }];
    // The mark runs over the start line: found at 95 m and, wrapped, at 5 m.
    assert_eq!(profile.mark_spans(95.0).len(), 1);
    assert_eq!(profile.mark_spans(5.0).len(), 1);
    assert!(profile.mark_spans(50.0).is_empty());
}
