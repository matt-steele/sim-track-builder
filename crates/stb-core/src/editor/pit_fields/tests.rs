//! Unit tests for the pit lane's field descriptions.

use super::*;
use crate::editor::{Document, PIT_SETTINGS};
use crate::pit::Side;
use crate::scene::MAX_SLOTS;
use crate::surface::ProfilePreset;

/// A pit lane beside `e1`.
fn lane() -> PitLaneSpec {
    PitLaneSpec::beside("e1", 300.0, Side::Right)
}

#[test]
fn every_field_is_a_settable_path_with_its_value() {
    let spec = lane();
    for group in [
        PitFieldGroup::Lane,
        PitFieldGroup::Merge(PitEnd::Entry),
        PitFieldGroup::Merge(PitEnd::Exit),
    ] {
        for field in pit_fields(&spec, group) {
            assert!(PIT_SETTINGS.contains(&field.name), "{}", field.name);
            assert!(!field.value.is_null(), "{}", field.name);
            assert!(!field.label.is_empty());
        }
    }
}

#[test]
fn lane_fields_start_with_the_side_and_carry_the_box_count() {
    let fields = pit_fields(&lane(), PitFieldGroup::Lane);
    assert_eq!(fields[0].value, "right");
    assert!(matches!(fields[0].control, Control::Choice(_)));
    let count = fields.iter().find(|f| f.name == "/boxes/count").unwrap();
    assert_eq!(count.value, 12);
    assert!(matches!(count.control, Control::Slider { max, .. } if max == MAX_SLOTS as f64));
}

#[test]
fn merge_fields_follow_their_end() {
    let mut spec = lane();
    spec.exit.taper_m = 33.0;
    spec.exit.flare_m = 12.0;
    spec.exit.width_m = 7.5;
    spec.exit.area_taper_m = 18.0;
    spec.exit.leave_deg = 9.0;
    spec.exit.area_offset_m = -3.5;
    spec.exit.clearance_m = 7.5;
    let exit = pit_fields(&spec, PitFieldGroup::Merge(PitEnd::Exit));
    assert_eq!(exit.len(), 13);
    assert_eq!(
        (exit[7].name, exit[7].value.as_f64()),
        ("/exit/clearanceM", Some(7.5))
    );
    // The bridge's five sizes follow, each with a slider limited by the bridge's own range.
    let bridge: Vec<&str> = exit[8..].iter().map(|f| f.name).collect();
    assert_eq!(
        bridge,
        [
            "/exit/bridge/deckThicknessM",
            "/exit/bridge/parapetHeightM",
            "/exit/bridge/abutmentM",
            "/exit/bridge/pierSpacingM",
            "/exit/bridge/pierWidthM"
        ]
    );
    assert_eq!(
        exit[9].value.as_f64(),
        Some(crate::pit::DEFAULT_PARAPET_HEIGHT_M)
    );
    assert_eq!(
        (
            exit[4].value.as_f64(),
            exit[5].value.as_f64(),
            exit[6].value.as_f64()
        ),
        (Some(9.0), Some(18.0), Some(-3.5))
    );
    assert_eq!(
        (
            exit[0].name,
            exit[1].value.as_f64(),
            exit[2].value.as_f64(),
            exit[3].value.as_f64()
        ),
        ("/exit/at/side", Some(7.5), Some(33.0), Some(12.0))
    );
    let entry = pit_fields(&spec, PitFieldGroup::Merge(PitEnd::Entry));
    assert_eq!(
        (entry[1].name, entry[2].name, entry[3].name),
        ("/entry/widthM", "/entry/taperM", "/entry/flareM")
    );
}

#[test]
fn slider_values_set_back_through_the_document() {
    let mut doc = Document::default();
    doc.add_pit_lane(0).unwrap();
    // Last card row first: the box length's low end must be set before the row spacing's,
    // since the spacing may not leave the boxes overlapping.
    let fields = pit_fields(doc.pit_lane().unwrap(), PitFieldGroup::Lane);
    for field in fields.into_iter().rev() {
        let value = match field.control {
            Control::Slider { min, .. } => Value::from(min),
            Control::Choice(options) => Value::from(options[0].0),
        };
        // Every slider's low end is a value the pit lane accepts.
        doc.set_pit_setting(field.name, value).unwrap();
    }
    assert_eq!(
        slider(1.0, 2.0, 0.5, METRES),
        Control::Slider {
            min: 1.0,
            max: 2.0,
            step: 0.5,
            unit: METRES,
            ends: ("", "")
        }
    );
}

#[test]
fn the_lane_card_offers_the_area_width_and_cross_section() {
    let mut spec = lane();
    spec.elements[0].spec.set_width_m(11.0);
    spec.profile = ProfilePreset::Crowned;
    let fields = pit_fields(&spec, PitFieldGroup::Lane);
    let width = fields
        .iter()
        .find(|f| f.name == BODY_WIDTH_SETTING)
        .unwrap();
    assert_eq!(width.value.as_f64(), Some(11.0));
    let profile = fields.iter().find(|f| f.name == PROFILE_SETTING).unwrap();
    assert_eq!(profile.value, "crowned");
    let Control::Choice(options) = profile.control else {
        panic!("the cross-section is a choice");
    };
    assert_eq!(options.len(), 2);
    assert_eq!(options[1], ("crowned", "Crowned"));
}

#[test]
fn the_lane_card_offers_the_markings_with_zero_meaning_none() {
    let mut spec = lane();
    spec.markings.hot_lane_m = 4.5;
    let fields = pit_fields(&spec, PitFieldGroup::Lane);
    let names: Vec<&str> = fields.iter().map(|f| f.name).collect();
    for name in [
        "/markings/lineWidthM",
        "/markings/hotLaneM",
        "/markings/secondaryLaneM",
        "/markings/boxLengthM",
        "/markings/boxWidthM",
    ] {
        assert!(names.contains(&name), "{name}");
    }
    let hot = fields
        .iter()
        .find(|f| f.name == "/markings/hotLaneM")
        .unwrap();
    assert_eq!(hot.value.as_f64(), Some(4.5));
    // Each slider reaches zero, which leaves its marking out.
    let Control::Slider { min, .. } = hot.control else {
        panic!("a width is a slider");
    };
    assert_eq!(min, 0.0);
}

/// The merge's taper, flare and area-taper sliders reach `MERGE_SLIDER_MAX_M` (T-224).
#[test]
fn merge_distance_sliders_reach_the_long_taper_top() {
    let fields = pit_fields(&lane(), PitFieldGroup::Merge(PitEnd::Entry));
    for name in ["/entry/taperM", "/entry/flareM", "/entry/areaTaperM"] {
        let field = fields.iter().find(|f| f.name == name).unwrap();
        assert!(
            matches!(field.control, Control::Slider { max, .. } if max == MERGE_SLIDER_MAX_M),
            "{name}"
        );
    }
}

#[test]
fn the_height_slider_steps_by_the_step_the_crossing_warning_rounds_to() {
    // Step 1: the merge's height row.
    let fields = pit_fields(&lane(), PitFieldGroup::Merge(PitEnd::Exit));
    let row = fields
        .iter()
        .find(|f| f.name == "/exit/clearanceM")
        .unwrap();
    // Step 2: its slider moves in the warning's step, so a height it names can be set.
    let Control::Slider { step, .. } = row.control else {
        panic!("the height is a slider");
    };
    assert!((step - crate::pit::CLEARANCE_STEP_M).abs() < f64::EPSILON);
}
