//! Unit tests for encoding AI points.

use super::*;
use crate::math::Vec3;

/// A still point at `x` along the x axis.
fn point(x: f64) -> AiPoint {
    AiPoint {
        position: Vec3::new(x, 0.0, 0.0),
        distance: x as f32,
        speed: 1.0,
        gas: 0.0,
        brake: 0.0,
        lateral_g: 0.0,
        radius: 1.0,
        left: 1.0,
        right: 1.0,
        forward: Vec3::new(1.0, 0.0, 0.0),
    }
}

/// The segment length written in point `i`'s detail record.
fn length_of(bytes: &[u8], count: usize, i: usize) -> f32 {
    let at = HEADER_BYTES + count * POINT_BYTES + 4 + i * DETAIL_BYTES + 12 * 4;
    f32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
}

#[test]
fn next_wraps_on_a_loop_and_stops_at_an_open_end() {
    assert_eq!(Ends::Closed.next(2, 3), 0);
    assert_eq!(Ends::Open.next(2, 3), 2);
    assert_eq!(Ends::Open.next(0, 3), 1);
}

#[test]
fn the_last_segment_closes_only_a_loop() {
    let points = [point(0.0), point(2.0), point(5.0)];
    let closed = encode(&points, Ends::Closed).unwrap();
    let open = encode(&points, Ends::Open).unwrap();
    assert_eq!(closed.len(), open.len());
    assert_eq!(length_of(&closed, 3, 2), 5.0);
    assert_eq!(length_of(&open, 3, 2), 0.0);
    assert_eq!(length_of(&open, 3, 1), 3.0);
}
