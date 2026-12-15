//! Unit tests for the built-in presets.

use super::*;
use crate::layout::build_layout;

#[test]
fn every_preset_opens_builds_and_has_a_name() {
    for index in 0..PRESET_COUNT {
        let doc = open_preset(index).expect("exists").expect("opens");
        assert!(!doc.meta().name.is_empty(), "preset {index} has no name");
        build_layout(doc.track()).expect("builds");
    }
}

#[test]
fn past_the_end_there_is_no_preset() {
    assert!(open_preset(PRESET_COUNT).is_none());
}
