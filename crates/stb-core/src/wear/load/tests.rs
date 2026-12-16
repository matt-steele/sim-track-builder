//! Unit tests for the tyre loads and their smoothing.

use super::*;
use crate::math::Vec3;

/// An AI point with only the given lateral g and brake set.
fn point(lateral_g: f32, brake: f32) -> AiPoint {
    AiPoint {
        position: Vec3::new(0.0, 0.0, 0.0),
        distance: 0.0,
        speed: 40.0,
        gas: 0.0,
        brake,
        lateral_g,
        radius: 100.0,
        left: 5.0,
        right: 5.0,
        forward: Vec3::new(1.0, 0.0, 0.0),
    }
}

#[test]
fn loads_combine_cornering_and_braking_against_the_most_the_line_allows() {
    // Defaults: 1.1 g of grip, 9 m/s² (0.92 g) of braking, so grip is the most.
    let params = AiParams::default();
    let braking_g = params.braking / GRAVITY;
    let loads = point_loads(
        &[
            point(0.0, 0.0),
            point(-1.1, 0.0),
            point(0.0, 1.0),
            point(0.55, 0.5),
            point(1.1, 1.0),
        ],
        &params,
    );
    assert_eq!(
        loads[0],
        PointLoad {
            load: 0.0,
            braking: 0.0
        }
    );
    assert!((loads[1].load - 1.0).abs() < 1e-6, "either way round");
    assert!((loads[2].load - braking_g / 1.1).abs() < 1e-6);
    assert_eq!(loads[2].braking, 1.0);
    let both = 0.55_f64.hypot(0.5 * braking_g) / 1.1;
    assert!((loads[3].load - both).abs() < 1e-6);
    assert_eq!(loads[4].load, 1.0, "never past 1");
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
