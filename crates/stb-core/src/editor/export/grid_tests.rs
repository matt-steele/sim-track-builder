//! Unit tests for exporting the grid and pit box design from the editor (T-023).

use serde_json::json;

use super::*;
use crate::editor::{Document, FileMeta};
use crate::kn5::{NodeKind, read_kn5};
use crate::math::Vec3;
use crate::pit::test_support::{ids, stadium_spec};

/// The stadium with `settings` applied to its grid design.
fn editor(settings: &[(&str, serde_json::Value)]) -> Editor {
    let mut editor = Editor::default();
    let doc = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    editor.open(doc, 0).unwrap();
    for (name, value) in settings {
        editor.set_grid_setting(name, value.clone(), 0).unwrap();
    }
    editor
}

/// A small export spec, so the tests stay quick.
fn spec() -> ExportSpec {
    let mut spec = ExportSpec::new("grid");
    spec.texture_side = 16;
    spec
}

/// The position of every dummy whose name starts with `prefix`, in name order.
fn dummies(built: &BuiltTrack, prefix: &str) -> Vec<Vec3> {
    let kn5 = built
        .files
        .files
        .iter()
        .find(|f| f.path == "grid.kn5")
        .unwrap();
    let mut found: Vec<(String, Vec3)> = read_kn5(&kn5.bytes)
        .unwrap()
        .root
        .walk()
        .iter()
        .filter(|n| n.name.starts_with(prefix))
        .filter_map(|n| match n.kind {
            NodeKind::Dummy { matrix } => Some((n.name.clone(), matrix)),
            NodeKind::Mesh(_) => None,
        })
        .map(|(name, m)| {
            let p = Vec3::new(f64::from(m[12]), f64::from(m[13]), f64::from(m[14]));
            (name, p)
        })
        .collect();
    // Name order with numbers compared as numbers (`_2` before `_10`).
    found.sort_by_key(|(name, _)| name.rsplit('_').next().unwrap().parse::<u32>().ok());
    found.into_iter().map(|(_, p)| p).collect()
}

/// Plan distance between two points (ignoring height).
fn plan(a: Vec3, b: Vec3) -> f64 {
    (a.x - b.x).hypot(a.z - b.z)
}

#[test]
fn the_design_sets_how_many_slots_and_boxes_are_written() {
    let built = editor(&[("slots", json!(6)), ("boxes", json!(4))])
        .build_export(&spec())
        .unwrap();
    assert_eq!(dummies(&built, "AC_START_").len(), 6);
    assert_eq!(dummies(&built, "AC_PIT_").len(), 4);
    assert_eq!(built.wanted.grid_slots, 6);
    assert_eq!(built.marker_note(), None);
}

#[test]
fn three_abreast_rows_are_level_and_a_column_gap_apart() {
    let built = editor(&[
        ("slots", json!(6)),
        ("columns", json!(3)),
        ("rowStyle", json!("sideBySide")),
        ("columnGapM", json!(4.0)),
        ("rowGapM", json!(10.0)),
    ])
    .build_export(&spec())
    .unwrap();
    let slots = dummies(&built, "AC_START_");
    // Neighbours in a row are 4 m apart and the row ends 8 m apart, so they are level.
    assert!((plan(slots[0], slots[1]) - 4.0).abs() < 0.01);
    assert!((plan(slots[0], slots[2]) - 8.0).abs() < 0.01);
    // The next row starts 10 m behind the pole, in the pole's column.
    assert!((plan(slots[0], slots[3]) - 10.0).abs() < 0.01);
}

#[test]
fn a_grid_that_needs_more_straight_is_cut_and_noted() {
    // Single file with 30 m between cars: a dozen need far more than a 300 m straight.
    let built = editor(&[("columns", json!(1)), ("rowGapM", json!(30.0))])
        .build_export(&spec())
        .unwrap();
    assert!(built.markers.grid_slots < 12);
    let note = built.marker_note().expect("noted");
    assert!(note.contains("12 and 12"), "{note}");
}
