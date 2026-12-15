//! Unit tests for the parent module.
use serde_json::json;

use super::*;
use crate::editor::{FileMeta, open_file};
use crate::ground::{BoundaryPoint, RoadRef, SurfaceKind};
use crate::layout::Station;
use crate::pit::Side;
use crate::pit::test_support::{ids, stadium_spec};

/// A gravel trap on the outside (right) of the first hairpin, `e2`.
fn trap(id: &str) -> RunoffArea {
    RunoffArea {
        id: id.to_owned(),
        name: "Gravel trap".to_owned(),
        surface: SurfaceKind::Gravel,
        layer: 1,
        road: RoadRef::Track,
        side: Side::Right,
        start: Station::new("e2", 0.1),
        end: Station::new("e2", 0.9),
        points: vec![
            BoundaryPoint {
                at: Station::new("e2", 0.3),
                offset_m: 20.0,
                height_offset_m: 0.0,
            },
            BoundaryPoint {
                at: Station::new("e2", 0.7),
                offset_m: 25.0,
                height_offset_m: 1.0,
            },
        ],
    }
}

/// The stadium document with `areas`.
fn document(areas: Vec<RunoffArea>) -> Document {
    let mut doc = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    doc.set_runoff_areas(areas).unwrap();
    doc
}

/// An editor holding the stadium with `areas`.
fn editor(areas: Vec<RunoffArea>) -> Editor {
    let mut editor = Editor::default();
    editor.open(document(areas), 0).unwrap();
    editor
}

/// Extras holding `value` as the areas field.
fn extras(value: Value) -> Map<String, Value> {
    let mut map = Map::new();
    map.insert(RUNOFF_FIELD.to_owned(), value);
    map
}

#[test]
fn areas_that_fit_are_taken_from_a_save() {
    let mut map = extras(json!([trap("a1")]));
    assert_eq!(take_runoff(&mut map, &ids()), vec![trap("a1")]);
    assert!(map.is_empty());
    assert!(take_runoff(&mut Map::new(), &ids()).is_empty());
}

#[test]
fn areas_that_do_not_fit_stay_as_read() {
    // Unreadable, on a missing element, or with a repeated id: left in the extras.
    let mut gone = trap("a1");
    gone.end.element = "e9".to_owned();
    for value in [
        json!("not a list"),
        json!([gone]),
        json!([trap("a1"), trap("a1")]),
    ] {
        let mut map = extras(value.clone());
        assert!(take_runoff(&mut map, &ids()).is_empty());
        assert_eq!(map[RUNOFF_FIELD], value);
    }
}

#[test]
fn setting_areas_checks_them_first() {
    let mut doc = document(vec![]);
    assert!(doc.set_runoff_areas(vec![trap("a1"), trap("a1")]).is_err());
    let too_many = (0..=MAX_AREAS).map(|i| trap(&format!("a{i}"))).collect();
    assert!(doc.set_runoff_areas(too_many).is_err());
    assert!(doc.runoff_areas().is_empty());
    doc.set_runoff_areas(vec![trap("a1")]).unwrap();
    assert_eq!(doc.runoff_areas(), &[trap("a1")]);
    assert!(fits(&[trap("a1"), trap("a2")], &ids()));
}

#[test]
fn areas_survive_saving_and_reopening() {
    let doc = document(vec![trap("a1"), trap("a2")]);
    let text = doc.to_file_text("Runoff", "2026-12-15T00:00:00Z");
    let back = open_file(&text).unwrap();
    assert_eq!(back.runoff_areas(), doc.runoff_areas());
    // With none, the field is left out.
    let mut save = Map::new();
    document(vec![]).write_runoff(&mut save);
    assert!(!save.contains_key(RUNOFF_FIELD));
}

#[test]
fn removing_an_element_drops_its_areas_until_undo() {
    // The trap sits on e2 (index 1); removing e3 keeps it.
    let mut ed = editor(vec![trap("a1")]);
    ed.remove(2, 0).unwrap();
    assert_eq!(ed.document().runoff_areas().len(), 1);
    ed.remove(1, 10_000).unwrap();
    assert!(ed.document().runoff_areas().is_empty());
    assert!(ed.undo());
    assert_eq!(ed.document().runoff_areas().len(), 1);
}

#[test]
fn reversing_the_track_keeps_areas_on_the_same_ground() {
    let mut ed = editor(vec![trap("a1")]);
    let before = ed.runoff_outlines().unwrap().remove(0).unwrap();
    ed.reverse_direction(0).unwrap();
    assert_eq!(ed.document().runoff_areas()[0].side, Side::Left);
    let after = ed.runoff_outlines().unwrap().remove(0).unwrap();
    // The seam runs the other way over the same road edge.
    let (a, b) = (before.seam[0], *after.seam.last().unwrap());
    assert!(
        (a.x - b.x).abs() < 0.05 && (a.y - b.y).abs() < 0.05,
        "{a:?} vs {b:?}"
    );
    assert_eq!(before.seam.len(), after.seam.len());
}

#[test]
fn outlines_come_from_the_current_layout() {
    let mut broken = trap("a2");
    broken.points.clear();
    let ed = editor(vec![trap("a1"), broken]);
    let all = ed.runoff_outlines().unwrap();
    assert!(all[0].is_ok());
    assert_eq!(all[1], Err(AreaError::PointCount));
}
