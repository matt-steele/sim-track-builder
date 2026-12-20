//! Unit tests for the parent module.
use super::*;

/// A 3 x 2 grid.
fn spec() -> GridSpec {
    GridSpec {
        origin_x: 0.0,
        origin_z: 0.0,
        spacing_m: 1.0,
        cols: 3,
        rows: 2,
    }
}

#[test]
fn new_keeps_the_grid_and_values() {
    let f = Field::new(spec(), vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
    assert_eq!(f.spec().cols, 3);
    assert_eq!(f.values().len(), 6);
}

#[test]
#[should_panic(expected = "one value per grid node")]
fn new_rejects_the_wrong_count() {
    let _ = Field::new(spec(), vec![0.0; 5]);
}

#[test]
fn spec_and_values_read_back() {
    let f = Field::new(spec(), vec![0.0; 6]);
    assert_eq!(*f.spec(), spec());
    assert_eq!(f.values(), &[0.0; 6]);
}

#[test]
fn get_reads_nodes_and_clamps_past_the_edge() {
    let f = Field::new(spec(), vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
    assert_eq!(f.get(1, 1), 5.0);
    assert_eq!(f.get(99, 99), 6.0);
}

#[test]
fn range_skips_values_that_are_not_finite() {
    let f = Field::new(spec(), vec![2.0, f32::NAN, -1.0, 4.0, f32::INFINITY, 0.0]);
    assert_eq!(f.range(), Some((-1.0, 4.0)));
    let none = Field::new(spec(), vec![f32::NAN; 6]);
    assert_eq!(none.range(), None);
}

#[test]
fn share_scales_and_clamps() {
    let f = Field::new(spec(), vec![0.0, 5.0, 10.0, 20.0, -5.0, 0.0]);
    assert_eq!(f.share(1, 0, 0.0, 10.0), 0.5);
    assert_eq!(f.share(0, 1, 0.0, 10.0), 1.0);
    assert_eq!(f.share(1, 1, 0.0, 10.0), 0.0);
    assert_eq!(f.share(1, 0, 10.0, 10.0), 0.0);
}
