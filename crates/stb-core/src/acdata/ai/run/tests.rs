//! Unit tests for the point-to-point racing line.

use super::*;
use crate::acdata::read_fast_lane;
use crate::math::Vec3;

/// Half width of the test roads, metres.
const HALF_M: f64 = 5.0;

/// A straight road along +x, `length` metres, with frames every 10 m.
fn straight(length: f64) -> Vec<Frame> {
    let count = (length / 10.0) as usize;
    (0..=count)
        .map(|i| {
            let d = i as f64 * 10.0;
            Frame::flat(
                Vec3::new(d, 0.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                d,
                HALF_M,
                HALF_M,
            )
        })
        .collect()
}

#[test]
fn run_caps_are_at_rest_at_both_ends_only() {
    assert_eq!(run_caps(3), vec![0.0, f64::INFINITY, 0.0]);
    assert_eq!(run_caps(1), vec![0.0]);
    assert!(run_caps(0).is_empty());
}

#[test]
fn a_run_starts_and_ends_at_rest_and_brakes_into_the_end() {
    let params = AiParams::default();
    let points = run_points(&straight(800.0), &params).unwrap();
    let (first, last) = (points[0], points[points.len() - 1]);
    assert!(
        first.speed.abs() < 1e-6 && first.brake.abs() < 1e-6,
        "standing start"
    );
    assert!(last.speed.abs() < 1e-6, "stopped at the end");
    // Somewhere before the end the line brakes hard.
    assert!(points.iter().rev().take(20).any(|p| p.brake > 0.9));
    // In the middle it is flat out.
    assert!(points[points.len() / 2].speed > 40.0);
}

#[test]
fn write_run_encodes_the_open_run() {
    let bytes = write_run(&straight(400.0), &AiParams::default()).unwrap();
    let points = read_fast_lane(&bytes).unwrap();
    assert!((points[points.len() - 1].distance - 400.0).abs() < 1e-3);
    assert!(points[points.len() - 1].speed.abs() < 1e-6);
    assert_eq!(
        write_run(&straight(0.0), &AiParams::default()),
        Err(AiError::BadParams)
    );
}

#[test]
fn the_run_out_stops_a_car_at_full_speed() {
    let params = AiParams::default();
    let runout = run_out_m(&straight(1000.0), &params, 30.0).unwrap();
    // The speed at the finish, from a standing start, needs this much road to stop.
    let finish = 1000.0 - runout;
    let speed = (2.0 * params.acceleration * finish)
        .sqrt()
        .min(params.max_speed);
    let stop = speed * speed / (2.0 * params.braking);
    assert!(
        runout >= stop - 1.0 && runout <= stop + 10.0,
        "{runout} vs {stop}"
    );
    assert!(runout > 30.0);
}

#[test]
fn a_short_road_keeps_the_least_run_out_or_all_of_it() {
    let params = AiParams::default();
    // Too short to get going: the least run-out is enough.
    let runout = run_out_m(&straight(60.0), &params, 30.0).unwrap();
    assert!((30.0..=40.0).contains(&runout), "{runout}");
    // Shorter than the least run-out: the whole road.
    assert!((run_out_m(&straight(20.0), &params, 30.0).unwrap() - 20.0).abs() < 1e-9);
}

#[test]
fn write_racing_line_picks_the_lap_or_the_run() {
    use crate::track::{CentrelineSource, OvalSpec};
    let params = AiParams::default();
    let lap = OvalSpec::default().centreline().unwrap();
    assert_eq!(
        write_racing_line(&lap, &params),
        write_fast_lane(&lap, &params)
    );
    let road = Centreline::open(straight(300.0)).unwrap();
    assert_eq!(
        write_racing_line(&road, &params),
        write_run(road.frames(), &params)
    );
}

#[test]
fn racing_line_points_follow_the_lap_or_the_run() {
    use crate::track::{CentrelineSource, OvalSpec};
    let params = AiParams::default();
    // An open road gives its run, from rest.
    let road = Centreline::open(straight(200.0)).unwrap();
    assert_eq!(
        racing_line_points(&road, &params).unwrap(),
        run_points(road.frames(), &params).unwrap()
    );
    // A lap gives the closed fast lane.
    let oval = OvalSpec::default().centreline().unwrap();
    assert_eq!(
        racing_line_points(&oval, &params).unwrap(),
        fast_lane_points(&oval, &params).unwrap()
    );
}
