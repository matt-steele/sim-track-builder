//! Unit tests for the open pit lane line.

use super::*;
use crate::acdata::read_fast_lane;
use crate::math::Vec3;

/// Half width of the test paths, metres.
const HALF_M: f64 = 5.0;

/// A straight path along +x, `length` metres, with frames every `step` metres.
fn straight(length: f64, step: f64) -> Vec<Frame> {
    let count = (length / step) as usize;
    (0..=count)
        .map(|i| {
            let d = i as f64 * step;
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
fn an_open_line_has_a_point_at_each_end() {
    let path = straight(100.0, 10.0);
    let bytes = write_pit_lane(&path, &AiParams::default(), None).unwrap();
    let points = read_fast_lane(&bytes).unwrap();
    assert_eq!(points.len(), 51);
    assert!(points[0].position.x.abs() < 1e-6);
    assert!((points[50].position.x - 100.0).abs() < 1e-4);
    assert!((points[50].distance - 100.0).abs() < 1e-4);
    assert!(points.iter().all(|p| (p.left - 5.0).abs() < 1e-6));
}

#[test]
fn the_limiter_holds_its_stretch_to_the_limit() {
    let path = straight(400.0, 1.0);
    let limit = SpeedLimit {
        from_m: 100.0,
        to_m: 300.0,
        speed: 16.0,
    };
    let points =
        read_fast_lane(&write_pit_lane(&path, &AiParams::default(), Some(limit)).unwrap()).unwrap();
    for p in &points {
        let d = f64::from(p.distance);
        if (100.0..=300.0).contains(&d) {
            assert!((f64::from(p.speed) - 16.0).abs() < 1e-3, "{d}: {}", p.speed);
        }
    }
    assert!(f64::from(points[0].speed) > 16.0);
    assert!(points.iter().any(|p| p.brake > 0.0) && points.iter().any(|p| p.gas > 0.0));
}

#[test]
fn frame_at_reads_between_frames() {
    let path = straight(10.0, 5.0);
    let mid = frame_at(&path, 2.5);
    assert!((mid.position.x - 2.5).abs() < 1e-12);
    assert!((mid.forward.x - 1.0).abs() < 1e-12);
    // Past the end it holds the last frame; repeated frames do not divide by zero.
    assert!((frame_at(&path, 99.0).position.x - 10.0).abs() < 1e-12);
    let doubled = [path[0], path[0], path[1]];
    assert!(frame_at(&doubled, 0.0).position.x.abs() < 1e-12);
}

#[test]
fn bad_paths_and_params_are_refused() {
    let params = AiParams::default();
    assert_eq!(write_pit_lane(&[], &params, None), Err(AiError::BadParams));
    let path = straight(10.0, 5.0);
    assert_eq!(
        write_pit_lane(&path[..1], &params, None),
        Err(AiError::BadParams)
    );
    let still = [path[0], path[0]];
    assert_eq!(
        write_pit_lane(&still, &params, None),
        Err(AiError::BadParams)
    );
    let bad = AiParams {
        spacing_m: 0.0,
        ..params
    };
    assert_eq!(write_pit_lane(&path, &bad, None), Err(AiError::BadParams));
    let tiny = AiParams {
        spacing_m: 1e-6,
        ..params
    };
    assert_eq!(write_pit_lane(&path, &tiny, None), Err(AiError::BadParams));
}
