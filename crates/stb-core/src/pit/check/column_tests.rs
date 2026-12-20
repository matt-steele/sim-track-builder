//! Unit tests for the box column check (T-281).
use super::*;
use crate::pit::Side;

/// A valid pit lane beside `e1`.
fn lane() -> PitLaneSpec {
    PitLaneSpec::beside("e1", 300.0, Side::Right)
}

/// The main track's element ids used by these tests.
fn ids() -> Vec<String> {
    vec!["e1".to_owned(), "e2".to_owned()]
}

/// The `what` of an out-of-range error, or a panic for anything else.
fn what(result: Result<(), PitError>) -> &'static str {
    match result {
        Err(PitError::OutOfRange { what, .. }) => what,
        other => panic!("expected an out-of-range error, got {other:?}"),
    }
}

#[test]
fn columns_must_be_from_one_to_the_most_a_lane_holds() {
    let mut spec = lane();
    for ok in 1..=crate::pit::ACTIVE_COLUMNS {
        spec.boxes.columns = ok;
        assert!(spec.check(&ids()).is_ok());
    }
    for bad in [0, crate::pit::ACTIVE_COLUMNS + 1] {
        spec.boxes.columns = bad;
        assert_eq!(what(spec.check(&ids())), "the number of pit box columns");
    }
}
