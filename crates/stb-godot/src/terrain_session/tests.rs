//! Unit tests for the parent module.
use super::*;

/// Map edges of a straight road 200 m east from the origin, 10 m wide (y south, so left is -y).
fn edges() -> (Vec<[f32; 2]>, Vec<[f32; 2]>) {
    let xs = (0..=20).map(|i| i as f32 * 10.0);
    let left = xs.clone().map(|x| [x, -5.0]).collect();
    let right = xs.map(|x| [x, 5.0]).collect();
    (left, right)
}

/// A session with the straight road set.
fn session() -> TerrainSession {
    let (l, r) = edges();
    let mut s = TerrainSession::default();
    s.set_road(&l, &r, false).unwrap();
    s
}

/// A ray straight down onto map point (x, y) from 100 m up.
fn down_at(x: f64, y: f64) -> Ray {
    Ray::new(Vec3::new(x, 100.0, y), Vec3::new(0.0, -1.0, 0.0))
}

#[test]
fn starts_empty() {
    // No ground, tiles, road or handle until a road is set.
    let mut s = TerrainSession::default();
    assert_eq!(s.tile_counts(), (0, 0));
    assert!(s.tile_arrays(0).is_err());
    assert!(s.road().is_empty());
    assert_eq!(s.handle_position(), None);
    assert_eq!(s.pick(&down_at(0.0, 0.0), 0.0, 1.0), Pick::Nothing);
    assert!(s.drag_to(&down_at(0.0, 0.0)).is_empty());
    assert!(!s.end_drag());
}

#[test]
fn set_road_builds_ground_round_the_track() {
    // The road becomes centre samples; the grid covers it with the margin.
    let s = session();
    assert_eq!(s.road().len(), 21);
    assert_eq!(s.road()[3].position, Vec3::new(30.0, 0.0, 0.0));
    assert!((s.road()[3].half_width_m - 5.0).abs() < 1e-9);
    let (cols, rows) = s.tile_counts();
    assert!(cols >= 2 && rows >= 1);
    let tile = s.tile_arrays(0).unwrap();
    assert!(!tile.positions.is_empty() && tile.indices.len().is_multiple_of(3));
    assert!(s.tile_arrays(cols * rows).is_err());
}

#[test]
fn set_road_refuses_bad_edges_and_closes_loops() {
    // Mismatched or empty edges are refused; a closed road repeats its first sample.
    let mut s = TerrainSession::default();
    assert!(s.set_road(&[], &[], false).is_err());
    assert!(s.set_road(&[[0.0, 0.0]], &[], false).is_err());
    let (l, r) = edges();
    s.set_road(&l, &r, true).unwrap();
    assert_eq!(s.road().len(), 22);
    assert_eq!(s.road()[21], s.road()[0]);
}

#[test]
fn set_road_refuses_a_grid_too_large() {
    // Edges 100 km apart need more nodes than a grid may have.
    let mut s = TerrainSession::default();
    let far = [[0.0, 0.0], [100_000.0, 0.0]];
    assert!(s.set_road(&far, &far, false).is_err());
}

#[test]
fn click_moves_the_handle_then_drag_raises_the_ground() {
    // Click the ground 60 m beside the road: the handle moves there, on the ground.
    let mut s = session();
    assert_eq!(s.pick(&down_at(100.0, 60.0), 0.0, 2.0), Pick::Moved);
    let at = s.handle_position().unwrap();
    assert!((at.x - 100.0).abs() <= GRID_SPACING_M && (at.z - 60.0).abs() <= GRID_SPACING_M);
    assert!(at.y.abs() < 1e-6);
    // Grab it from the side, then point 5 m higher: the ground follows.
    let eye = Vec3::new(at.x, at.y, at.z + 50.0);
    assert_eq!(s.pick(&Ray::new(eye, at - eye), 0.0, 2.0), Pick::Grabbed);
    let target = at + Vec3::new(0.0, 5.0, 0.0);
    let changed = s.drag_to(&Ray::new(eye, target - eye));
    assert!(!changed.is_empty());
    let (cols, rows) = s.tile_counts();
    assert!(changed.iter().all(|i| *i < cols * rows));
    assert!((s.handle_position().unwrap().y - 5.0).abs() < 1e-3);
    assert!(s.end_drag());
    assert!(s.drag_to(&Ray::new(eye, target - eye)).is_empty());
}

