//! Unit tests for the parent module.
use super::*;
use crate::terrain::{Brush, Falloff, GridSpec, brush};

/// Tolerance for hit positions.
const EPS: f64 = 1e-4;

/// A level 101 x 101 grid at 1 m spacing centred on the origin, at `height`.
fn field(height: f64) -> Heightfield {
    let spec = GridSpec {
        origin_x: -50.0,
        origin_z: -50.0,
        spacing_m: 1.0,
        cols: 101,
        rows: 101,
    };
    Heightfield::flat(spec, height).unwrap()
}

#[test]
fn straight_down_hits_the_ground() {
    // From 20 m above (3, 4), looking down at ground 2 m high.
    let hf = field(2.0);
    let r = Ray::new(Vec3::new(3.0, 20.0, 4.0), Vec3::new(0.0, -1.0, 0.0));
    let hit = raycast(&hf, &r, 100.0).unwrap();
    assert!((hit - Vec3::new(3.0, 2.0, 4.0)).length() < EPS);
}

#[test]
fn slanted_ray_finds_the_first_hill() {
    // A hill at x = 0 in the path of a low, level-ish ray hits its near side.
    let mut hf = field(0.0);
    let b = Brush {
        radius_m: 10.0,
        falloff: Falloff::Smooth,
    };
    brush::raise(&mut hf, (50, 50), 8.0, &b).unwrap();
    let r = Ray::new(Vec3::new(-40.0, 4.0, 0.0), Vec3::new(1.0, -0.01, 0.0));
    let hit = raycast(&hf, &r, 200.0).unwrap();
    assert!(
        hit.x < 0.0 && hit.x > -10.0,
        "near side of the hill: {hit:?}"
    );
    assert!((hit.y - hf.sample(hit.x, hit.z)).abs() < EPS);
}

#[test]
fn misses_and_bad_input() {
    // Looking up, too short, starting underground, off the grid, or a bad distance.
    let hf = field(0.0);
    let up = Ray::new(Vec3::new(0.0, 5.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
    assert_eq!(raycast(&hf, &up, 100.0), None);
    let down = Ray::new(Vec3::new(0.0, 5.0, 0.0), Vec3::new(0.0, -1.0, 0.0));
    assert_eq!(raycast(&hf, &down, 4.0), None);
    let under = Ray::new(Vec3::new(0.0, -1.0, 0.0), Vec3::new(0.0, -1.0, 0.0));
    assert_eq!(raycast(&hf, &under, 100.0), None);
    let beside = Ray::new(Vec3::new(80.0, 5.0, 0.0), Vec3::new(0.0, -1.0, 0.0));
    assert_eq!(raycast(&hf, &beside, 100.0), None);
    assert_eq!(raycast(&hf, &down, 0.0), None);
    assert_eq!(raycast(&hf, &down, f64::INFINITY), None);
}

#[test]
fn very_long_rays_are_capped() {
    // A ray far longer than the step cap still finds the ground (the step grows).
    let hf = field(0.0);
    let r = Ray::new(Vec3::new(0.0, 1000.0, 0.0), Vec3::new(0.0, -1.0, 0.0));
    let hit = raycast(&hf, &r, 1e7).unwrap();
    assert!(hit.y.abs() < 1.0);
}
