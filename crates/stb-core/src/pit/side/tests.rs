//! Unit tests for moving a pit lane to the other side.

use super::*;

#[test]
fn the_body_takes_its_merges_and_boxes_across() {
    let spec = PitLaneSpec::beside("e1", 300.0, Side::Left);
    let moved = spec.with_body_side(Side::Right);
    for side in [
        moved.anchor.at.side,
        moved.entry.at.side,
        moved.exit.at.side,
        moved.boxes.side,
    ] {
        assert_eq!(side, Side::Right);
    }
    // The same side changes nothing.
    assert_eq!(spec.with_body_side(Side::Left), spec);
}

#[test]
fn a_merge_set_to_cross_and_boxes_facing_the_track_stay() {
    let mut spec = PitLaneSpec::beside("e1", 300.0, Side::Left);
    spec.exit.at.side = Side::Right;
    spec.boxes.side = Side::Right;
    let moved = spec.with_body_side(Side::Right);
    assert_eq!(moved.entry.at.side, Side::Right);
    assert_eq!(moved.exit.at.side, Side::Right);
    assert_eq!(moved.boxes.side, Side::Right);
    let back = moved.with_body_side(Side::Left);
    assert_eq!(
        (back.entry.at.side, back.exit.at.side),
        (Side::Left, Side::Left)
    );
}
