//! Unit tests for the speed profile.

use super::*;

/// Default parameters with a 50 m/s top speed, for easy numbers.
fn params() -> AiParams {
    AiParams {
        max_speed: 50.0,
        ..AiParams::default()
    }
}

#[test]
fn a_straight_loop_runs_at_top_speed() {
    // No corners: every point is limited only by the top speed.
    let speeds = speed_profile(&[10_000.0; 8], 5.0, &params());
    assert!(speeds.iter().all(|s| (s - 50.0).abs() < 1e-9));
}

#[test]
fn grip_limits_a_tight_corner() {
    // A 20 m radius at 1.1 g allows sqrt(9.81 * 1.1 * 20) = 14.69 m/s.
    let mut radii = vec![10_000.0; 40];
    radii[20] = 20.0;
    let speeds = speed_profile(&radii, 5.0, &params());
    assert!((speeds[20] - (9.81_f64 * 1.1 * 20.0).sqrt()).abs() < 1e-9);
}

#[test]
fn braking_and_acceleration_ramp_into_and_out_of_the_corner() {
    // Speed rises with distance from the corner no faster than the limits allow.
    let mut radii = vec![10_000.0; 40];
    radii[20] = 20.0;
    let p = params();
    let speeds = speed_profile(&radii, 5.0, &p);
    for i in 0..40 {
        let (a, b) = (speeds[i], speeds[(i + 1) % 40]);
        assert!(
            b * b - a * a <= 2.0 * p.acceleration * 5.0 + 1e-6,
            "accel at {i}"
        );
        assert!(
            a * a - b * b <= 2.0 * p.braking * 5.0 + 1e-6,
            "brake at {i}"
        );
    }
    assert!(speeds[19] > speeds[20] && speeds[21] > speeds[20]);
}

#[test]
fn limits_carry_across_the_start_line() {
    // A corner at index 0 slows the points just before the end of the list too.
    let mut radii = vec![10_000.0; 40];
    radii[0] = 20.0;
    let speeds = speed_profile(&radii, 5.0, &params());
    assert!(speeds[39] < 50.0 && speeds[1] < 50.0);
}
