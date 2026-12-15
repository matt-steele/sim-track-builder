//! Unit tests for the parent module.
use std::f64::consts::FRAC_PI_2;

use super::*;
use crate::math::UP;

/// Tolerance for the closed-form results below.
const EPS: f64 = 1e-9;

/// A ray from `from` towards `to`.
fn ray_through(from: Vec3, to: Vec3) -> Ray {
    Ray::new(from, to - from)
}

#[test]
fn ray_normalises_and_walks() {
    // The direction is stored at unit length, and `at` walks along it.
    let r = Ray::new(Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 5.0));
    assert!((r.dir.length() - 1.0).abs() < EPS);
    assert_eq!(r.at(2.0), Vec3::new(1.0, 0.0, 2.0));
}

#[test]
fn hit_plane_finds_ground_and_rejects_parallel_or_behind() {
    // Looking down at the ground from 10 m hits it 10 m away.
    let down = Ray::new(Vec3::new(0.0, 10.0, 0.0), -UP);
    assert!((down.hit_plane(Vec3::default(), UP).unwrap() - 10.0).abs() < EPS);
    // A level ray never meets the ground; a ray pointing up meets it behind.
    let level = Ray::new(Vec3::new(0.0, 10.0, 0.0), Vec3::new(1.0, 0.0, 0.0));
    assert_eq!(level.hit_plane(Vec3::default(), UP), None);
    let up = Ray::new(Vec3::new(0.0, 10.0, 0.0), UP);
    assert_eq!(up.hit_plane(Vec3::default(), UP), None);
}

#[test]
fn hit_sphere_near_far_and_miss() {
    // From outside, the near surface: centre 10 m away, radius 1.
    let r = Ray::new(Vec3::default(), Vec3::new(0.0, 0.0, 1.0));
    let near = r.hit_sphere(Vec3::new(0.0, 0.0, 10.0), 1.0).unwrap();
    assert!((near - 9.0).abs() < EPS);
    // From inside, the far surface.
    let inside = r.hit_sphere(Vec3::default(), 2.0).unwrap();
    assert!((inside - 2.0).abs() < EPS);
    // A miss to the side, and a sphere behind the ray.
    assert_eq!(r.hit_sphere(Vec3::new(5.0, 0.0, 10.0), 1.0), None);
    assert_eq!(r.hit_sphere(Vec3::new(0.0, 0.0, -10.0), 1.0), None);
}

#[test]
fn axis_drag_follows_the_mouse_up_the_axis() {
    // A camera 10 m back looks at a handle at the origin, which moves along Y.
    let cam = Vec3::new(0.0, 0.0, 10.0);
    let grab = ray_through(cam, Vec3::new(0.0, 0.5, 0.0));
    let drag = AxisDrag::begin(Vec3::default(), UP, &grab).unwrap();
    assert_eq!(drag.axis(), UP);
    // Pointing at y = 3 moves the handle 2.5 m from where it was grabbed.
    let moved = drag
        .update(&ray_through(cam, Vec3::new(0.0, 3.0, 0.0)))
        .unwrap();
    assert!((moved - 2.5).abs() < EPS);
    // Pointing back at the grab point gives zero.
    assert!(drag.update(&grab).unwrap().abs() < EPS);
}

#[test]
fn axis_drag_uses_the_point_nearest_the_ray() {
    // Pointing off to the side takes the axis point nearest the ray: for the
    // ray (4t, t, 10 - 10t), the distance to the Y axis is least at t = 200/232.
    let cam = Vec3::new(0.0, 0.0, 10.0);
    let drag = AxisDrag::begin(Vec3::default(), UP, &ray_through(cam, Vec3::default())).unwrap();
    let moved = drag
        .update(&ray_through(cam, Vec3::new(4.0, 1.0, 0.0)))
        .unwrap();
    assert!((moved - 200.0 / 232.0).abs() < EPS);
}

#[test]
fn axis_drag_refuses_a_zero_axis_or_a_ray_along_the_axis() {
    // No axis to drag along, or looking straight down the axis.
    let down = Ray::new(Vec3::new(0.0, 10.0, 0.0), -UP);
    assert_eq!(
        AxisDrag::begin(Vec3::default(), Vec3::default(), &down),
        None
    );
    assert_eq!(AxisDrag::begin(Vec3::default(), UP, &down), None);
    // A drag that began fine gives no answer for a ray along the axis.
    let side = ray_through(Vec3::new(0.0, 0.0, 10.0), Vec3::default());
    let drag = AxisDrag::begin(Vec3::default(), UP, &side).unwrap();
    assert_eq!(drag.update(&down), None);
}

#[test]
fn ring_drag_measures_signed_turns() {
    // Looking down on a ring about Y: grab at +X, then point at -Z.
    let cam = Vec3::new(0.0, 10.0, 0.0);
    let grab = ray_through(cam, Vec3::new(1.0, 0.0, 0.0));
    let drag = RingDrag::begin(Vec3::default(), UP, &grab).unwrap();
    // +X to -Z is a quarter turn counter-clockwise seen from above (+Y).
    let ccw = drag
        .update(&ray_through(cam, Vec3::new(0.0, 0.0, -1.0)))
        .unwrap();
    assert!((ccw - FRAC_PI_2).abs() < EPS);
    // +X to +Z is a quarter turn the other way.
    let cw = drag
        .update(&ray_through(cam, Vec3::new(0.0, 0.0, 2.0)))
        .unwrap();
    assert!((cw + FRAC_PI_2).abs() < EPS);
    // The grab ray itself is no turn.
    assert!(drag.update(&grab).unwrap().abs() < EPS);
}

#[test]
fn ring_drag_refuses_degenerate_input() {
    // A zero axis, a ray through the centre, and a ray parallel to the plane.
    let cam = Vec3::new(0.0, 10.0, 0.0);
    let at_centre = ray_through(cam, Vec3::default());
    let off = ray_through(cam, Vec3::new(1.0, 0.0, 0.0));
    assert_eq!(
        RingDrag::begin(Vec3::default(), Vec3::default(), &off),
        None
    );
    assert_eq!(RingDrag::begin(Vec3::default(), UP, &at_centre), None);
    let drag = RingDrag::begin(Vec3::default(), UP, &off).unwrap();
    let level = Ray::new(cam, Vec3::new(1.0, 0.0, 0.0));
    assert_eq!(drag.update(&level), None);
}

#[test]
fn constraints_share_the_trait() {
    // Both drags can be held as the same trait object by the UI session.
    let cam = Vec3::new(0.0, 0.0, 10.0);
    let r = ray_through(cam, Vec3::new(1.0, 0.0, 0.0));
    let drags: Vec<Box<dyn DragConstraint>> = vec![
        Box::new(AxisDrag::begin(Vec3::default(), UP, &r).unwrap()),
        Box::new(RingDrag::begin(Vec3::default(), Vec3::new(0.0, 0.0, 1.0), &r).unwrap()),
    ];
    for d in &drags {
        assert!(d.update(&r).unwrap().abs() < EPS);
    }
}

#[test]
fn snap_rounds_to_steps_or_passes_through() {
    // Nearest multiple of the step; zero or negative step turns snapping off.
    assert!((snap(1.26, 0.25) - 1.25).abs() < EPS);
    assert!((snap(-0.9, 0.5) + 1.0).abs() < EPS);
    assert_eq!(snap(1.26, 0.0), 1.26);
    assert_eq!(snap(1.26, -1.0), 1.26);
}
