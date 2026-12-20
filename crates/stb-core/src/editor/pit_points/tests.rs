//! Unit tests for pit lane places, settings and blend points.

use serde_json::json;

use super::*;
use crate::pit::PitError;

/// The default document with a pit lane beside element 0.
fn with_pit() -> Document {
    let mut doc = Document::default();
    doc.add_pit_lane(0).unwrap();
    doc
}

/// The pit lane of `doc`.
fn pit(doc: &Document) -> &PitLaneSpec {
    doc.pit_lane().unwrap()
}

#[test]
fn places_move_to_any_element_and_either_side() {
    let mut doc = with_pit();
    doc.set_pit_place(PitPlace::Merge(PitEnd::Exit), 2, 0.25, Side::Left)
        .unwrap();
    doc.set_pit_place(PitPlace::Body, 1, 0.5, Side::Right)
        .unwrap();
    let exit = &pit(&doc).exit.at;
    assert_eq!(
        (
            exit.station.element.as_str(),
            exit.station.fraction,
            exit.side
        ),
        ("e3", 0.25, Side::Left)
    );
    assert_eq!(pit(&doc).anchor.at.station.element, "e2");
    // Exit is now on the other side from the body: it crosses the track.
    assert!(pit(&doc).crosses_track(PitEnd::Exit));
    assert_eq!(
        doc.set_pit_place(PitPlace::Body, 7, 0.5, Side::Left),
        Err(EditError::NoSuchElement(7))
    );
    assert!(matches!(
        doc.set_pit_place(PitPlace::Merge(PitEnd::Entry), 0, 2.0, Side::Left),
        Err(EditError::Pit(PitError::OutOfRange { .. }))
    ));
}

#[test]
fn every_listed_setting_can_be_set() {
    let mut doc = with_pit();
    let values = [
        json!("left"),
        json!(20.0),
        json!(5.0),
        json!("right"),
        json!(60.0),
        json!(9.0),
        json!(8.0),
        json!(25.0),
        json!(10.0),
        json!(-3.5),
        json!(6.5),
        json!(0.5),
        json!(0.9),
        json!(2.5),
        json!(14.0),
        json!(1.5),
        json!("left"),
        json!(70.0),
        json!(11.0),
        json!(12.5),
        json!(30.0),
        json!(5.0),
        json!(4.5),
        json!(9.0),
        json!(0.6),
        json!(1.4),
        json!(3.0),
        json!(16.0),
        json!(1.8),
        json!(8),
        json!(15.0),
        json!(10.0),
        json!("left"),
        json!(2),
        json!(80.0),
        json!(-20.0),
        json!(25.0),
        json!(0.2),
        json!(5.5),
        json!(2.5),
        json!(7.0),
        json!(3.0),
    ];
    // The profile and the area width have their own test: they are not plain save fields.
    let plain: Vec<&&str> = PIT_SETTINGS
        .iter()
        .filter(|p| **p != PROFILE_SETTING && **p != BODY_WIDTH_SETTING)
        .collect();
    assert_eq!(values.len(), plain.len());
    for (path, value) in plain.into_iter().zip(values) {
        doc.set_pit_setting(path, value.clone()).unwrap();
        let form = serde_json::to_value(pit(&doc)).unwrap();
        assert_eq!(form.pointer(path), Some(&value), "{path}");
    }
}

#[test]
fn unknown_settings_wrong_types_and_bad_values_are_refused() {
    let mut doc = with_pit();
    let unknown = doc
        .set_pit_setting("/elements/0/widthM", json!(9.0))
        .unwrap_err();
    assert!(unknown.to_string().contains("no setting"));
    let wrong = doc.set_pit_setting("/boxes/side", json!(3)).unwrap_err();
    assert!(wrong.to_string().contains("bad value"));
    assert!(matches!(
        doc.set_pit_setting("/limiter/speedKmh", json!(500.0)),
        Err(EditError::Pit(PitError::OutOfRange { .. }))
    ));
}

