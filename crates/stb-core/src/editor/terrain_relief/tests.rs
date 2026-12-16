//! Unit tests for the parent module.
use serde_json::json;

use super::*;
use crate::editor::{FileMeta, open_file};
use crate::pit::test_support::{ids, stadium_spec};

/// The stadium document with no relief.
fn document() -> Document {
    Document::from_track(stadium_spec(), ids(), FileMeta::default())
}

/// Settings a little off the defaults.
fn hilly() -> Relief {
    Relief {
        seed: 42,
        height_m: 30.0,
        feature_m: 250.0,
        roughness: 0.6,
    }
}

#[test]
fn take_relief_reads_good_settings_and_leaves_bad_ones_as_extras() {
    // A good field is taken out; a missing one is None; bad ones stay as extras.
    let mut extras = Map::new();
    extras.insert(RELIEF_FIELD.to_owned(), json!(hilly()));
    assert_eq!(take_relief(&mut extras), Some(hilly()));
    assert!(!extras.contains_key(RELIEF_FIELD));
    assert_eq!(take_relief(&mut Map::new()), None);
    for bad in [
        json!("rolling"),
        json!({"seed": 1, "heightM": 500.0, "featureM": 400.0, "roughness": 0.5}),
    ] {
        let mut extras = Map::new();
        extras.insert(RELIEF_FIELD.to_owned(), bad.clone());
        assert_eq!(take_relief(&mut extras), None);
        assert_eq!(extras[RELIEF_FIELD], bad);
    }
}

#[test]
fn set_relief_refuses_bad_settings_and_changes_nothing() {
    // Good settings are kept, bad ones refused with the old ones left, None clears.
    let mut doc = document();
    assert_eq!(doc.relief(), None);
    doc.set_relief(Some(hilly())).unwrap();
    assert_eq!(doc.relief(), Some(hilly()));
    let bad = Relief {
        feature_m: f64::NAN,
        ..hilly()
    };
    assert!(doc.set_relief(Some(bad)).is_err());
    assert_eq!(doc.relief(), Some(hilly()));
    doc.set_relief(None).unwrap();
    assert_eq!(doc.relief(), None);
}

#[test]
fn relief_is_saved_only_when_on_and_opens_again() {
    // No field without relief; with it, a save and reopen keeps it.
    let mut save = Map::new();
    document().write_relief(&mut save);
    assert!(save.is_empty());
    let mut doc = document();
    doc.set_relief(Some(hilly())).unwrap();
    let text = doc.to_file_text("t", "2026-12-16T00:00:00Z");
    assert!(text.contains(RELIEF_FIELD));
    let back = open_file(&text).unwrap();
    assert_eq!(back.relief(), Some(hilly()));
}

#[test]
fn a_drag_is_one_undo_step_and_turning_on_is_its_own() {
    // On, then two quick setting changes: two undo steps, and the layout never moves.
    let mut ed = Editor::default();
    ed.open(document(), 0).unwrap();
    let samples = ed.layout().samples.clone();
    ed.set_relief(Some(Relief::default()), 1_000).unwrap();
    ed.set_relief(Some(hilly()), 1_100).unwrap();
    let rougher = Relief {
        roughness: 0.7,
        ..hilly()
    };
    ed.set_relief(Some(rougher), 1_200).unwrap();
    assert_eq!(ed.document().relief(), Some(rougher));
    assert_eq!(ed.layout().samples, samples);
    assert!(ed.undo());
    assert_eq!(ed.document().relief(), Some(Relief::default()));
    assert!(ed.undo());
    assert_eq!(ed.document().relief(), None);
    // Turning off right after a change is still a step of its own.
    ed.set_relief(Some(hilly()), 5_000).unwrap();
    ed.set_relief(None, 5_050).unwrap();
    assert!(ed.undo());
    assert_eq!(ed.document().relief(), Some(hilly()));
    assert!(
        ed.set_relief(
            Some(Relief {
                seed: u32::MAX,
                ..hilly()
            }),
            9_000
        )
        .is_err()
    );
}

#[test]
fn an_unreadable_saved_relief_is_dropped_by_the_first_edit() {
    // A bad field stays as an extra on open; turning relief on and off removes it.
    let mut doc = document();
    doc.meta
        .scenario_extras
        .insert(RELIEF_FIELD.to_owned(), json!("rolling"));
    doc.set_relief(Some(hilly())).unwrap();
    doc.set_relief(None).unwrap();
    let mut save = Map::new();
    doc.write_relief(&mut save);
    assert!(save.is_empty());
    assert!(!doc.meta.scenario_extras.contains_key(RELIEF_FIELD));
}
