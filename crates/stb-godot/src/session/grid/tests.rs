//! Unit tests for the grid design in the session.

use super::*;
use crate::session::tests::stadium;
use serde_json::json;

#[test]
fn both_groups_list_their_settings_and_others_are_empty() {
    let s = stadium();
    let grid = s.grid_settings(GRID_GROUP);
    let pits = s.grid_settings(PITS_GROUP);
    assert_eq!(grid[0].name, "slots");
    assert_eq!(pits[0].name, "boxes");
    assert!(s.grid_settings("garage").is_empty());
    assert!(!s.grid_pits_on_lane());
}

#[test]
fn a_setting_changes_the_start_view_and_undoes() {
    let mut s = stadium();
    s.set_grid_setting("slots", json!(4.0)).unwrap();
    s.set_grid_setting("boxes", json!(3.0)).unwrap();
    let view = s.start_view().expect("closed circuit");
    assert_eq!((view.full_slots, view.slots.len()), (4, 4));
    assert_eq!(view.boxes.len(), 3);
    assert_eq!(s.grid_settings(GRID_GROUP)[0].value, json!(4));
    assert!(s.set_grid_setting("slots", json!(0)).is_err());
    assert!(s.undo());
    assert_eq!(s.grid_settings(PITS_GROUP)[0].value, json!(12));
}

#[test]
fn box_sizes_reach_the_start_view_and_overlaps_are_refused() {
    let mut s = stadium();
    // A new track shows the sizes the map always drew.
    let view = s.start_view().expect("closed circuit");
    assert_eq!((view.slot_size, view.box_size), ([3.0, 2.0], [6.0, 3.0]));
    s.set_grid_setting("slotLengthM", json!(6.0)).unwrap();
    s.set_grid_setting("boxWidthM", json!(4.5)).unwrap();
    let view = s.start_view().expect("closed circuit");
    assert_eq!((view.slot_size[0], view.box_size[1]), (6.0, 4.5));
    // A row spacing shorter than the slot is refused with a sentence, and nothing changes.
    let refused = s.set_grid_setting("rowGapM", json!(5.0)).unwrap_err();
    assert!(refused.contains("row spacing"), "{refused}");
    assert_eq!(s.start_view().unwrap().slot_size, [6.0, 2.0]);
}
