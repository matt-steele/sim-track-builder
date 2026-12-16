//! Unit tests for the scene checks' grid bend limit (T-156).

use super::*;
use crate::math::Vec3;
use crate::track::Frame;

/// Sample spacing of the test laps, metres.
const STEP_M: f64 = 2.0;

/// Where each test lap turns back to its first heading, metres, far from the grid.
const UNWIND_AT_M: f64 = 500.0;

/// A lap that runs straight east from distance 0 and turns by each `(at, degrees)` bend
/// at lap distance `at` (positive turns left), then turns back at [`UNWIND_AT_M`] so it
/// meets its start heading again; sampled every 2 m over `length` metres. Only the
/// headings matter to the checks, so the points just follow them.
fn lap(length: f64, bends: &[(f64, f64)]) -> Centreline {
    let unwind = -bends.iter().map(|(_, deg)| deg).sum::<f64>();
    let bends: Vec<(f64, f64)> = bends
        .iter()
        .copied()
        .chain([(UNWIND_AT_M, unwind)])
        .collect();
    let count = (length / STEP_M) as usize;
    let mut heading: f64 = 0.0;
    let mut at = Vec3::new(0.0, 0.0, 0.0);
    let frames = (0..count)
        .map(|i| {
            let d = i as f64 * STEP_M;
            heading += bends
                .iter()
                .filter(|(s, _)| (*s - d).abs() < STEP_M / 2.0)
                .map(|(_, deg)| deg.to_radians())
                .sum::<f64>();
            let dir = Vec3::new(heading.cos(), 0.0, -heading.sin());
            let frame = Frame::flat(at, dir, d, 5.0, 5.0);
            at = at + dir * STEP_M;
            frame
        })
        .collect();
    Centreline::new(frames, length).unwrap()
}

#[test]
fn total_turning_adds_turns_either_way() {
    let straight = lap(1000.0, &[]);
    assert!(total_turning(&straight, -50.0, 50.0) < 1e-6);
    // A left and a right of 15 degrees add up instead of cancelling.
    let chicane = lap(1000.0, &[(20.0, 15.0), (40.0, -15.0)]);
    let turned = total_turning(&chicane, -50.0, 60.0).to_degrees();
    assert!((turned - 30.0).abs() < 1e-6, "{turned}");
    // Bends outside the stretch do not count.
    assert!(total_turning(&chicane, -50.0, 10.0) < 1e-6);
}

#[test]
fn a_bend_within_the_limit_passes_and_one_past_it_fails() {
    let gentle = lap(1000.0, &[(20.0, 15.0)]);
    assert_eq!(check_grid_bend(&gentle, 0.0, 50.0, 60.0), Ok(()));
    let at_limit = lap(1000.0, &[(20.0, GRID_MAX_BEND_DEG)]);
    assert_eq!(check_grid_bend(&at_limit, 0.0, 50.0, 60.0), Ok(()));
    let past = lap(1000.0, &[(20.0, 20.6)]);
    assert_eq!(
        check_grid_bend(&past, 0.0, 50.0, 60.0),
        Err(SceneError::NotStraight(110.0))
    );
}

#[test]
fn a_chicane_counts_both_of_its_turns() {
    let chicane = lap(1000.0, &[(20.0, 15.0), (40.0, -15.0)]);
    assert_eq!(
        check_grid_bend(&chicane, 0.0, 50.0, 60.0),
        Err(SceneError::NotStraight(110.0))
    );
}

#[test]
fn an_open_road_needs_its_ends_and_a_lap_must_have_none() {
    // The same frames as a lap and as an open road.
    let closed = lap(1_000.0, &[]);
    let open = Centreline::open(closed.frames().to_vec()).unwrap();
    let mut spec = SceneSpec::new("t");
    assert_eq!(check_open_ends(&closed, &spec), Ok(()));
    assert_eq!(check_open_ends(&open, &spec), Err(SceneError::OpenMismatch));
    spec.ends = Some(crate::scene::RoadEnds {
        start_m: 100.0,
        finish_m: 900.0,
    });
    assert_eq!(spec.start_m(), 100.0);
    assert_eq!(check_open_ends(&open, &spec), Ok(()));
    assert_eq!(
        check_open_ends(&closed, &spec),
        Err(SceneError::OpenMismatch)
    );
    // The grid's bend is measured round the start line, wherever it is.
    assert_eq!(check_grid_bend(&open, 100.0, 50.0, 60.0), Ok(()));
}
