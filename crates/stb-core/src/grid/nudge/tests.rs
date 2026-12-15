//! Unit tests for the parent module.
use super::*;

/// A nudge of `a` m along and `l` m left.
fn n(a: f64, l: f64) -> Nudge {
    Nudge {
        along_m: a,
        lateral_m: l,
    }
}

#[test]
fn none_is_none_and_a_move_is_not() {
    assert!(Nudge::NONE.is_none());
    assert!(Nudge::default().is_none());
    assert!(!n(1.0, 0.0).is_none());
    assert!(all_none(&NO_NUDGES));
}

#[test]
fn nudges_past_their_limits_or_not_numbers_are_refused() {
    assert_eq!(n(MAX_NUDGE_ALONG_M, -MAX_NUDGE_LATERAL_M).check(), Ok(()));
    for bad in [
        n(MAX_NUDGE_ALONG_M + 0.1, 0.0),
        n(0.0, -MAX_NUDGE_LATERAL_M - 0.1),
        n(f64::NAN, 0.0),
        n(0.0, f64::NAN),
    ] {
        assert!(bad.check().is_err(), "{bad:?}");
    }
}

#[test]
fn a_slot_or_box_moves_and_a_missing_one_is_refused() {
    let mut design = GridDesign::default();
    design.nudge(MarkerKind::Slot, 3, n(2.0, -1.0)).unwrap();
    design.nudge(MarkerKind::Box, 0, n(0.0, 4.0)).unwrap();
    assert_eq!(design.shape.slot_nudges[3], n(2.0, -1.0));
    assert_eq!(design.shape.box_nudges[0], n(0.0, 4.0));
    assert_eq!(
        design.nudge(MarkerKind::Slot, 12, n(1.0, 1.0)),
        Err(GridError::BadCount("index", 12))
    );
    assert!(design.nudge(MarkerKind::Slot, 0, n(99.0, 0.0)).is_err());
    assert_eq!(design.check(), Ok(()));
}

#[test]
fn adding_appends_with_its_nudge_until_the_most() {
    let mut design = GridDesign {
        slots: MAX_SLOTS - 1,
        ..GridDesign::default()
    };
    design.add_marker(MarkerKind::Slot, n(1.0, 2.0)).unwrap();
    assert_eq!(design.slots, MAX_SLOTS);
    assert_eq!(design.shape.slot_nudges[MAX_SLOTS - 1], n(1.0, 2.0));
    assert_eq!(
        design.add_marker(MarkerKind::Slot, Nudge::NONE),
        Err(GridError::BadCount("count", MAX_SLOTS + 1))
    );
    assert!(design.add_marker(MarkerKind::Box, n(0.0, 99.0)).is_err());
    assert_eq!(design.boxes, 12);
}

#[test]
fn removing_renumbers_and_carries_nudges_up() {
    let mut design = GridDesign::default();
    design.nudge(MarkerKind::Box, 1, n(1.0, 0.0)).unwrap();
    design.nudge(MarkerKind::Box, 2, n(2.0, 0.0)).unwrap();
    design.nudge(MarkerKind::Box, 11, n(3.0, 0.0)).unwrap();
    design.remove_marker(MarkerKind::Box, 1).unwrap();
    assert_eq!(design.boxes, 11);
    assert_eq!(design.shape.box_nudges[1], n(2.0, 0.0));
    assert_eq!(design.shape.box_nudges[10], n(3.0, 0.0));
    assert_eq!(design.shape.box_nudges[11], Nudge::NONE);
}

#[test]
fn the_last_slot_cannot_be_removed_and_a_missing_one_is_refused() {
    let mut design = GridDesign {
        slots: 1,
        ..GridDesign::default()
    };
    assert!(design.remove_marker(MarkerKind::Slot, 0).is_err());
    let mut design = GridDesign::default();
    assert!(design.remove_marker(MarkerKind::Slot, 12).is_err());
    assert_eq!(design.slots, 12);
}