#[test]
fn the_road_stays_level_when_ground_is_raised_beside_it() {
    // Raise ground near the road: the shown ground under the road stays just below it.
    let mut s = session();
    s.pick(&down_at(100.0, 24.0), 0.0, 2.0);
    let at = s.handle_position().unwrap();
    let eye = Vec3::new(at.x + 50.0, at.y, at.z);
    s.pick(&Ray::new(eye, at - eye), 0.0, 2.0);
    s.drag_to(&Ray::new(eye, at + Vec3::new(0.0, 10.0, 0.0) - eye));
    let under_road = s.shown.as_ref().unwrap().sample(100.0, 0.0);
    assert!((under_road + PREVIEW_SINK_M).abs() < 1e-4);
    // The natural ground under the road did rise; the road just covers it.
    assert!(s.natural.as_ref().unwrap().sample(100.0, 0.0) > 0.0);
}

#[test]
fn moving_the_road_keeps_sculpting_when_it_still_fits() {
    // Sculpt, then shift the road 10 m: the hill survives; a far move starts afresh.
    let mut s = session();
    s.pick(&down_at(100.0, 80.0), 0.0, 2.0);
    let at = s.handle_position().unwrap();
    let eye = Vec3::new(at.x, at.y, at.z + 50.0);
    s.pick(&Ray::new(eye, at - eye), 0.0, 2.0);
    s.drag_to(&Ray::new(eye, at + Vec3::new(0.0, 3.0, 0.0) - eye));
    let (l, r) = edges();
    let shift = |e: &[[f32; 2]], dx: f32| e.iter().map(|p| [p[0] + dx, p[1]]).collect::<Vec<_>>();
    s.set_road(&shift(&l, 10.0), &shift(&r, 10.0), false)
        .unwrap();
    assert!(s.handle_position().unwrap().y > 2.0);
    s.set_road(&shift(&l, 5000.0), &shift(&r, 5000.0), false)
        .unwrap();
    assert_eq!(s.handle_position(), None);
}

#[test]
fn a_miss_and_a_parallel_grab_do_nothing() {
    // A ray into the sky misses; a ray straight down the handle's axis cannot drag it.
    let mut s = session();
    let sky = Ray::new(Vec3::new(0.0, 10.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
    assert_eq!(s.pick(&sky, 0.0, 2.0), Pick::Nothing);
    s.pick(&down_at(100.0, 60.0), 0.0, 2.0);
    let at = s.handle_position().unwrap();
    // Straight down onto the handle: inside the grab sphere but along the axis, so it re-picks the ground.
    assert_eq!(s.pick(&down_at(at.x, at.z), 0.0, 2.0), Pick::Moved);
    assert!(!s.end_drag());
}

#[test]
fn helpers_compute_bounds_and_coverage() {
    // The box includes half widths; coverage needs half the margin to spare.
    let road = road_samples(&[[0.0, -5.0], [100.0, -5.0]], &[[0.0, 5.0], [100.0, 5.0]]).unwrap();
    let (lo, hi) = bounds(&road);
    assert_eq!((lo, hi), ([-5.0, -5.0], [105.0, 5.0]));
    let spec = GridSpec::around(lo, hi, MARGIN_M, GRID_SPACING_M).unwrap();
    assert!(covers(&spec, lo, hi));
    assert!(!covers(&spec, lo, [hi[0] + MARGIN_M, hi[1]]));
}

#[test]
fn the_knob_above_the_ground_is_what_grabs() {
    // With the knob 10 m up, a ray at the ground point misses it and re-picks the ground.
    let mut s = session();
    s.pick(&down_at(100.0, 60.0), 0.0, 2.0);
    let at = s.handle_position().unwrap();
    let eye = Vec3::new(at.x, at.y + 10.0, at.z + 50.0);
    let at_ground = Ray::new(eye, at - eye);
    let at_knob = Ray::new(eye, at + Vec3::new(0.0, 10.0, 0.0) - eye);
    assert_eq!(s.pick(&at_ground, 10.0, 1.0), Pick::Moved);
    assert_eq!(s.pick(&at_knob, 10.0, 1.0), Pick::Grabbed);
}

#[test]
fn grab_and_place_are_separate_steps() {
    // grab never moves the handle; place never starts a drag.
    let mut s = session();
    assert!(
        !s.grab(&down_at(100.0, 60.0), 0.0, 2.0),
        "nothing to grab yet"
    );
    assert!(s.place(&down_at(100.0, 60.0)));
    let at = s.handle_position().unwrap();
    assert!(!s.end_drag(), "place started a drag");
    let eye = Vec3::new(at.x, at.y, at.z + 50.0);
    let elsewhere = Ray::new(eye, Vec3::new(at.x + 30.0, 0.0, at.z) - eye);
    assert!(!s.grab(&elsewhere, 0.0, 2.0));
    assert_eq!(s.handle_position(), Some(at), "grab moved the handle");
    assert!(s.grab(&Ray::new(eye, at - eye), 0.0, 2.0));
    assert!(s.end_drag());
    let sky = Ray::new(Vec3::new(0.0, 10.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
    assert!(!s.place(&sky));
}
