//! Unit tests for replay camera placement.

use super::*;
use crate::track::{CentrelineSource, OvalSpec};

/// A 1.2 km-ish oval.
fn line() -> Centreline {
    OvalSpec {
        straight_m: 400.0,
        radius_m: 100.0,
        ..OvalSpec::default()
    }
    .centreline()
    .unwrap()
}

#[test]
fn the_count_follows_the_lap_length_within_limits() {
    let plan = CameraPlan::default();
    assert_eq!(plan.count_for(1000.0), 4);
    assert_eq!(plan.count_for(2500.0), 10);
    assert_eq!(plan.count_for(10.0), plan.min_count);
    assert_eq!(plan.count_for(100_000.0), plan.max_count);
    assert_eq!(plan.count_for(f64::NAN), plan.min_count);
}

#[test]
fn refuses_unusable_plans() {
    let bad = |f: fn(&mut CameraPlan)| {
        let mut plan = CameraPlan::default();
        f(&mut plan);
        plan.validate().is_err()
    };
    assert!(CameraPlan::default().validate().is_ok());
    assert!(bad(|p| p.spacing_m = 0.0));
    assert!(bad(|p| p.fov_deg = 180.0));
    assert!(bad(|p| p.fov_deg = f64::NAN));
    assert!(bad(|p| p.offset_m = -1.0));
    assert!(bad(|p| p.height_m = f64::INFINITY));
    assert!(bad(|p| p.min_count = 0));
    assert!(bad(|p| p.min_count = 30));
    assert!(
        plan_cameras(
            &line(),
            &CameraPlan {
                spacing_m: -5.0,
                ..CameraPlan::default()
            }
        )
        .is_err()
    );
}

#[test]
fn spans_tile_the_lap_without_gaps() {
    let cameras = plan_cameras(&line(), &CameraPlan::default()).unwrap();
    assert!(cameras.len() >= 4);
    assert!(cameras[0].in_point.abs() < 1e-12);
    for pair in cameras.windows(2) {
        assert!((pair[0].out_point - pair[1].in_point).abs() < 1e-12);
    }
    assert!((cameras.last().unwrap().out_point - 1.0).abs() < 1e-12);
    assert_eq!(cameras[2].name, "3");
}

#[test]
fn cameras_stand_beside_the_road_on_alternating_sides() {
    let road = line();
    let plan = CameraPlan::default();
    let cameras = plan_cameras(&road, &plan).unwrap();
    for (index, camera) in cameras.iter().enumerate() {
        // The frame nearest the camera tells which side of the road it is on and how far.
        let frame = road.sample_at(
            (camera.in_point + (camera.out_point - camera.in_point) * STAND_FRACTION)
                * road.length(),
        );
        let across = (camera.position - frame.position).dot(frame.side);
        if index.is_multiple_of(2) {
            assert!((across - (frame.half_width_left + plan.offset_m)).abs() < 1e-9);
        } else {
            assert!((across + (frame.half_width_right + plan.offset_m)).abs() < 1e-9);
        }
        assert!((camera.position.y - frame.position.y - plan.height_m).abs() < 1e-9);
    }
}

#[test]
fn cameras_look_along_their_span_with_a_level_up() {
    let road = line();
    for camera in plan_cameras(&road, &CameraPlan::default()).unwrap() {
        assert!((camera.forward.length() - 1.0).abs() < 1e-9);
        assert!((camera.up.length() - 1.0).abs() < 1e-9);
        assert!(camera.up.dot(camera.forward).abs() < 1e-9);
        assert!(camera.up.y > 0.0);
        // It aims at the road: following the view reaches the aim point on the centreline.
        let aim = road.sample_at(
            (camera.in_point + (camera.out_point - camera.in_point) * AIM_FRACTION) * road.length(),
        );
        let to_aim = (aim.position - camera.position).normalized();
        assert!((to_aim - camera.forward).length() < 1e-9);
    }
}

#[test]
fn up_for_squares_up_to_the_view() {
    let up = up_for(Vec3::new(0.0, -0.6, 0.8));
    assert!(up.dot(Vec3::new(0.0, -0.6, 0.8)).abs() < 1e-12);
    assert!(up.y > 0.0);
}