#[test]
fn blend_points_add_move_remove_and_reset() {
    let mut doc = with_pit();
    let a = doc.add_blend_point(PitEnd::Entry, 0.3, 1.0).unwrap();
    let b = doc.add_blend_point(PitEnd::Entry, 0.6, -2.0).unwrap();
    let c = doc.add_blend_point(PitEnd::Exit, 0.5, 0.0).unwrap();
    assert_eq!((a.as_str(), b.as_str(), c.as_str()), ("n1", "n2", "n1"));
    doc.move_blend_point(PitEnd::Entry, &b, 0.7, 3.0).unwrap();
    let moved = &pit(&doc).entry.points[1];
    assert_eq!((moved.along, moved.offset_m), (0.7, 3.0));
    assert!(doc.move_blend_point(PitEnd::Entry, "n9", 0.5, 0.0).is_err());
    assert!(doc.add_blend_point(PitEnd::Exit, 0.0, 0.0).is_err());
    doc.remove_blend_point(PitEnd::Entry, &a).unwrap();
    assert_eq!(pit(&doc).entry.points.len(), 1);
    // A removed id is not handed out while a larger one is in use.
    assert_eq!(doc.add_blend_point(PitEnd::Entry, 0.2, 0.0).unwrap(), "n3");
    doc.reset_blend(PitEnd::Entry).unwrap();
    assert!(pit(&doc).entry.points.is_empty());
    assert_eq!(pit(&doc).exit.points.len(), 1);
}

#[test]
fn next_blend_id_ignores_odd_ids() {
    let odd = BlendPoint {
        id: "x".to_owned(),
        along: 0.5,
        offset_m: 0.0,
    };
    assert_eq!(next_blend_id(&[odd]), "n1");
    assert_eq!(next_blend_id(&[]), "n1");
}

#[test]
fn counts_take_whole_floats_from_sliders() {
    let mut doc = with_pit();
    doc.set_pit_setting("/boxes/count", json!(7.0)).unwrap();
    assert_eq!(pit(&doc).boxes.count, 7);
    assert!(doc.set_pit_setting("/boxes/count", json!(7.5)).is_err());
    assert_eq!(whole_if_counted(&json!(3), json!(-1.0)), json!(-1.0));
    assert_eq!(whole_if_counted(&json!(3.5), json!(2.0)), json!(2.0));
}

#[test]
fn the_anchor_moves_with_its_gap_in_one_edit() {
    let mut doc = with_pit();
    doc.set_pit_anchor(2, 0.4, Side::Left, 30.0).unwrap();
    let anchor = &pit(&doc).anchor;
    assert_eq!(
        (
            anchor.at.station.element.as_str(),
            anchor.at.side,
            anchor.gap_m
        ),
        ("e3", Side::Left, 30.0)
    );
    // A bad gap is refused and the place is left as it was.
    let before = pit(&doc).clone();
    assert!(doc.set_pit_anchor(0, 0.1, Side::Right, -1.0).is_err());
    assert_eq!(pit(&doc), &before);
    assert_eq!(
        doc.set_pit_anchor(9, 0.1, Side::Right, 1.0),
        Err(EditError::NoSuchElement(9))
    );
}

#[test]
fn the_area_width_sets_every_body_element_and_the_profile_a_preset() {
    let mut doc = with_pit();
    doc.insert_pit_element(crate::editor::ElementKind::Straight, 1)
        .unwrap();
    doc.set_pit_setting(BODY_WIDTH_SETTING, json!(14.0))
        .unwrap();
    assert!(pit(&doc).elements.iter().all(|e| e.spec.width_m() == 14.0));
    doc.set_pit_setting(PROFILE_SETTING, json!("crowned"))
        .unwrap();
    assert_eq!(pit(&doc).profile, crate::surface::ProfilePreset::Crowned);
    assert!(
        doc.set_pit_setting(PROFILE_SETTING, json!("steep"))
            .is_err()
    );
    assert!(
        doc.set_pit_setting(BODY_WIDTH_SETTING, json!("wide"))
            .is_err()
    );
    assert!(
        doc.set_pit_setting(BODY_WIDTH_SETTING, json!(500.0))
            .is_err()
    );
}

#[test]
fn moving_the_body_across_takes_its_merges_and_boxes() {
    let mut doc = with_pit();
    let old = doc.pit_lane().unwrap().anchor.at.side;
    let new = old.opposite();
    doc.set_pit_setting(BODY_SIDE_SETTING, serde_json::to_value(new).unwrap())
        .unwrap();
    let pit = doc.pit_lane().unwrap();
    for side in [
        pit.anchor.at.side,
        pit.entry.at.side,
        pit.exit.at.side,
        pit.boxes.side,
    ] {
        assert_eq!(side, new);
    }
    assert!(
        doc.set_pit_setting(BODY_SIDE_SETTING, serde_json::json!(3))
            .is_err()
    );
}
