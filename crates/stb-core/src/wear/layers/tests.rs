//! Unit tests for the wear layers across the road.

use super::*;

/// A point at `speed` with no load, a left corner ahead and 5 m of road either side.
fn idle(speed: f64) -> PointLoad {
    PointLoad {
        cornering_g: 0.0,
        braking_g: 0.0,
        accel_g: 0.0,
        speed,
        turn: 1.0,
        left_m: 5.0,
        right_m: 5.0,
    }
}

/// The default AI settings: 1.1 g of grip and 9 m/s² of braking.
fn params() -> AiParams {
    AiParams::default()
}

#[test]
fn ramp_gate_and_bell_have_their_shapes() {
    assert_eq!(ramp(0.5, 0.7, 1.1), 0.0);
    assert!((ramp(0.9, 0.7, 1.1) - 0.5).abs() < 1e-12);
    assert_eq!(ramp(2.0, 0.7, 1.1), 1.0);
    assert_eq!(
        ramp(0.8, 0.7, 0.7),
        1.0,
        "past a threshold that is also the top"
    );
    assert_eq!(gauss(0.0, 1.0), 1.0);
    assert!((gauss(1.0, 1.0) - (-0.5_f64).exp()).abs() < 1e-12);
}

#[test]
fn a_faster_point_leaves_a_tighter_mark() {
    assert_eq!(slowness(FAST_SPEED_MPS), 0.0);
    assert_eq!(slowness(SLOW_SPEED_MPS), 1.0);
    let fast = Layers::new(&idle(70.0), 0.0, 0.0, &params());
    let slow = Layers::new(&idle(10.0), 0.0, 0.0, &params());
    assert!((fast.corner_spread_m - CORNER_SPREAD_FAST_M).abs() < 1e-12);
    assert!((slow.corner_spread_m - CORNER_SPREAD_SLOW_M).abs() < 1e-12);
    // Braking is 2x the corner's spread fast and 3x slow; the throttle's is 1.5x.
    assert!((fast.brake_spread_m - 2.0 * fast.corner_spread_m).abs() < 1e-12);
    assert!((slow.brake_spread_m - 3.0 * slow.corner_spread_m).abs() < 1e-12);
    assert!((fast.throttle_spread_m - 1.5 * fast.corner_spread_m).abs() < 1e-12);
}

#[test]
fn a_layer_wears_only_past_its_threshold_and_grows_to_the_most_the_line_allows() {
    let at = |cornering_g: f64, braking_g: f64, accel_g: f64| {
        let load = PointLoad {
            cornering_g,
            braking_g,
            accel_g,
            ..idle(40.0)
        };
        // The point is inside a braking and throttle zone whenever it is over the threshold.
        let brake = f64::from(u8::from(braking_g > BRAKING_THRESHOLD_G));
        let throttle = f64::from(u8::from(accel_g > THROTTLE_THRESHOLD_G));
        Layers::new(&load, brake, throttle, &params())
    };
    assert_eq!(at(0.7, 0.0, 0.0).corner, 0.0);
    assert!((at(0.9, 0.0, 0.0).corner - 0.5).abs() < 1e-12);
    assert_eq!(at(1.1, 0.0, 0.0).corner, 1.0);
    assert_eq!(at(0.0, 0.6, 0.0).brake, 0.0);
    let full = at(0.0, params().braking / GRAVITY, 0.0).brake;
    assert!((full - 1.0).abs() < 1e-12);
    let just = at(0.0, 0.71, 0.0).brake;
    assert!(just > 0.5 && just < 0.6, "{just}");
    assert_eq!(at(0.0, 0.0, 0.39).throttle, 0.0);
    assert!((at(0.0, 0.0, THROTTLE_FULL_G).throttle - THROTTLE_WEIGHT).abs() < 1e-12);
}

