//! Unit tests for the steep-stretch report (T-230).
use super::report::steep_stretches;
use super::*;

#[test]
fn steep_stretches_join_neighbouring_steps_and_find_the_worst_grade() {
    // 2 m samples: a 30 % climb over two steps, a gentle run, then a 50 % drop.
    let h = [0.0, 0.6, 1.2, 1.3, 1.4, 0.4, 0.4];
    let found = steep_stretches(&h, 2.0, false, 0.2);
    assert_eq!(found.len(), 2);
    assert_eq!((found[0].start_s, found[0].end_s), (0.0, 4.0));
    assert!((found[0].max_grade - 0.3).abs() < 1e-12);
    assert_eq!((found[1].start_s, found[1].end_s), (8.0, 10.0));
    assert!((found[1].max_grade - 0.5).abs() < 1e-12);
}

#[test]
fn a_gentle_road_has_no_steep_stretches_and_a_circuit_checks_its_seam() {
    assert!(steep_stretches(&[0.0, 0.1, 0.2, 0.3], 2.0, false, 0.2).is_empty());
    assert!(steep_stretches(&[0.0], 2.0, false, 0.2).is_empty());
    // Open, the step from the last sample back to the first is not driven; closed, it is.
    let h = [0.0, 0.0, 0.0, 2.0];
    assert_eq!(steep_stretches(&h, 2.0, false, 0.2).len(), 1);
    let closed = steep_stretches(&h, 2.0, true, 0.2);
    assert_eq!(closed.len(), 1);
    assert_eq!((closed[0].start_s, closed[0].end_s), (4.0, 8.0));
}
