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
    assert!(!extras.contains_key(STRUCTURES_FIELD));
    // None means no field at all.
    let mut empty = Map::new();
    doc().write_structures(&mut empty);
    assert!(empty.is_empty());
    // Unreadable, out of range and duplicated lists stay in the extras.
    let good = save[STRUCTURES_FIELD][0].clone();
    let mut bad_range = good.clone();
    bad_range["widthM"] = json!(0.0);
    for bad in [json!("x"), json!([bad_range]), json!([good.clone(), good])] {
        let mut extras = Map::new();
        extras.insert(STRUCTURES_FIELD.to_owned(), bad.clone());
        assert!(take_structures(&mut extras).is_empty());
        assert_eq!(extras[STRUCTURES_FIELD], bad);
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
