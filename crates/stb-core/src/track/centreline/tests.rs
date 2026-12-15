//! Unit tests for the parent module.
use super::*;
use crate::track::{CentrelineSource, OvalSpec, Turn};

/// A frame heading +X at the origin, 7 m either side.
fn frame() -> Frame {
    Frame::flat(Vec3::default(), Vec3::new(5.0, 0.0, 0.0), 0.0, 7.0, 7.0)
}

#[test]
fn flat_frame_has_unit_orthogonal_axes() {
    // Heading +X, the side vector is UP × X = -Z.
    let f = frame();
    assert_eq!(f.forward, Vec3::new(1.0, 0.0, 0.0));
    assert_eq!(f.side, Vec3::new(0.0, 0.0, -1.0));
    assert_eq!(f.forward.dot(f.side), 0.0);
}

#[test]
fn point_at_and_width() {
    // Positive lateral offsets go towards the side vector.
    let f = frame();
    assert_eq!(f.point_at(3.0), Vec3::new(0.0, 0.0, -3.0));
    assert_eq!(f.width(), 14.0);
}

#[test]
fn loop_accessors_wrap() {
    // Indexing past the end wraps to the first frame.
    let a = frame();
    let b = Frame::flat(
        Vec3::new(9.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        9.0,
        6.0,
        8.0,
    );
    let line = Centreline::new(vec![a, b], 18.0).unwrap();
    assert_eq!(
        (line.len(), line.is_empty(), line.length()),
        (2, false, 18.0)
    );
    assert_eq!(line.frames().len(), 2);
    assert_eq!(line.wrapped(2), &a);
    assert_eq!(line.wrapped(3), &b);
    assert_eq!(line.mean_width(), 14.0);
}

#[test]
fn refuses_empty_loops_and_bad_lengths() {
    // No frames, or a length that is not a positive number, is an error.
    assert_eq!(Centreline::new(vec![], 10.0), Err(CentrelineError::Empty));
    for length in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(
            Centreline::new(vec![frame()], length),
            Err(CentrelineError::BadLength)
        );
    }
    assert!(CentrelineError::Empty.to_string().contains("no samples"));
    assert!(CentrelineError::BadLength.to_string().contains("positive"));
    assert!(CentrelineError::BadDistances.to_string().contains("rise"));
}

#[test]
fn sample_at_interpolates_and_wraps() {
    // A square-ish 4-sample loop of length 40: halfway between samples is the midpoint.
    let at = |i: usize, x: f64, z: f64| {
        Frame::flat(
            Vec3::new(x, 0.0, z),
            Vec3::new(1.0, 0.0, 0.0),
            i as f64 * 10.0,
            5.0,
            5.0,
        )
    };
    let line = Centreline::new(
        vec![
            at(0, 0.0, 0.0),
            at(1, 10.0, 0.0),
            at(2, 20.0, 0.0),
            at(3, 30.0, 0.0),
        ],
        40.0,
    )
    .unwrap();
    assert_eq!(line.sample_at(5.0).position, Vec3::new(5.0, 0.0, 0.0));
    assert_eq!(line.sample_at(5.0).distance, 5.0);
    // Between the last sample and the first, the loop closes (here back through x = 40 -> 0 lerp).
    assert_eq!(line.sample_at(35.0).position, Vec3::new(15.0, 0.0, 0.0));
    // Negative distances wrap: -10 is 30 m into the lap.
    assert_eq!(line.sample_at(-10.0), line.sample_at(30.0));
    assert_eq!(line.sample_at(41.0).distance, 1.0);
    assert_eq!(line.sample_at(0.0).half_width_left, 5.0);
}

#[test]
fn refuses_unordered_distances() {
    // First distance not 0, a backwards step, or a distance at the lap length are all refused.
    let at = |d: f64| Frame::flat(Vec3::default(), Vec3::new(1.0, 0.0, 0.0), d, 5.0, 5.0);
    for distances in [[1.0, 2.0], [0.0, 0.0 - 1.0], [0.0, 10.0]] {
        let frames = distances.iter().map(|&d| at(d)).collect();
        assert_eq!(
            Centreline::new(frames, 10.0),
            Err(CentrelineError::BadDistances)
        );
    }
    assert!(Centreline::new(vec![at(0.0), at(0.0), at(9.0)], 10.0).is_ok());
}

