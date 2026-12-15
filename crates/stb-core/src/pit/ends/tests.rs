use super::*;
use crate::pit::Side;
use crate::pit::test_support::{STRAIGHT_M, ids, stadium};

#[test]
fn blends_run_from_the_tapers_to_the_body() {
    let spec = PitLaneSpec::beside("e1", STRAIGHT_M, Side::Left);
    let ends = blend_ends(&spec, &ids(), &stadium()).unwrap();
    // The entry blend starts where the 20 m taper ends and finishes at the body's start.
    let (from, to) = ends.of(PitEnd::Entry);
    assert!((from.x - spec.entry.taper_m).abs() < 1e-6);
    assert!((to.x - 0.25 * STRAIGHT_M).abs() < 1e-6);
    let (from, to) = ends.of(PitEnd::Exit);
    assert!((from.x - 0.75 * STRAIGHT_M).abs() < 1e-6);
    assert!((to.x - (STRAIGHT_M - spec.exit.taper_m)).abs() < 1e-6);
}

#[test]
fn a_missing_merge_element_is_an_error() {
    let mut spec = PitLaneSpec::beside("e1", STRAIGHT_M, Side::Left);
    spec.entry.at.station.element = "e9".to_owned();
    assert_eq!(
        blend_ends(&spec, &ids(), &stadium()),
        Err(PitShapeError::UnknownElement("e9".to_owned()))
    );
}
