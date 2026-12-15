//! Unit tests for moving single grid slots and pit boxes in the session.

use super::*;
use crate::session::tests::stadium;

#[test]
fn a_slot_is_dragged_by_map_position_and_undone() {
    let mut s = stadium();
    let before = s.start_view().unwrap();
    // Drag slot 1 two metres to the east of where the map draws it.
    let at = before.slots[1].at;
    let target = [f64::from(at[0]) + 2.0, f64::from(at[1])];
    s.move_grid_marker(SLOT_KIND, 1, target).unwrap();
    let after = s.start_view().unwrap();
    assert_ne!(after.slots[1], before.slots[1]);
    assert_eq!(after.slots[0], before.slots[0]);
    let moved = after.slots[1].at;
    // It follows the road, so it lands near the target (a straight runs east-west).
    assert!((f64::from(moved[0]) - target[0]).abs() < 0.1);
    assert!(s.undo());
    assert_eq!(s.start_view().unwrap().slots[1], before.slots[1]);
}

#[test]
fn boxes_add_remove_and_reset() {
    let mut s = stadium();
    let at = s.start_view().unwrap().boxes[0].at;
    let target = [f64::from(at[0]) + 3.0, f64::from(at[1]) + 1.0];
    s.add_grid_marker(BOX_KIND, target).unwrap();
    assert_eq!(s.start_view().unwrap().boxes.len(), 13);
    s.remove_grid_marker(BOX_KIND, 12).unwrap();
    assert_eq!(s.start_view().unwrap().boxes.len(), 12);
    let plain = s.start_view().unwrap().boxes[2];
    s.move_grid_marker(BOX_KIND, 2, target).unwrap();
    assert_ne!(s.start_view().unwrap().boxes[2], plain);
    s.reset_grid_marker(BOX_KIND, 2).unwrap();
    assert_eq!(s.start_view().unwrap().boxes[2], plain);
}

#[test]
fn unknown_kinds_and_missing_markers_say_why() {
    let mut s = stadium();
    assert!(
        s.move_grid_marker("garage", 0, [0.0, 0.0])
            .unwrap_err()
            .contains("garage")
    );
    assert!(s.add_grid_marker("garage", [0.0, 0.0]).is_err());
    assert!(s.remove_grid_marker("garage", 0).is_err());
    assert!(s.reset_grid_marker("garage", 0).is_err());
    assert!(s.move_grid_marker(SLOT_KIND, 99, [0.0, 0.0]).is_err());
}