#[test]
fn max_heading_change_is_zero_on_straights_and_grows_round_a_bend() {
    // Four samples: straight for 20 m, then a 90 degree turn at the end.
    let at = |d: f64, dir: Vec3| Frame::flat(Vec3::new(d, 0.0, 0.0), dir, d, 5.0, 5.0);
    let east = Vec3::new(1.0, 0.0, 0.0);
    let line = Centreline::new(
        vec![
            at(0.0, east),
            at(10.0, east),
            at(20.0, east),
            at(30.0, Vec3::new(0.0, 0.0, 1.0)),
        ],
        40.0,
    )
    .unwrap();
    assert_eq!(line.max_heading_change(0.0, 20.0), 0.0);
    assert!((line.max_heading_change(0.0, 30.0) - std::f64::consts::FRAC_PI_2).abs() < 1e-9);
    // A stretch that wraps past the lap end includes the first samples again.
    assert!(line.max_heading_change(35.0, 45.0) > 0.0);
}

#[test]
fn min_turn_radius_is_infinite_on_a_straight_and_finite_round_a_bend() {
    // Four samples 10 m apart: a 90 degree turn at the end gives a radius of 10 / (pi/2).
    let at = |d: f64, dir: Vec3| Frame::flat(Vec3::new(d, 0.0, 0.0), dir, d, 5.0, 5.0);
    let east = Vec3::new(1.0, 0.0, 0.0);
    let straight = Centreline::new(vec![at(0.0, east), at(10.0, east)], 20.0).unwrap();
    assert_eq!(straight.min_turn_radius(), f64::INFINITY);
    let bend = Centreline::new(
        vec![
            at(0.0, east),
            at(10.0, east),
            at(20.0, Vec3::new(0.0, 0.0, 1.0)),
        ],
        30.0,
    )
    .unwrap();
    assert!((bend.min_turn_radius() - 10.0 / std::f64::consts::FRAC_PI_2).abs() < 1e-9);
}

#[test]
fn signed_area_flips_with_direction() {
    // The same oval turning each way has opposite signs and equal size (two straights of
    // 100 m plus a 50 m radius circle: area about 100 * 100 + pi * 50^2, doubled).
    let area = |turn| {
        OvalSpec {
            straight_m: 100.0,
            radius_m: 50.0,
            turn,
            ..OvalSpec::default()
        }
        .centreline()
        .unwrap()
        .signed_area_xz()
    };
    let (left, right) = (area(Turn::Left), area(Turn::Right));
    assert!((left + right).abs() < 1e-6, "{left} {right}");
    let expected = 2.0 * (100.0 * 100.0 + std::f64::consts::PI * 50.0 * 50.0);
    assert!((left.abs() - expected).abs() / expected < 0.01, "{left}");
}

#[test]
fn signed_area_is_positive_for_a_clockwise_lap_on_the_map() {
    // Going +X, then +Z (down the page), then back is clockwise on a map with Z down.
    let corners = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)];
    let frames = corners
        .iter()
        .enumerate()
        .map(|(i, &(x, z))| {
            Frame::flat(
                Vec3::new(x, 0.0, z),
                Vec3::new(1.0, 0.0, 0.0),
                10.0 * i as f64,
                5.0,
                5.0,
            )
        })
        .collect();
    let square = Centreline::new(frames, 40.0).unwrap();
    assert!((square.signed_area_xz() - 200.0).abs() < 1e-9);
}

#[test]
fn banking_raises_the_side_and_tilts_the_normal() {
    // A 10% bank towards the side: 3 m out is 0.3 m up, and the normal leans away.
    let f = frame().with_cross_slope(0.1);
    let p = f.point_at(3.0);
    assert!((p - Vec3::new(0.0, 0.3, -3.0)).length() < 1e-12);
    assert_eq!(f.across(), Vec3::new(0.0, 0.1, -1.0));
    let n = f.normal();
    assert!((n.length() - 1.0).abs() < 1e-12);
    assert!(n.y > 0.99 && n.z > 0.0);
    // A level frame's normal is straight up.
    assert_eq!(frame().normal(), UP);
}