#[test]
fn the_tail_runs_from_the_entry_edge_towards_the_inside_and_never_shorter_than_the_minimum() {
    // A 10 m road, the line on its centre, a left corner: the entry edge is the right
    // one, 5 m away, and the tail ends at two thirds of 10 m from it: 1.67 m to the left.
    let centred = Layers::new(&idle(40.0), 1.0, 0.0, &params());
    assert!(
        (centred.tail_m - MIN_TAIL_M).abs() < 1e-12,
        "the 4 m minimum"
    );
    // A 30 m road: 20 m from the entry edge, so 20 - 5 = 15 m from the line.
    let wide = PointLoad {
        left_m: 15.0,
        right_m: 15.0,
        ..idle(40.0)
    };
    assert!((Layers::new(&wide, 1.0, 0.0, &params()).tail_m - 5.0).abs() < 1e-12);
    // A right corner measures from the left edge, and no corner ahead has no tail.
    let right = PointLoad {
        turn: -1.0,
        left_m: 2.0,
        right_m: 28.0,
        ..idle(40.0)
    };
    let layers = Layers::new(&right, 1.0, 0.0, &params());
    assert!((layers.tail_m - (TAIL_FRACTION * 30.0 - 2.0)).abs() < 1e-12);
    assert_eq!(layers.inside, -1.0);
    let none = PointLoad {
        turn: 0.0,
        ..idle(40.0)
    };
    assert_eq!(Layers::new(&none, 1.0, 0.0, &params()).tail_m, 0.0);
}

#[test]
fn density_is_a_bell_on_the_line_with_braking_trailing_to_the_inside() {
    let layers = Layers {
        corner: 0.0,
        corner_spread_m: 1.0,
        brake: 1.0,
        brake_spread_m: 2.0,
        tail_m: 12.0,
        inside: 1.0,
        throttle: 0.0,
        throttle_spread_m: 1.5,
    };
    // On the line, full; the bell either side is symmetric on the entry side.
    assert_eq!(layers.density(0.0), 1.0);
    assert!(layers.density(-2.0) < layers.density(-1.0));
    // Towards the inside the tail outlasts the bell and ends at tail_m.
    let tail_at_6 = TAIL_PEAK * 0.25;
    assert!(
        (layers.density(6.0) - tail_at_6).abs() < 1e-12,
        "half way down the tail"
    );
    assert!(layers.density(6.0) > layers.density(-6.0));
    assert_eq!(
        layers.density(12.0),
        gauss(12.0, 2.0),
        "the bell alone past its end"
    );
    // Nothing is added past the reach.
    assert!(layers.density(layers.reach_m() + 0.1) < 0.002);
}

#[test]
fn layers_add_and_are_capped_at_one() {
    let layers = Layers {
        corner: 0.8,
        corner_spread_m: 1.0,
        brake: 0.8,
        brake_spread_m: 1.0,
        tail_m: 0.0,
        inside: 0.0,
        throttle: 0.0,
        throttle_spread_m: 1.0,
    };
    assert_eq!(layers.density(0.0), 1.0);
    let corner_only = Layers {
        brake: 0.0,
        ..layers
    };
    assert!((corner_only.density(0.0) - 0.8).abs() < 1e-12);
    let throttle = Layers {
        corner: 0.0,
        brake: 0.0,
        throttle: 0.7,
        ..layers
    };
    assert!((throttle.density(0.0) - 0.7).abs() < 1e-12);
}

#[test]
fn reach_covers_the_widest_spread_and_the_tail() {
    let layers = Layers::new(&idle(10.0), 1.0, 1.0, &params());
    let widest = layers.brake_spread_m * REACH_SPREADS;
    assert!((layers.reach_m() - widest.max(layers.tail_m)).abs() < 1e-12);
    let long_tail = Layers {
        tail_m: 100.0,
        ..layers
    };
    assert_eq!(long_tail.reach_m(), 100.0);
}

#[test]
fn mixing_blends_strengths_and_takes_the_inside_from_the_nearer_end() {
    let a = Layers::new(&idle(40.0), 1.0, 0.0, &params());
    let b = Layers {
        corner: 1.0,
        brake: 0.0,
        inside: -1.0,
        ..a
    };
    let mid = a.mix(&b, 0.25);
    assert!((mid.corner - 0.25).abs() < 1e-12);
    assert!((mid.brake - 0.75 * a.brake).abs() < 1e-12);
    assert_eq!(mid.inside, 1.0);
    assert_eq!(a.mix(&b, 0.75).inside, -1.0);
    assert_eq!(a.mix(&b, 0.0), a);
}

