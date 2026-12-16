//! Unit tests for the parent module.
use super::*;
use crate::editor::FileMeta;
use crate::pit::test_support::{ids, stadium, stadium_spec};

/// The stadium document and layout.
fn setup() -> (Document, Layout) {
    (
        Document::from_track(stadium_spec(), ids(), FileMeta::default()),
        stadium(),
    )
}

/// The lap distance of every slice, ascending.
fn places(doc: &Document, layout: &Layout) -> Vec<f64> {
    let mut all: Vec<f64> = doc
        .profile_slices()
        .iter()
        .filter_map(|v| lap_s(&v.at, doc.ids(), layout))
        .collect();
    all.sort_by(f64::total_cmp);
    all
}

#[test]
fn a_corner_wants_camber_into_the_turn_and_a_straight_none() {
    let (doc, _) = setup();
    assert!(doc.camber_preset_for("e2").is_some());
    assert_eq!(doc.camber_preset_for("e1"), None);
    assert_eq!(doc.camber_preset_for("e9"), None);
}

#[test]
fn an_element_is_held_with_ramps_either_side() {
    // Four slices: default ramp in, held start, held end, default ramp out.
    let (mut doc, layout) = setup();
    let shape = ProfileShape::preset(ProfilePreset::CamberLeft);
    let added = doc
        .apply_profile_to_element("e2", &shape, 40.0, &layout)
        .unwrap();
    assert_eq!(added, 4);
    let at = places(&doc, &layout);
    let (from, to) = doc.element_span("e2", &layout).unwrap();
    assert!((at[0] - (from - 40.0)).abs() < 0.5 && (at[3] - (to + 40.0)).abs() < 0.5);
    let held = doc
        .profile_slices()
        .iter()
        .filter(|v| v.shape == shape)
        .count();
    assert_eq!(held, 2);
}

#[test]
fn applying_again_replaces_the_old_slices_in_the_stretch() {
    let (mut doc, layout) = setup();
    doc.add_profile_slice(Station::new("e2", 0.5), &layout)
        .unwrap();
    let shape = ProfileShape::preset(ProfilePreset::Crowned);
    doc.apply_profile_to_element("e2", &shape, 0.0, &layout)
        .unwrap();
    // No ramp: only the two held slices remain.
    assert_eq!(doc.profile_slices().len(), 2);
    doc.apply_profile_to_element("e2", &shape, 20.0, &layout)
        .unwrap();
    assert_eq!(doc.profile_slices().len(), 4);
}

#[test]
fn a_huge_ramp_is_cut_short_on_a_circuit_and_bad_asks_are_refused() {
    let (mut doc, layout) = setup();
    let shape = ProfileShape::default();
    doc.apply_profile_to_element("e1", &shape, MAX_RAMP_M, &layout)
        .unwrap();
    assert!(doc.profile_slices().len() >= 2);
    assert!(
        doc.apply_profile_to_element("e9", &shape, 1.0, &layout)
            .is_err()
    );
    assert!(
        doc.apply_profile_to_element("e1", &shape, -1.0, &layout)
            .is_err()
    );
    assert!(
        doc.apply_profile_to_element("e1", &shape, f64::NAN, &layout)
            .is_err()
    );
}

#[test]
fn the_editor_applies_in_one_undo_step() {
    let mut editor = Editor::default();
    editor
        .open(
            Document::from_track(stadium_spec(), ids(), FileMeta::default()),
            0,
        )
        .unwrap();
    let shape = ProfileShape::preset(ProfilePreset::CamberRight);
    editor
        .apply_profile_to_element("e2", &shape, 30.0, 1_000)
        .unwrap();
    assert_eq!(editor.document().profile_slices().len(), 4);
    editor.undo();
    assert!(editor.document().profile_slices().is_empty());
}
