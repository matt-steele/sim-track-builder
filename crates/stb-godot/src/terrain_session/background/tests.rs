//! Unit tests for the parent module.
use super::*;
use stb_core::math::Vec3;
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
    s.set_background(false);
    assert!(!s.conform_waiting() && on_road(&s) > 1.0);
    // Off with nothing waiting does nothing.
    s.set_background(false);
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
