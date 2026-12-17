//! Unit tests for the short straight warning.

use super::*;
use crate::pit::test_support::{ids, stadium, stadium_spec};

/// A pit lane beside the stadium's first (400 m) straight.
fn lane() -> PitLaneSpec {
    PitLaneSpec::fitted(
        &stadium_spec(),
        &ids(),
        &stadium(),
        0,
        crate::pit::Side::Left,
    )
}

#[test]
fn a_lane_that_fits_its_straight_has_no_warning() {
    let warning = short_straight_warning(&lane(), &stadium_spec(), &ids(), &stadium(), 300.0);
    assert_eq!(warning, None);
}

#[test]
fn a_lane_much_longer_than_its_straight_is_flagged_with_both_lengths() {
    let straight = stadium().element_length_m(0);
    let lane_m = straight * SHORT_STRAIGHT_RATIO + 1.0;
    let warning = short_straight_warning(&lane(), &stadium_spec(), &ids(), &stadium(), lane_m);
    assert_eq!(
        warning,
        Some(PitWarning::ShortStraight {
            straight_m: straight,
            lane_m
        })
    );
    let text = warning.unwrap().to_string();
    assert!(text.contains("straight of only 400 m"), "{text}");
}

#[test]
fn an_unknown_anchor_element_gives_no_warning() {
    let mut spec = lane();
    spec.anchor.at.station.element = "gone".to_owned();
    assert_eq!(
        short_straight_warning(&spec, &stadium_spec(), &ids(), &stadium(), 1e6),
        None
    );
}