#[test]
fn sampling_blends_the_banking_and_3d_length_counts_climbs() {
    // Two frames, the second banked and 3 m higher, 4 m apart in plan on an 8 m lap.
    let a = frame();
    let mut b = Frame::flat(
        Vec3::new(4.0, 3.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        4.0,
        7.0,
        7.0,
    )
    .with_cross_slope(0.2);
    let line = Centreline::new(vec![a, b], 8.0).unwrap();
    assert!((line.sample_at(2.0).cross_slope - 0.1).abs() < 1e-12);
    // Up 3 m over 4 m and back down: two 5 m steps.
    assert!((line.length_3d() - 10.0).abs() < 1e-12);
    // Level, the 3D length is the plan length.
    b.position.y = 0.0;
    let level = Centreline::new(vec![a, b], 8.0).unwrap();
    assert!((level.length_3d() - 8.0).abs() < 1e-12);
    assert_eq!(level.next_distance(0), 4.0);
    assert_eq!(level.next_distance(1), 8.0);
}

#[test]
fn ground_points_bank_on_the_road_and_level_off_beyond_it() {
    // A 10% bank on a 7 m half-width road: the edge is 0.7 m up, and grass 10 m out stays there.
    let f = frame().with_cross_slope(0.1);
    assert!((f.ground_point(3.0) - f.point_at(3.0)).length() < 1e-12);
    assert!((f.ground_point(10.0).y - 0.7).abs() < 1e-12);
    assert!((f.ground_point(-10.0).y + 0.7).abs() < 1e-12);
    assert_eq!(f.ground_point(-10.0).z, 10.0);
}

#[test]
fn heading_ignores_the_climb() {
    // A frame climbing 45° along +X still heads +X on the map.
    let f = Frame::flat(Vec3::default(), Vec3::new(1.0, 1.0, 0.0), 0.0, 5.0, 5.0);
    assert!((f.heading() - Vec3::new(1.0, 0.0, 0.0)).length() < 1e-12);
}

/// A 2% fall to the right, as a cross-section (+2% at the left edge, −2% at the right).
fn falls_right() -> crate::surface::CrossProfile {
    use crate::surface::{Pivot, ProfileCurve, ProfilePreset};
    ProfileCurve::new(&ProfilePreset::CamberRight.points(), Pivot::LeftEdge)
        .unwrap()
        .columns()
}

#[test]
fn profiles_shape_the_surface_from_the_centre() {
    // Pinned at the left edge, the shape is recentred so the centre stays put.
    let f = frame().with_profile(falls_right());
    assert_eq!(f.profile.value(0.0), 0.0);
    let half = f.half_width_left;
    // Left edge 4% of the half-width above the centre, the right edge as far below.
    assert!((f.point_at(half).y - f.position.y - 0.04 * half).abs() < 1e-9);
    assert!((f.point_at(-half).y - f.position.y + 0.04 * half).abs() < 1e-9);
    // On the ground beyond the edge the height holds.
    assert!((f.ground_point(half + 3.0).y - f.point_at(half).y).abs() < 1e-9);
}

#[test]
fn normals_follow_the_profile_on_the_road_and_level_off_beyond_it() {
    // Rising 4% towards the left: the normal leans right (away from `side`).
    let f = frame().with_profile(falls_right());
    let n = f.normal_at(0.5);
    assert!(n.dot(f.side) < 0.0);
    assert!((n.length() - 1.0).abs() < 1e-12);
    // Past the edge the ground is level: the normal is straight up.
    let beyond = f.normal_at(f.half_width_left + 1.0);
    assert!(beyond.dot(f.side).abs() < 1e-12);
    // A flat frame's normal is the same everywhere.
    assert_eq!(frame().normal_at(1.0), frame().normal());
}

#[test]
fn sampling_blends_the_profile() {
    // Halfway between a flat and a profiled frame the shape is halfway too.
    let a = frame();
    let mut b = frame().with_profile(falls_right());
    b.distance = 10.0;
    b.position = a.position + a.forward * 10.0;
    let line = Centreline::new(vec![a, b], 20.0).unwrap();
    let mid = line.sample_at(5.0);
    let expected = b.profile.value(-1.0) / 2.0;
    assert!((mid.profile.value(-1.0) - expected).abs() < 1e-12);
}
