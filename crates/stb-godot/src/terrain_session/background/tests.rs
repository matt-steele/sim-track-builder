//! Unit tests for the parent module.
use super::*;
use stb_core::handle::Ray;
use stb_core::math::{UP, Vec3};
use stb_core::track::Frame;

/// Frames of a level road 200 m east from x = `dx`, at height `y`, 10 m wide.
fn frames(dx: f64, y: f64) -> Vec<Frame> {
    (0..=20)
        .map(|i| {
            let x = f64::from(i) * 10.0;
            Frame::flat(
                Vec3::new(x + dx, y, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                x,
                5.0,
                5.0,
            )
        })
        .collect()
}

/// A session with background fitting on and the road at height 0.
fn background() -> TerrainSession {
    let mut s = TerrainSession::default();
    s.set_road(&frames(0.0, 0.0), false).unwrap();
    s.set_background(true);
    s
}

/// The shown ground's height on the road's centre at x = 100.
fn on_road(s: &TerrainSession) -> f64 {
    s.shown.as_ref().expect("ground").sample(100.0, 0.0)
}

#[test]
fn off_by_default_a_refit_happens_at_once() {
    let mut s = TerrainSession::default();
    s.set_road(&frames(0.0, 0.0), false).unwrap();
    s.set_road(&frames(1.0, 2.0), false).unwrap();
    assert!(!s.conform_waiting());
    assert!(on_road(&s) > 1.0);
}

#[test]
fn with_background_on_a_refit_waits_and_keeps_the_old_ground() {
    let mut s = background();
    let changed = s.set_road(&frames(1.0, 2.0), false).unwrap();
    assert!(changed.is_empty() && s.conform_waiting());
    assert!(on_road(&s) < 0.5);
    // The job, run anywhere, brings the new ground and the tiles it changed.
    let job = s.background.waiting.take().expect("job");
    let tiles = s.finish_conform(job.run()).expect("current");
    assert!(!tiles.is_empty() && on_road(&s) > 1.0);
}

#[test]
fn the_first_ground_and_a_new_grid_are_fitted_at_once() {
    let mut s = TerrainSession::default();
    s.set_background(true);
    s.set_road(&frames(0.0, 0.0), false).unwrap();
    assert!(!s.conform_waiting() && s.shown.is_some());
    // A road far off the grid lays out a new one, fitted now.
    s.set_road(&frames(5000.0, 3.0), false).unwrap();
    assert!(!s.conform_waiting());
}

#[test]
fn a_stale_fit_is_dropped() {
    let mut s = background();
    s.set_road(&frames(1.0, 2.0), false).unwrap();
    let old = s.background.waiting.take().expect("job").run();
    s.set_road(&frames(2.0, 4.0), false).unwrap();
    assert_eq!(s.finish_conform(old), None);
    assert!(on_road(&s) < 0.5);
}

#[test]
fn turning_background_off_fits_the_waiting_job() {
    let mut s = background();
    s.set_road(&frames(1.0, 2.0), false).unwrap();
    assert!(!s.set_background(false).is_empty());
    assert!(!s.conform_waiting() && on_road(&s) > 1.0);
    // Off with nothing waiting does nothing; on keeps a waiting job waiting.
    assert!(s.set_background(false).is_empty());
    s.set_background(true);
    s.set_road(&frames(2.0, 2.0), false).unwrap();
    assert!(s.set_background(true).is_empty() && s.conform_waiting());
    assert!(on_road(&s) > 1.0);
}

#[test]
fn no_natural_ground_shows_none() {
    let mut s = background();
    s.natural = None;
    s.reconform();
    assert!(s.shown.is_none() && !s.conform_waiting());
}

#[test]
fn the_queue_runs_the_fit_on_its_thread_and_shows_it_once() {
    let mut s = background();
    let mut queue = ConformQueue::default();
    // Nothing to send or poll yet.
    queue.send(&mut s);
    assert!(!queue.busy() && queue.poll(&mut s).is_none());
    s.set_road(&frames(1.0, 2.0), false).unwrap();
    queue.send(&mut s);
    assert!(!s.conform_waiting());
    let tiles = queue.finish(&mut s).expect("new ground");
    assert!(!tiles.is_empty() && on_road(&s) > 1.0);
    // Collected once only.
    assert!(queue.poll(&mut s).is_none() && !queue.busy());
}

#[test]
fn finish_sends_a_waiting_fit_first() {
    let mut s = background();
    let mut queue = ConformQueue::default();
    s.set_road(&frames(1.0, 2.0), false).unwrap();
    assert!(queue.finish(&mut s).is_some());
    assert!(on_road(&s) > 1.0);
}

#[test]
fn reconform_now_fits_at_once_even_with_background_on() {
    let mut s = background();
    s.set_road(&frames(1.0, 2.0), false).unwrap();
    s.reconform_now();
    assert!(!s.conform_waiting() && on_road(&s) > 1.0);
}

/// A ray straight down onto map point (x, z) from 100 m up.
fn down_at(x: f64, z: f64) -> Ray {
    Ray::new(Vec3::new(x, 100.0, z), Vec3::new(0.0, -1.0, 0.0))
}

#[test]
fn a_handle_drag_over_a_pending_fit_redraws_every_tile_the_fit_changed() {
    // Raise the road with the fit left on its way, then drag the handle far from it:
    // the drag fits at once and must report the road's tiles as well as its own.
    let mut s = background();
    let before = s.shown.clone();
    s.set_road(&frames(1.0, 4.0), false).unwrap();
    assert!(s.conform_waiting() && s.ground_stale());
    assert!(s.place(&down_at(100.0, 150.0)));
    let knob = s.handle_position().unwrap() + UP * 2.0;
    let side = Ray::new(knob + Vec3::new(0.0, 0.0, 30.0), Vec3::new(0.0, 0.0, -1.0));
    assert!(s.grab(&side, 2.0, 1.0));
    let lifted = Ray::new(knob + Vec3::new(0.0, 5.0, 30.0), Vec3::new(0.0, 0.0, -1.0));
    let tiles = s.drag_to(&lifted);
    assert_eq!(tiles, s.changed_tiles(before.as_ref()));
    assert!(!s.ground_stale() && on_road(&s) > 3.0);
    // A second drag step has nothing stale to catch up on: only tiles near the handle.
    let higher = Ray::new(knob + Vec3::new(0.0, 6.0, 30.0), Vec3::new(0.0, 0.0, -1.0));
    let near = s.drag_to(&higher);
    assert!(!near.is_empty() && near.len() < tiles.len());
}

/// A fit that always panics, standing in for any failure inside a fit.
fn failing_fit(_: ConformJob) -> Conformed {
    panic!("fit failed");
}

#[test]
fn a_failed_fit_is_reported_once_and_leaves_the_ground_stale() {
    let mut s = background();
    let mut queue = ConformQueue {
        worker: LatestWorker::named(failing_fit, CONFORM_THREAD_NAME),
        failure: None,
    };
    s.set_road(&frames(1.0, 2.0), false).unwrap();
    assert!(queue.finish(&mut s).is_none());
    let reason = queue.take_failure().expect("reported");
    assert!(reason.contains("fit failed") && queue.take_failure().is_none());
    assert!(s.ground_stale() && on_road(&s) < 0.5);
    // The same road again is fitted again rather than skipped, and a working queue
    // catches up.
    s.set_road(&frames(1.0, 2.0), false).unwrap();
    assert!(s.conform_waiting());
    let mut queue = ConformQueue::default();
    assert!(queue.finish(&mut s).is_some() && !s.ground_stale());
    assert!(on_road(&s) > 1.0);
}

#[test]
fn terrain_points_set_before_the_first_road_are_in_its_first_ground() {
    // The preview's order: land first, then the road, whose new grid fits at once.
    let mut s = TerrainSession::default();
    s.set_background(true);
    let hill = stb_core::ground::TerrainPoint {
        id: "t1".into(),
        x: 100.0,
        z: 150.0,
        height_m: 20.0,
        radius_m: 80.0,
    };
    assert!(s.set_land(std::slice::from_ref(&hill), &[]).is_empty());
    s.set_road(&frames(0.0, 0.0), false).unwrap();
    assert!(!s.conform_waiting() && !s.ground_stale());
    assert!(s.shown.as_ref().unwrap().sample(100.0, 150.0) > 10.0);
}
