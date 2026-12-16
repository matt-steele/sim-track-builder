//! Unit tests for the parent module.
use super::*;
use crate::math::Vec3;
use crate::track::Frame;

/// A straight loop along +X with frames every metre, 10 m long.
fn line() -> Centreline {
    let frames = (0..10)
        .map(|i| {
            let d = f64::from(i);
            Frame::flat(
                Vec3::new(d, 0.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                d,
                5.0,
                5.0,
            )
        })
        .collect();
    Centreline::new(frames, 10.0).unwrap()
}

#[test]
fn frames_go_in_at_the_distances_in_order() {
    let added = line().with_frames_at(&[3.25, 12.5, -0.5]);
    // 12.5 wraps to 2.5 and -0.5 to 9.5; ten frames become thirteen, in order.
    assert_eq!(added.len(), 13);
    let at: Vec<f64> = added.frames().iter().map(|f| f.distance).collect();
    assert!(at.windows(2).all(|w| w[0] < w[1]));
    let new = added.frames().iter().find(|f| f.distance == 3.25).unwrap();
    assert!((new.position.x - 3.25).abs() < 1e-12);
    assert_eq!(added.length(), 10.0);
}

#[test]
fn a_distance_on_or_beside_a_frame_adds_nothing() {
    let plain = line();
    let same = plain.with_frames_at(&[4.0, 4.0005, 10.0, 9.9995]);
    assert_eq!(same, plain);
}