#[test]
fn a_steady_straight_has_no_layers_and_a_hard_corner_has_a_cornering_layer() {
    let hard = PointLoad {
        cornering_g: 1.1,
        ..idle(30.0)
    };
    let layers = point_layers(&vec![idle(50.0); 20], &params(), false);
    assert!(
        layers
            .iter()
            .all(|l| l.corner == 0.0 && l.brake == 0.0 && l.throttle == 0.0)
    );
    // Smoothing over 30 m at 1.6 m spacing is 9 points either side: a 3 point corner
    // in 20 is spread but still there, and an open road is smoothed the same.
    let mut loads = vec![idle(30.0); 20];
    loads[10] = hard;
    for open in [false, true] {
        let layers = point_layers(&loads, &params(), open);
        assert_eq!(layers.len(), 20);
        assert!(
            layers[10].corner == 0.0,
            "smoothed under the 0.7 g threshold"
        );
    }
    let corner = vec![hard; 20];
    assert!((point_layers(&corner, &params(), true)[10].corner - 1.0).abs() < 1e-12);
}

#[test]
fn braking_and_acceleration_zones_come_from_the_loads_with_gradual_ends() {
    // A 4 point stop in 40 points, stretched 1 point each end; throttle on the last 15.
    let mut loads = vec![idle(40.0); 40];
    for l in &mut loads[10..14] {
        l.braking_g = 0.9;
    }
    for l in &mut loads[25..40] {
        l.accel_g = 0.5;
    }
    let layers = point_layers(&loads, &params(), true);
    assert!(layers[11].brake > layers[10].brake, "darkest mid-zone");
    assert!(layers[9].brake > 0.0, "the stretched end before the stop");
    assert_eq!(layers[7].brake, 0.0);
    assert!(layers[35].throttle > 0.0 && layers[2].throttle == 0.0);
}

#[test]
fn a_zone_is_stretched_each_end_and_peaks_in_the_middle() {
    // A 20 entry run in 60 stretches by 7 each end: 34 entries, sine squared.
    let mut values = vec![0.0; 60];
    for v in &mut values[20..40] {
        *v = 1.0;
    }
    let zone = zone_envelope(&values, 0.5, true);
    assert_eq!(zone[12], 0.0);
    assert!(zone[13] > 0.0 && zone[13] < 0.01, "a gentle start");
    assert!(
        zone[20] > 0.2 && zone[20] < 0.5,
        "still rising at the threshold"
    );
    assert!(zone[29] > 0.99 && zone[30] > 0.99, "darkest in the middle");
    assert!(zone[46] > 0.0 && zone[47] == 0.0);
    // Two zones whose stretched ends overlap keep the larger weight at each entry.
    let mut two = vec![0.0; 40];
    two[10] = 1.0;
    two[12] = 1.0;
    let overlap = zone_envelope(&two, 0.5, true);
    assert!(overlap[10] > 0.0 && overlap[12] > 0.0);
}

#[test]
fn zones_wrap_round_a_loop_but_are_cut_off_on_an_open_road() {
    // A zone over the start line: round a loop its tail fades in at the end of the list.
    let mut values = vec![0.0; 40];
    for v in &mut values[..10] {
        *v = 1.0;
    }
    let lap = zone_envelope(&values, 0.5, false);
    assert!(
        lap[39] > 0.0,
        "the stretched start comes in before the line"
    );
    assert!(lap[4] > 0.9);
    // An open road has nothing before its first entry, so the zone is cut there.
    let road = zone_envelope(&values, 0.5, true);
    assert_eq!(road[39], 0.0);
    assert!(road[0] > 0.0 && road[0] < road[4]);
    // Every entry above the threshold is one zone with no ends; none above is clear.
    assert_eq!(zone_envelope(&[1.0; 5], 0.5, false), vec![1.0; 5]);
    assert_eq!(zone_envelope(&[0.0; 5], 0.5, false), vec![0.0; 5]);
    assert!(zone_envelope(&[], 0.5, false).is_empty());
}
