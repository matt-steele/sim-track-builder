//! Unit tests for placing the AI points on the road and the wear profile.

use super::*;
use crate::acdata::{AiParams, fast_lane_points};
use crate::track::{CentrelineSource, OvalSpec};

/// The default oval, 500 m straights and 150 m turns, starting on a straight.
fn oval() -> Centreline {
    OvalSpec::default().centreline().unwrap()
}

/// A sample at `along_m`, `lateral_m` across, with `load` and `braking`.
fn sample(along_m: f64, lateral_m: f64, load: f64, braking: f64) -> WearSample {
    WearSample {
        along_m,
        lateral_m,
        load: PointLoad { load, braking },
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
    let loads = vec![
        PointLoad {
            load: 0.5,
            braking: 0.0
        };
        points.len()
    ];
    let placed = wear_samples(&road, &points, &loads, params.spacing_m);
    assert_eq!(placed.len(), points.len());
    for (w, p) in placed.iter().zip(&points) {
        assert!((w.lateral_m - 2.0).abs() < 0.05, "{w:?}");
        let gap = (w.along_m - f64::from(p.distance)).abs();
        assert!(
            gap.min(road.length() - gap) < 0.1,
            "{w:?} vs {}",
            p.distance
        );
        assert!((w.load.load - 0.5).abs() < 1e-12);
    }
}

#[test]
fn the_first_point_may_lie_just_behind_the_start_line() {
    // A point a metre before the start counts from the end of the lap.
    let road = oval();
    let params = AiParams::default();
    let mut points = fast_lane_points(&road, &params).unwrap();
    points.rotate_right(1);
    let loads = vec![
        PointLoad {
            load: 0.0,
            braking: 0.0
        };
        points.len()
    ];
    let placed = wear_samples(&road, &points, &loads, params.spacing_m);
    assert!(placed[0].along_m > road.length() - 3.0);
    assert!(placed[1].along_m < 0.1);
}

#[test]
fn the_profile_follows_the_samples_round_the_start_line() {
    // Two samples on a 100 m lap: the profile eases between them both ways round.
    let profile = WearProfile::new(
        &[sample(75.0, -2.0, 0.0, 0.0), sample(25.0, 2.0, 1.0, 1.0)],
        100.0,
    );
    assert_eq!(profile.strength.len(), (100.0 / PROFILE_STEP_M) as usize);
    let (line, strength, width) = profile.at(25.0).unwrap();
    assert!((line - 2.0).abs() < 1e-9);
    assert!((strength - 1.0).abs() < 1e-9);
    assert!((width - (BAND_HALF_WIDTH_M + BRAKING_WIDEN_M)).abs() < 1e-9);
    // Half way from 25 m to 75 m, and half way from 75 m round to 125 m (the start).
    let (mid, strength, _) = profile.at(50.0).unwrap();
    assert!(mid.abs() < 1e-9);
    assert!((strength - f64::midpoint(BASE_STRENGTH, 1.0)).abs() < 1e-9);
    let (wrapped, _, _) = profile.at(100.0).unwrap();
    assert!(wrapped.abs() < 1e-9);
    assert_eq!(profile.at(0.0), profile.at(-100.0));
    // Steady straights keep the base strength; nothing to profile gives nothing.
    assert!((profile.at(75.0).unwrap().1 - BASE_STRENGTH).abs() < 1e-9);
    assert_eq!(WearProfile::new(&[], 100.0).at(10.0), None);
}

#[test]
fn samples_at_one_place_do_not_divide_by_zero() {
    // Every sample at the same distance: the profile holds their values.
    let profile = WearProfile::new(&[sample(10.0, 1.0, 1.0, 0.0); 2], 40.0);
    let (line, strength, _) = profile.at(10.0).unwrap();
    assert!((line - 1.0).abs() < 1e-9);
    assert!((strength - 1.0).abs() < 1e-9);
}

#[test]
fn an_open_profile_holds_its_end_samples_instead_of_wrapping() {
    // The same two samples on a 100 m open road: before the first and after the last
    // the profile holds that sample, never blending with the other end.
    let profile = WearProfile::open(
        &[sample(75.0, -2.0, 0.0, 0.0), sample(25.0, 2.0, 1.0, 1.0)],
        100.0,
    );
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
