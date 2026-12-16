//! Unit tests for the parent module.
use super::*;

#[test]
fn a_segment_distance_is_to_the_nearest_point_of_it() {
    let (a, b) = ((0.0, 0.0), (10.0, 0.0));
    assert!((segment_distance((5.0, 3.0), a, b) - 3.0).abs() < 1e-12);
    // Past either end the nearest point is the end.
    assert!((segment_distance((13.0, 4.0), a, b) - 5.0).abs() < 1e-12);
    assert!((segment_distance((-3.0, 4.0), a, b) - 5.0).abs() < 1e-12);
    // A segment of no length is a point.
    assert!((segment_distance((3.0, 4.0), a, a) - 5.0).abs() < 1e-12);
}

#[test]
fn deviation_is_the_worst_reference_point_from_the_trial_line() {
    let trial = [(0.0, 0.0), (10.0, 0.0)];
    let reference = [(0.0, 0.0), (5.0, 0.4), (10.0, -0.2)];
    assert!((max_deviation_m(&reference, &trial) - 0.4).abs() < 1e-12);
    // Points already on the trial deviate by nothing.
    assert!(max_deviation_m(&trial, &trial).abs() < 1e-12);
}

#[test]
fn a_trial_with_no_line_deviates_infinitely() {
    assert!(max_deviation_m(&[(0.0, 0.0)], &[(0.0, 0.0)]).is_infinite());
    assert!(max_deviation_m(&[(0.0, 0.0)], &[]).is_infinite());
}
