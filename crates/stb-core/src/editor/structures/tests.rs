//! Unit tests for the parent module.
use super::*;
use crate::editor::FileMeta;
use crate::pit::test_support::{ids, stadium_spec};

/// A document holding the stadium.
fn doc() -> Document {
    Document::from_track(stadium_spec(), ids(), FileMeta::default())
}

#[test]
fn field_names_round_trip_and_ranges_match_the_checks() {
    for field in StructureField::ALL {
        assert_eq!(StructureField::from_name(field.name()), Some(field));
        let (lo, hi) = field.range();
        assert!(lo < hi);
        // The ends of the range are accepted and a hair outside is refused.
        let mut d = doc();
        let id = d.add_structure(StructureKind::Building, 0.0, 0.0).unwrap();
        assert!(d.set_structure_field(&id, field, lo.max(1.0)).is_ok());
        if field != StructureField::Rotation {
            assert!(d.set_structure_field(&id, field, hi).is_ok());
            assert!(d.set_structure_field(&id, field, hi + 1.0).is_err());
        }
    }
    assert_eq!(StructureField::from_name("colour"), None);
}

#[test]
fn rotation_wraps_into_one_turn() {
    let mut d = doc();
    let id = d.add_structure(StructureKind::Wall, 0.0, 0.0).unwrap();
    d.set_structure_field(&id, StructureField::Rotation, -90.0)
        .unwrap();
    assert_eq!(d.structures()[0].rotation_deg, 270.0);
    d.set_structure_field(&id, StructureField::Rotation, 450.0)
        .unwrap();
    assert_eq!(d.structures()[0].rotation_deg, 90.0);
}

#[test]
fn ids_count_up_and_an_add_past_the_limit_is_refused() {
    let mut d = doc();
    let a = d
        .add_structure(StructureKind::Grandstand, 1.0, 2.0)
        .unwrap();
    let b = d.add_structure(StructureKind::Gantry, 3.0, 4.0).unwrap();
    assert_eq!((a.as_str(), b.as_str()), ("s1", "s2"));
    d.remove_structure("s1").unwrap();
    // The next id is past the largest in use, so a removed id's number is not reused below it.
    assert_eq!(
        d.add_structure(StructureKind::Wall, 0.0, 0.0).unwrap(),
        "s3"
    );
    while d.structures().len() < MAX_STRUCTURES {
        d.add_structure(StructureKind::Wall, 0.0, 0.0).unwrap();
    }
    assert!(d.add_structure(StructureKind::Wall, 0.0, 0.0).is_err());
    assert!(
        doc()
            .add_structure(StructureKind::Wall, 1.0e9, 0.0)
            .is_err()
    );
}

#[test]
fn edits_check_first_and_unknown_ids_are_refused() {
    let mut d = doc();
    let id = d.add_structure(StructureKind::Building, 0.0, 0.0).unwrap();
    let before = d.structures().to_vec();
    assert!(d.move_structure(&id, f64::NAN, 0.0).is_err());
    assert!(
        d.set_structure_field(&id, StructureField::Width, 0.0)
            .is_err()
    );
    assert_eq!(d.structures(), before);
    assert!(d.move_structure("nope", 0.0, 0.0).is_err());
    assert!(d.set_structure_kind("nope", StructureKind::Wall).is_err());
    assert!(d.remove_structure("nope").is_err());
    assert!(d.set_structure_collides("nope", false).is_err());
    assert!(d.structures()[0].collides);
    d.set_structure_collides(&id, false).unwrap();
    assert!(!d.structures()[0].collides);
    assert!(d.set_structure_on_road("nope", true).is_err());
    assert!(!d.structures()[0].on_road);
    d.set_structure_on_road(&id, true).unwrap();
    assert!(d.structures()[0].on_road);
    d.move_structure(&id, 5.0, -6.0).unwrap();
    d.set_structure_kind(&id, StructureKind::Gantry).unwrap();
    let s = &d.structures()[0];
    assert_eq!((s.x, s.z, s.kind), (5.0, -6.0, StructureKind::Gantry));
}

#[test]
fn structures_save_and_load_and_a_bad_field_is_kept_as_read() {
    let mut d = doc();
    d.add_structure(StructureKind::Grandstand, 10.0, 20.0)
        .unwrap();
    let mut save = Map::new();
    d.write_structures(&mut save);
    let mut extras = save.clone();
    assert_eq!(take_structures(&mut extras), d.structures());
    assert!(!extras.contains_key(DECOR_FIELD));
    // None means no field at all.
    let mut empty = Map::new();
    doc().write_structures(&mut empty);
    assert!(empty.is_empty());
    // Unreadable, out of range and duplicated lists stay in the extras.
    let good = save[DECOR_FIELD][0].clone();
    let mut bad_range = good.clone();
    bad_range["widthM"] = json!(0.0);
    for bad in [json!("x"), json!([bad_range]), json!([good.clone(), good])] {
        let mut extras = Map::new();
        extras.insert(DECOR_FIELD.to_owned(), bad.clone());
        assert!(take_structures(&mut extras).is_empty());
        assert_eq!(extras[DECOR_FIELD], bad);
    }
    assert!(take_structures(&mut Map::new()).is_empty());
}

