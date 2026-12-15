//! Unit tests for the parent module.
use super::*;
use crate::editor::FileMeta;
use crate::ground::{DEFAULT_GRAVEL_WIDTH_M, DEFAULT_RUNOFF_WIDTH_M, SurfaceKind};
use crate::layout::build_layout;
use crate::pit::Side;
use crate::pit::test_support::{ids, stadium_spec};

/// The stadium document and its layout, with no areas.
fn stadium() -> (Document, Layout) {
    let doc = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    let layout = build_layout(doc.track()).unwrap();
    (doc, layout)
}

#[test]
fn every_corner_gets_gravel_with_asphalt_over_it() {
    let (mut doc, layout) = stadium();
    assert_eq!(doc.place_default_areas(&layout).unwrap(), 4);
    let areas = doc.runoff_areas();
    let surfaces: Vec<SurfaceKind> = areas.iter().map(|a| a.surface).collect();
    assert_eq!(
        surfaces,
        [
            SurfaceKind::Gravel,
            SurfaceKind::Asphalt,
            SurfaceKind::Gravel,
            SurfaceKind::Asphalt
        ]
    );
    // The hairpins turn left, so every area is on the right, with the asphalt above the gravel.
    assert!(areas.iter().all(|a| a.side == Side::Right));
    assert!(areas[1].layer > areas[0].layer);
    let width = |i: usize| areas[i].points[0].offset_m;
    assert_eq!(width(0), DEFAULT_GRAVEL_WIDTH_M);
    assert_eq!(width(1), DEFAULT_RUNOFF_WIDTH_M);
}

#[test]
fn placing_again_replaces_the_areas() {
    let (mut doc, layout) = stadium();
    doc.place_default_areas(&layout).unwrap();
    doc.place_default_areas(&layout).unwrap();
    assert_eq!(doc.runoff_areas().len(), 4);
    assert_eq!(doc.runoff_areas()[0].id, "a1");
}

#[test]
fn a_layout_with_no_corners_keeps_the_areas_it_had() {
    let (mut doc, layout) = stadium();
    doc.place_default_areas(&layout).unwrap();
    let mut spec = stadium_spec();
    spec.elements.truncate(1);
    spec.closed = false;
    let straight = build_layout(&spec).unwrap();
    let error = doc.place_default_areas(&straight).unwrap_err();
    assert!(error.to_string().contains("no corners"));
    assert_eq!(doc.runoff_areas().len(), 4);
}

#[test]
fn the_editor_places_defaults_as_one_undo_step() {
    let mut editor = Editor::default();
    let (doc, _) = stadium();
    editor.open(doc, 0).unwrap();
    assert_eq!(editor.place_default_areas(10).unwrap(), 4);
    assert_eq!(editor.document().runoff_areas().len(), 4);
    assert!(editor.undo());
    assert!(editor.document().runoff_areas().is_empty());
}

#[test]
fn corners_past_the_most_areas_are_left_out() {
    // 17 laps' worth of the stadium's four elements is 34 hairpins, 68 areas: two short
    // of all of them, so the last corners are left out and none has half its layers.
    let mut spec = stadium_spec();
    let lap = spec.elements.clone();
    spec.elements = lap.iter().cycle().take(lap.len() * 17).cloned().collect();
    let element_ids: Vec<String> = (1..=spec.elements.len()).map(|i| format!("e{i}")).collect();
    let mut doc = Document::from_track(spec, element_ids, FileMeta::default());
    let layout = build_layout(doc.track()).unwrap();
    let placed = doc.place_default_areas(&layout).unwrap();
    assert_eq!(placed, MAX_AREAS);
    assert_eq!(placed % DEFAULT_LAYERS.len(), 0);
}
