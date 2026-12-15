//! Unit tests for placing dragged handles.

use super::*;
use crate::line::HandleEdit;

/// Three handles at 10, 20 and 30 m, all on the centreline.
fn defaults() -> Vec<(String, f64, f64)> {
    vec![
        ("a".into(), 10.0, 0.0),
        ("b".into(), 20.0, 0.0),
        ("c".into(), 30.0, 0.0),
    ]
}

#[test]
fn ranges_stop_halfway_to_each_neighbour_and_at_the_ends() {
    let ranges = along_ranges(&[10.0, 20.0, 30.0], 35.0);
    assert_eq!(ranges, vec![(0.0, 14.5), (15.5, 24.5), (25.5, 35.0)]);
    // A handle past the end keeps a range that holds it.
    assert_eq!(along_ranges(&[-2.0], 35.0), vec![(0.0, 35.0)]);
}

#[test]
fn unedited_handles_stay_and_edited_ones_are_clamped() {
    let mut edits = HandleEdits::new();
    edits.insert(
        "b".into(),
        HandleEdit {
            along_m: 50.0,
            offset_m: -9.0,
            removed: false,
        },
    );
    let placed = place_handles(&defaults(), &edits, |_| 3.0, 40.0);
    assert!(!placed[0].edited && placed[0].track_s == 10.0);
    let b = &placed[1];
    assert!(b.edited);
    assert_eq!(
        (b.track_s, b.offset_m, b.default_track_s),
        (24.5, -3.0, 20.0)
    );
}

#[test]
fn a_handle_past_the_track_end_ignores_its_edit() {
    let mut edits = HandleEdits::new();
    edits.insert(
        "c".into(),
        HandleEdit {
            along_m: -5.0,
            offset_m: 1.0,
            removed: false,
        },
    );
    let placed = place_handles(&defaults(), &edits, |_| 3.0, 25.0);
    assert!(!placed[2].edited);
    assert_eq!(placed[2].track_s, 30.0);
}
