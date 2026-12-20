use serde_json::json;

use super::*;
use crate::layout::StraightSpec;
use crate::surface::ProfilePreset;

/// A small pit lane on the right of element `e1`, entering and leaving on `entry_side`/`exit_side`.
fn lane(entry_side: Side, exit_side: Side) -> PitLaneSpec {
    let mut spec = PitLaneSpec::beside("e1", 300.0, Side::Right);
    spec.entry.at.side = entry_side;
    spec.exit.at.side = exit_side;
    spec
}

#[test]
fn opposite_swaps_sides() {
    assert_eq!(Side::Left.opposite(), Side::Right);
    assert_eq!(Side::Right.opposite(), Side::Left);
}

#[test]
fn sign_is_positive_left() {
    assert_eq!(Side::Left.sign(), 1.0);
    assert_eq!(Side::Right.sign(), -1.0);
}

#[test]
fn merge_picks_the_named_end() {
    let mut spec = lane(Side::Right, Side::Right);
    spec.exit.taper_m = 77.0;
    assert_eq!(spec.merge(PitEnd::Exit).taper_m, 77.0);
    assert_eq!(spec.merge(PitEnd::Entry).taper_m, spec.entry.taper_m);
    spec.merge_mut(PitEnd::Entry).taper_m = 5.0;
    spec.merge_mut(PitEnd::Exit).taper_m = 6.0;
    assert_eq!((spec.entry.taper_m, spec.exit.taper_m), (5.0, 6.0));
}

#[test]
fn crossing_means_a_merge_on_the_other_side_from_the_body() {
    let spec = lane(Side::Left, Side::Right);
    assert!(spec.crosses_track(PitEnd::Entry));
    assert!(!spec.crosses_track(PitEnd::Exit));
}

#[test]
fn saves_in_camel_case_with_flattened_elements() {
    let mut spec = lane(Side::Right, Side::Right);
    spec.entry.points.push(BlendPoint {
        id: "n1".to_owned(),
        along: 0.5,
        offset_m: -2.0,
    });
    let value = serde_json::to_value(&spec).unwrap();
    assert_eq!(value["anchor"]["gapM"], json!(spec.anchor.gap_m));
    assert_eq!(value["elements"][0]["kind"], json!("straight"));
    assert_eq!(value["elements"][0]["id"], json!("p1"));
    assert_eq!(value["entry"]["points"][0]["offsetM"], json!(-2.0));
    assert_eq!(value["boxes"]["side"], json!("right"));
    // Empty blend point lists are left out of the save.
    assert!(value["exit"].get("points").is_none());
}

#[test]
fn round_trips_through_json() {
    let mut spec = lane(Side::Left, Side::Right);
    spec.elements.push(PitElement {
        id: "p2".to_owned(),
        spec: ElementSpec::Straight(StraightSpec {
            width_m: 9.0,
            length_m: None,
        }),
    });
    let text = serde_json::to_string(&spec).unwrap();
    let back: PitLaneSpec = serde_json::from_str(&text).unwrap();
    assert_eq!(back, spec);
}

#[test]
fn missing_optional_fields_take_defaults() {
    let mut value = serde_json::to_value(lane(Side::Right, Side::Right)).unwrap();
    value["anchor"]
        .as_object_mut()
        .unwrap()
        .remove("headingDeg");
    value["exit"].as_object_mut().unwrap().remove("widthM");
    let back: PitLaneSpec = serde_json::from_value(value).unwrap();
    assert_eq!(back.anchor.heading_deg, 0.0);
    assert_eq!(back.exit.width_m, crate::pit::DEFAULT_PIT_WIDTH_M);
    assert!(back.entry.points.is_empty());
}

#[test]
fn a_file_without_a_profile_or_flare_is_flat_with_the_default_flare() {
    let mut value = serde_json::to_value(lane(Side::Right, Side::Right)).unwrap();
    value.as_object_mut().unwrap().remove("profile");
    value["entry"].as_object_mut().unwrap().remove("flareM");
    let back: PitLaneSpec = serde_json::from_value(value).unwrap();
    assert_eq!(back.profile, ProfilePreset::Flat);
    assert_eq!(back.entry.flare_m, crate::pit::DEFAULT_FLARE_M);
}

#[test]
fn the_profile_saves_by_its_preset_id() {
    let mut spec = lane(Side::Right, Side::Right);
    spec.profile = ProfilePreset::CamberLeft;
    let value = serde_json::to_value(&spec).unwrap();
    assert_eq!(value["profile"], ProfilePreset::CamberLeft.id());
}

#[test]
fn a_file_without_the_taper_into_the_pit_area_or_leave_angle_gets_the_defaults() {
    let mut value = serde_json::to_value(lane(Side::Right, Side::Right)).unwrap();
    value["exit"].as_object_mut().unwrap().remove("areaTaperM");
    value["exit"].as_object_mut().unwrap().remove("leaveDeg");
    value["exit"].as_object_mut().unwrap().remove("areaOffsetM");
    let back: PitLaneSpec = serde_json::from_value(value).unwrap();
    assert_eq!(back.exit.area_taper_m, crate::pit::DEFAULT_AREA_TAPER_M);
    assert_eq!(back.exit.leave_deg, crate::pit::DEFAULT_LEAVE_DEG);
    assert_eq!(back.exit.area_offset_m, crate::pit::DEFAULT_AREA_OFFSET_M);
}

#[test]
fn a_file_without_a_crossing_clearance_gets_the_default() {
    let mut value = serde_json::to_value(lane(Side::Right, Side::Left)).unwrap();
    assert_eq!(
        value["entry"]["clearanceM"],
        json!(crate::pit::DEFAULT_CROSSING_CLEARANCE_M)
    );
    value["entry"].as_object_mut().unwrap().remove("clearanceM");
    let back: PitLaneSpec = serde_json::from_value(value).unwrap();
    assert_eq!(
        back.entry.clearance_m,
        crate::pit::DEFAULT_CROSSING_CLEARANCE_M
    );
}

#[test]
fn a_single_column_is_not_saved_and_an_old_save_reads_as_one() {
    let spec = lane(Side::Right, Side::Right);
    let saved = serde_json::to_value(&spec).unwrap();
    assert!(saved["boxes"].get("columns").is_none());
    assert_eq!(
        serde_json::from_value::<PitLaneSpec>(saved)
            .unwrap()
            .boxes
            .columns,
        1
    );
    // Two columns are saved and read back.
    let mut two = spec;
    two.boxes.columns = 2;
    let back: PitLaneSpec = serde_json::from_value(serde_json::to_value(&two).unwrap()).unwrap();
    assert_eq!(back.boxes.columns, 2);
}

#[test]
fn effective_columns_stay_from_one_to_the_most_a_lane_holds() {
    let mut boxes = lane(Side::Right, Side::Right).boxes;
    for (asked, laid) in [
        (0, 1),
        (1, 1),
        (crate::pit::ACTIVE_COLUMNS, crate::pit::ACTIVE_COLUMNS),
        (99, crate::pit::ACTIVE_COLUMNS),
    ] {
        boxes.columns = asked;
        assert_eq!(boxes.effective_columns(), laid);
    }
}
