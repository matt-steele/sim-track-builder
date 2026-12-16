//! Unit tests for open roads (T-071) in the parent module.
use super::*;
use crate::math::Vec3;
use crate::surface::{lift, tilt_to_grade};

/// A frame `x` metres along +X at height `y`, 5 m either side.
fn at(x: f64, y: f64) -> Frame {
    Frame::flat(Vec3::new(x, y, 0.0), Vec3::new(1.0, 0.0, 0.0), x, 5.0, 5.0)
}

/// An open straight road from 0 to `length` metres, a frame every metre, climbing
/// `grade` metres per metre.
fn road(length: usize, grade: f64) -> Centreline {
    Centreline::open(
        (0..=length)
            .map(|x| at(x as f64, x as f64 * grade))
            .collect(),
    )
    .unwrap()
}

#[test]
fn open_takes_its_length_from_the_last_frame_and_checks_its_frames() {
    let line = road(10, 0.0);
    assert!(line.is_open());
    assert_eq!(line.length(), 10.0);
    assert!(!Centreline::new(vec![at(0.0, 0.0)], 5.0).unwrap().is_open());
    // Too few frames, no length, or distances that go back or start past 0 are refused.
    assert_eq!(Centreline::open(vec![]), Err(CentrelineError::Empty));
    assert_eq!(
        Centreline::open(vec![at(0.0, 0.0)]),
        Err(CentrelineError::Empty)
    );
    assert_eq!(
        Centreline::open(vec![at(0.0, 0.0), at(0.0, 0.0)]),
        Err(CentrelineError::BadLength)
    );
    assert_eq!(
        Centreline::open(vec![at(0.0, 0.0), at(5.0, 0.0), at(3.0, 0.0), at(6.0, 0.0)]),
        Err(CentrelineError::BadDistances)
    );
    assert_eq!(
        Centreline::open(vec![at(1.0, 0.0), at(5.0, 0.0)]),
        Err(CentrelineError::BadDistances)
    );
}

#[test]
fn with_frames_keeps_the_kind_of_line() {
    let open = road(4, 0.0);
    let again = open.with_frames(open.frames().to_vec()).unwrap();
    assert_eq!(again, open);
    let closed = Centreline::new(open.frames()[..4].to_vec(), 8.0).unwrap();
    let again = closed.with_frames(closed.frames().to_vec()).unwrap();
    assert!(!again.is_open());
    assert_eq!(again.length(), 8.0);
}

#[test]
fn sample_at_stops_at_the_ends_of_an_open_road() {
    let line = road(10, 0.0);
    assert_eq!(line.sample_at(-3.0).position, Vec3::new(0.0, 0.0, 0.0));
    assert_eq!(line.sample_at(14.0).position, Vec3::new(10.0, 0.0, 0.0));
    assert!((line.sample_at(2.5).position.x - 2.5).abs() < 1e-12);
}

#[test]
fn an_open_road_does_not_measure_back_to_its_start() {
    // 10 m of climbing road: no closing step back down, and no turn at the ends.
    let line = road(10, 0.1);
    assert!((line.length_3d() - 10.0 * 1.01_f64.sqrt()).abs() < 1e-9);
    assert!(line.min_turn_radius().is_infinite());
}

#[test]
fn thinning_an_open_road_keeps_both_ends() {
    let line = road(10, 0.0);
    let thin = line.thinned(ThinSpec::DEFAULT);
    assert!(thin.is_open());
    let frames = thin.frames();
    assert_eq!(frames[0].distance, 0.0);
    assert_eq!(frames[frames.len() - 1].distance, 10.0);
    assert!(frames.len() < line.len());
}

#[test]
fn frames_added_to_an_open_road_stay_on_it() {
    let line = road(10, 0.0).with_frames_at(&[2.5, -4.0, 30.0]);
    assert!(line.is_open());
    let distances: Vec<f64> = line.frames().iter().map(|f| f.distance).collect();
    assert!(distances.contains(&2.5));
    // Places past the ends land on the end frames already there.
    assert_eq!(distances.len(), 12);
}

#[test]
fn lifting_and_grading_keep_an_open_road_open() {
    let line = road(10, 0.2);
    let graded = tilt_to_grade(&line).unwrap();
    assert!(graded.is_open());
    // The end frames take their grade from their one neighbour.
    for f in [&graded.frames()[0], &graded.frames()[10]] {
        assert!((f.forward.y / f.forward.x - 0.2).abs() < 1e-9);
    }
    let lifted = lift(&line, &crate::surface::FlatSurface).unwrap();
    assert!(lifted.is_open());
}
