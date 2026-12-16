//! Unit tests for the parent module.
use super::*;

#[test]
fn cells_floor_towards_negative_infinity() {
    // Either side of zero, and on a cell's edge.
    assert_eq!(cell_of((0.5, -0.5), 10.0), (0, -1));
    assert_eq!(cell_of((10.0, -10.0), 10.0), (1, -1));
    assert_eq!(cell_of((-25.0, 35.0), 10.0), (-3, 3));
}

#[test]
fn runs_are_found_in_every_cell_their_box_touches() {
    // A box across four cells, and one far away; cells are at least MIN_CELL_M.
    let boxes = [
        PlanBox([-10.0, -10.0, 10.0, 10.0]),
        PlanBox([500.0, 500.0, 510.0, 510.0]),
    ];
    let index = RunIndex::new(&boxes, 1.0);
    assert_eq!(index.cell_m, MIN_CELL_M);
    for p in [(-5.0, -5.0), (5.0, -5.0), (-5.0, 5.0), (5.0, 5.0)] {
        assert_eq!(index.runs_at(p), &[0]);
    }
    assert_eq!(index.runs_at((505.0, 505.0)), &[1]);
    assert!(index.runs_at((200.0, 200.0)).is_empty());
}