#[test]
fn the_export_spec_carries_the_structures() {
    let mut editor = Editor::default();
    editor.open(doc(), 0).unwrap();
    editor
        .add_structure(StructureKind::Gantry, (3.0, 4.0), 1)
        .unwrap();
    let spec = editor.with_structures(ExportSpec::new("t"));
    assert_eq!(spec.scene.structures, editor.document().structures());
    assert_eq!(spec.scene.structures.len(), 1);
}

#[test]
fn each_field_reads_back_what_it_sets() {
    let mut d = doc();
    let id = d.add_structure(StructureKind::Building, 0.0, 0.0).unwrap();
    for (field, value) in [
        (StructureField::Rotation, 45.0),
        (StructureField::Width, 12.0),
        (StructureField::Depth, 7.0),
        (StructureField::Height, 9.0),
    ] {
        d.set_structure_field(&id, field, value).unwrap();
        assert_eq!(field.get(&d.structures()[0]), value);
    }
}

#[test]
fn an_old_save_with_a_structures_field_migrates_to_decor() {
    let mut d = doc();
    d.add_structure(StructureKind::Wall, 1.0, 2.0).unwrap();
    let mut save = Map::new();
    d.write_structures(&mut save);
    // An older file holds the same list under the old field name.
    let mut old = Map::new();
    old.insert(
        LEGACY_STRUCTURES_FIELD.to_owned(),
        save[DECOR_FIELD].clone(),
    );
    assert_eq!(take_structures(&mut old), d.structures());
    assert!(old.is_empty());
    // Writing it again uses the new field only.
    let mut again = Map::new();
    d.write_structures(&mut again);
    assert!(again.contains_key(DECOR_FIELD) && !again.contains_key(LEGACY_STRUCTURES_FIELD));
}

#[test]
fn a_hand_edit_takes_an_auto_item_but_locking_does_not() {
    let mut d = doc();
    let id = d.add_structure(StructureKind::Cone, 0.0, 0.0).unwrap();
    d.structures[0].origin = DecorOrigin::Auto;
    d.set_structure_locked(&id, true).unwrap();
    assert!(d.structures()[0].locked);
    assert_eq!(d.structures()[0].origin, DecorOrigin::Auto);
    d.move_structure(&id, 5.0, 5.0).unwrap();
    assert_eq!(d.structures()[0].origin, DecorOrigin::Hand);
    assert!(d.set_structure_locked("nope", true).is_err());
}

#[test]
fn a_sign_face_is_edited_and_follows_the_kind() {
    let mut d = doc();
    let id = d
        .add_structure(StructureKind::BrakingBoard, 0.0, 0.0)
        .unwrap();
    let mut face = d.structures()[0].face.clone().unwrap();
    face.text = "50".into();
    d.set_structure_face(&id, face.clone()).unwrap();
    assert_eq!(d.structures()[0].face.as_ref().unwrap().text, "50");
    // A face that cannot be drawn is refused and the sign is unchanged.
    face.text = "5~".into();
    assert!(d.set_structure_face(&id, face).is_err());
    assert_eq!(d.structures()[0].face.as_ref().unwrap().text, "50");
    // Another sign kind keeps the words; a non-sign kind drops the face; back again gets a new one.
    d.set_structure_kind(&id, StructureKind::Hoarding).unwrap();
    assert_eq!(d.structures()[0].face.as_ref().unwrap().text, "50");
    d.set_structure_kind(&id, StructureKind::Cone).unwrap();
    assert!(d.structures()[0].face.is_none());
    d.set_structure_kind(&id, StructureKind::Banner).unwrap();
    assert_eq!(d.structures()[0].face.as_ref().unwrap().text, "START");
    // A non-sign cannot be given a face.
    let cone = d.add_structure(StructureKind::Cone, 9.0, 9.0).unwrap();
    let face = SignFace::default_for(StructureKind::Banner).unwrap();
    assert!(d.set_structure_face(&cone, face).is_err());
}

#[test]
fn changing_the_kind_drops_a_model_that_no_longer_fits_and_keeps_one_that_does() {
    let mut d = doc();
    let id = d
        .add_structure(StructureKind::Grandstand, 0.0, 0.0)
        .unwrap();
    d.set_structure_model(&id, Some("grandstand")).unwrap();
    // The same kind keeps its model.
    d.set_structure_kind(&id, StructureKind::Grandstand)
        .unwrap();
    assert_eq!(d.structures()[0].model.as_deref(), Some("grandstand"));
    // Another kind cannot use it.
    d.set_structure_kind(&id, StructureKind::Wall).unwrap();
    assert_eq!(d.structures()[0].model, None);
}
