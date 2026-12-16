//! Unit tests for the tyre loads and their smoothing.

use super::*;
use crate::math::Vec3;

/// An AI point `distance` metres along with the given lateral g, brake and speed.
fn point(distance: f32, lateral_g: f32, brake: f32, speed: f32) -> AiPoint {
    AiPoint {
        position: Vec3::new(0.0, 0.0, 0.0),
        distance,
        speed,
        gas: 0.0,
        brake,
        lateral_g,
        radius: 100.0,
        left: 5.0,
        right: 4.0,
        forward: Vec3::new(1.0, 0.0, 0.0),
    }
}

/// `n` points 1 m apart at a steady 40 m/s on a straight.
fn straight(n: usize) -> Vec<AiPoint> {
    (0..n).map(|i| point(i as f32, 0.0, 0.0, 40.0)).collect()
}

#[test]
fn loads_are_each_points_g_speed_turn_and_room() {
    // Defaults: 9 m/s² of braking. A point cornering right at 1 g, one braking half
    // on, and one gaining speed; the room comes from the point's own edges.
    let params = AiParams::default();
    let mut points = straight(4);
    points[1] = point(1.0, -1.0, 0.0, 40.0);
    points[2] = point(2.0, 0.0, 0.5, 40.0);
    points[3] = point(3.0, 0.0, 0.0, 41.0);
    let loads = point_loads(&points, &params, true);
    assert_eq!(loads[1].cornering_g, 1.0, "never negative");
    assert!((loads[2].braking_g - 0.5 * params.braking / GRAVITY).abs() < 1e-6);
    assert_eq!(loads[0].accel_g, 0.0);
    assert!(
        loads[2].accel_g > 4.0 / 9.81,
        "the next point is a metre on and faster"
    );
    assert_eq!((loads[0].left_m, loads[0].right_m), (5.0, 4.0));
    assert_eq!(loads[3].speed, 41.0);
    assert_eq!(loads[0].turn, -1.0, "the right-hander ahead");
    assert_eq!(loads[3].turn, 0.0, "no corner ahead of the last point");
}

#[test]
fn acceleration_comes_from_the_speed_gain_to_the_next_point() {
    // 10 to 11 m/s over a metre: (121 - 100) / 2 m = 10.5 m/s².
    let mut points = straight(3);
    points[0].speed = 10.0;
    points[1].speed = 11.0;
    points[2].speed = 10.0;
    let want = 10.5 / GRAVITY;
    let open = accelerations(&points, true);
    assert!((open[0] - want).abs() < 1e-6);
    assert_eq!(open[1], 0.0, "slowing is braking, not acceleration");
    assert_eq!(
        open[2], open[1],
        "the last point of an open road repeats the one before"
    );
    // Round a loop the last point looks at the first (10 m/s, a loss), not the one before.
    points[2].speed = 9.0;
    points[0].speed = 11.0;
    assert!((accelerations(&points, false)[2] - (121.0 - 81.0) / 2.0 / GRAVITY).abs() < 1e-6);
    assert_eq!(accelerations(&points[..1], false), vec![0.0]);
}

#[test]
fn the_step_is_the_first_gap_or_one_metre_with_no_gap() {
    let mut points = straight(3);
    points[1].distance = 2.5;
    assert_eq!(point_step(&points), 2.5);
    assert_eq!(point_step(&points[..1]), 1.0);
}

#[test]
fn braking_zones_know_which_way_the_corner_ahead_turns() {
    // A left-hander at point 10 of 600 m: the points within 400 m before it turn
    // left, those further back (and after it) have none ahead.
    let mut points: Vec<AiPoint> = (0..600).map(|i| point(i as f32, 0.0, 0.0, 40.0)).collect();
    points[500].lateral_g = 0.8;
    let turns = corner_turns(&points, true);
    assert_eq!(turns[500], 1.0);
    assert_eq!(turns[101], 1.0);
    assert_eq!(turns[99], 0.0, "more than the lookahead back");
    assert_eq!(turns[501], 0.0, "past the corner of an open road");
    // Round a lap the points past the corner see the next one, here the same corner.
    let lap = corner_turns(&points, false);
    assert_eq!(
        lap[501], 0.0,
        "the corner is over 400 m ahead round the lap"
    );
    assert_eq!(lap[599], 0.0);
    points[10].lateral_g = -0.8;
    let lap = corner_turns(&points, false);
    assert_eq!(lap[599], -1.0, "the start's right-hander is round the loop");
}

#[test]
fn smoothing_spreads_a_spike_round_the_loop_and_keeps_its_total() {
    // A spike at the start spreads one entry either side, the one before it wrapping.
    let smooth = smoothed(&[3.0, 0.0, 0.0, 0.0, 0.0], 1);
    assert_eq!(smooth, vec![1.0, 1.0, 0.0, 0.0, 1.0]);
    // A flat row stays flat; a radius past the loop's size averages everything once.
    assert_eq!(smoothed(&[2.0; 4], 3), vec![2.0; 4]);
    let all = smoothed(&[1.0, 2.0, 3.0], 10);
    assert!(all.iter().all(|v| (v - 2.0).abs() < 1e-12));
    assert!(smoothed(&[], 2).is_empty());
}

#[test]
fn smoothed_open_cuts_the_window_at_the_ends() {
    // The first entry averages itself and its neighbour; nothing comes round from the end.
    let smooth = smoothed_open(&[3.0, 0.0, 0.0, 0.0, 6.0], 1);
    assert_eq!(smooth, vec![1.5, 1.0, 0.0, 2.0, 3.0]);
    assert_eq!(smoothed_open(&[2.0; 4], 10), vec![2.0; 4]);
    assert!(smoothed_open(&[], 2).is_empty());
}
