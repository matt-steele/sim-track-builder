//! Unit tests for the parent module.
use super::*;
use crate::math::Vec3;

/// A frame at (`x`, `y`, 0) heading east (+x) with 5 m either side, so its left (`side`) is +z... as `Frame::flat` derives.
fn frame(x: f64, y: f64) -> Frame {
    Frame::flat(
        Vec3 { x, y, z: 0.0 },
        Vec3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        x,
        5.0,
        5.0,
    )
}

#[test]
fn a_spot_over_the_road_gets_the_height_between_the_two_frames() {
    let frames = [frame(0.0, 0.0), frame(100.0, 10.0)];
    let h = road_heights(&frames, false, 50.0, 2.0);
    assert_eq!(h.len(), 1);
    assert!((h[0] - 5.0).abs() < 1e-9);
}

#[test]
fn a_spot_off_the_road_or_past_its_ends_gets_nothing() {
    let frames = [frame(0.0, 0.0), frame(100.0, 10.0)];
    assert!(road_heights(&frames, false, 50.0, 6.0).is_empty());
    assert!(road_heights(&frames, false, 50.0, -6.0).is_empty());
    assert!(road_heights(&frames, false, -1.0, 0.0).is_empty());
    assert!(road_heights(&frames, false, 101.0, 0.0).is_empty());
    assert!(road_heights(&[], false, 0.0, 0.0).is_empty());
}

#[test]
fn a_spot_on_a_shared_edge_counts_one_layer() {
    let frames = [frame(0.0, 0.0), frame(50.0, 4.0), frame(100.0, 8.0)];
    assert_eq!(road_heights(&frames, false, 50.0, 0.0).len(), 1);
}

#[test]
fn banking_lifts_the_side_the_road_rises_towards() {
    let mut a = frame(0.0, 0.0);
    let mut b = frame(100.0, 0.0);
    (a.cross_slope, b.cross_slope) = (0.1, 0.1);
    let side = a.side.z.signum();
    let h = road_heights(&[a, b], false, 50.0, 3.0 * side);
    assert!((h[0] - 0.3).abs() < 1e-9);
}

#[test]
fn a_bridge_over_the_road_gives_two_layers_lowest_first() {
    // A road along x at 0 m, and a deck along z at 6 m crossing it at x = 50.
    let low = [frame(0.0, 0.0), frame(100.0, 0.0)];
    let along_z = |z: f64| {
        Frame::flat(
            Vec3 { x: 50.0, y: 6.0, z },
            Vec3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            z,
            5.0,
            5.0,
        )
    };
    let deck = [along_z(-50.0), along_z(50.0)];
    // Each road is asked alone, as the preview does for the road and the pit lane.
    let mut layers = road_heights(&low, false, 50.0, 0.0);
    layers.extend(road_heights(&deck, false, 50.0, 0.0));
    assert_eq!(layers, [0.0, 6.0]);
}

#[test]
fn a_closed_road_joins_its_last_frame_to_its_first() {
    let square = [
        frame(0.0, 0.0),
        Frame::flat(
            Vec3 {
                x: 100.0,
                y: 0.0,
                z: 0.0,
            },
            Vec3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            100.0,
            5.0,
            5.0,
        ),
        Frame::flat(
            Vec3 {
                x: 100.0,
                y: 0.0,
                z: 100.0,
            },
            Vec3 {
                x: -1.0,
                y: 0.0,
                z: 0.0,
            },
            200.0,
            5.0,
            5.0,
        ),
    ];
    // The closing stretch runs from (100, 100) back to the origin; its middle is on the diagonal.
    assert!(road_heights(&square, false, 50.0, 50.0).is_empty());
    assert_eq!(road_heights(&square, true, 50.0, 50.0), [0.0]);
}
