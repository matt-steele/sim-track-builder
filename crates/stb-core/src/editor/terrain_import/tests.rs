//! Unit tests for the parent module.
use std::sync::Arc;

use serde_json::json;

use super::*;
use crate::editor::{FileMeta, open_file};
use crate::ground::HeightGrid;
use crate::pit::test_support::{ids, stadium_spec};

/// The stadium document on flat ground.
fn document() -> Document {
    Document::from_track(stadium_spec(), ids(), FileMeta::default())
}

/// A small imported ramp.
fn ground() -> ImportedGround {
    let heights: Vec<f32> = (0..4)
        .flat_map(|r| (0..4).map(move |c| 100.0 + (c + r) as f32))
        .collect();
    ImportedGround {
        source: "ramp.tif".to_owned(),
        datum_m: 101.0,
        shift: (2.0, -3.0),
        grid: Arc::new(HeightGrid::from_heights(
            (-30.0, -30.0),
            20.0,
            (4, 4),
            &heights,
        )),
    }
}

#[test]
fn take_import_reads_good_fields_and_leaves_bad_ones_as_extras() {
    let mut extras = Map::new();
    extras.insert(
        IMPORT_FIELD.to_owned(),
        json!(ImportedGroundSave::from(&ground())),
    );
    assert_eq!(take_import(&mut extras), Some(ground()));
    assert!(!extras.contains_key(IMPORT_FIELD));
    assert_eq!(take_import(&mut Map::new()), None);
    for bad in [json!("hills"), json!({"source": "x"})] {
        let mut extras = Map::new();
        extras.insert(IMPORT_FIELD.to_owned(), bad.clone());
        assert_eq!(take_import(&mut extras), None);
        assert_eq!(extras[IMPORT_FIELD], bad);
    }
}

#[test]
fn set_imported_ground_refuses_bad_values_and_drops_a_bad_extra() {
    let mut doc = document();
    assert!(doc.imported_ground().is_none());
    doc.meta
        .scenario_extras
        .insert(IMPORT_FIELD.to_owned(), json!("hills"));
    doc.set_imported_ground(Some(ground())).unwrap();
    assert_eq!(doc.imported_ground(), Some(&ground()));
    assert!(!doc.meta.scenario_extras.contains_key(IMPORT_FIELD));
    let bad = ImportedGround {
        datum_m: f64::NAN,
        ..ground()
    };
    assert!(doc.set_imported_ground(Some(bad)).is_err());
    assert_eq!(doc.imported_ground(), Some(&ground()));
    doc.set_imported_ground(None).unwrap();
    assert!(doc.imported_ground().is_none());
}

#[test]
fn imported_ground_is_saved_only_when_there_and_opens_again() {
    let mut save = Map::new();
    document().write_imported_ground(&mut save);
    assert!(save.is_empty());
    let mut doc = document();
    doc.set_imported_ground(Some(ground())).unwrap();
    let text = doc.to_file_text("t", "2026-12-16T00:00:00Z");
    assert!(text.contains(IMPORT_FIELD));
    let back = open_file(&text).unwrap();
    assert_eq!(back.imported_ground(), Some(&ground()));
}
