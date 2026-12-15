//! Unit tests for the parent module.
use super::*;

/// Six anchors round a 1 km lap.
const SIX: [f64; 6] = [0.0, 150.0, 300.0, 500.0, 650.0, 850.0];
/// The closed 1 km lap.
const LAP: Ends = Ends::Periodic { period: 1000.0 };

#[test]
fn closed_laps_reach_two_anchors_each_way_and_wrap() {
    // Mid-lap: anchors 1 to 5 for anchor 3.
    assert_eq!(
        anchor_reach(&SIX, 3, LAP),
        LapRange::Span {
            from: 150.0,
            to: 850.0
        }
    );
    // Near the start the stretch runs through the start line.
    assert_eq!(
        anchor_reach(&SIX, 0, LAP),
        LapRange::Span {
            from: 650.0,
            to: 300.0
        }
    );
    // Four anchors or fewer: everything depends on each one.
    assert_eq!(anchor_reach(&SIX[..4], 1, LAP), LapRange::Whole);
}

#[test]
fn open_sections_run_to_their_ends() {
    // Near either end the stretch is unbounded on that side.
    for ends in [Ends::Clamped, Ends::Open] {
        assert_eq!(
            anchor_reach(&SIX, 1, ends),
            LapRange::Span {
                from: f64::NEG_INFINITY,
                to: 500.0
            }
        );
        assert_eq!(
            anchor_reach(&SIX, 4, ends),
            LapRange::Span {
                from: 300.0,
                to: f64::INFINITY
            }
        );
    }
}

#[test]
fn an_index_past_the_end_changes_nothing() {
    // No anchor, no change, whatever the ends.
    assert_eq!(anchor_reach(&SIX, 6, LAP), LapRange::Empty);
    assert_eq!(anchor_reach(&[], 0, Ends::Clamped), LapRange::Empty);
}
