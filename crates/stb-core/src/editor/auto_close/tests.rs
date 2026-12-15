//! Unit tests for auto-close in the editor.

use super::*;
use crate::editor::{PRESET_COUNT, open_preset};
use crate::grid::GridShape;
use crate::layout::{ElementSpec, MAX_LAYOUT_LENGTH_M, StraightSpec};
use crate::scene::{SMALLEST_MARKERS, marker_extent, straightest_start};

/// An editor holding preset `index`.
fn preset(index: usize) -> Editor {
    let mut editor = Editor::default();
    editor
        .open(open_preset(index).unwrap().unwrap(), 0)
        .unwrap();
    editor
}

#[test]
fn every_preset_auto_closes_as_one_undo_step() {
    for index in 0..PRESET_COUNT {
        let mut editor = preset(index);
        assert!(editor.can_auto_close(), "preset {index} is open");
        let before = editor.document().clone();
        let count = before.track().elements.len();
        editor.auto_close(1_000).unwrap();
        // Closed, with the user's elements untouched and the new ones after them.
        assert!(
            editor.layout().closed && !editor.can_auto_close(),
            "preset {index}"
        );
        assert_eq!(
            &editor.document().track().elements[..count],
            &before.track().elements[..]
        );
        assert_eq!(&editor.document().ids()[..count], before.ids());
        assert!(editor.document().track().elements.len() > count);
        // The selection stays where it was (U-07), and one undo puts everything back.
        assert_eq!(editor.selected(), None);
        assert!(editor.undo());
        assert_eq!(editor.document(), &before);
    }
}

#[test]
fn a_closed_layout_is_left_alone() {
    let mut editor = preset(0);
    let open = editor.document().clone();
    editor.auto_close(1_000).unwrap();
    let closed = editor.document().clone();
    editor.auto_close(5_000).unwrap();
    assert_eq!(editor.document(), &closed);
    // The second press recorded nothing: one undo is back to the open preset.
    assert!(editor.undo());
    assert_eq!(editor.document(), &open);
}

#[test]
fn ends_that_already_meet_just_close() {
    let mut editor = preset(0);
    editor.auto_close(1_000).unwrap();
    // Opening the circuit again leaves ends that meet: auto-close only closes it.
    editor.set_closed(false, 5_000).unwrap();
    let count = editor.document().track().elements.len();
    assert!(editor.can_auto_close());
    editor.select(None).unwrap();
    editor.auto_close(9_000).unwrap();
    assert!(editor.layout().closed);
    assert_eq!(editor.document().track().elements.len(), count);
    assert_eq!(editor.selected(), None);
}

#[test]
fn a_layout_with_no_closing_path_is_refused_unchanged() {
    // Two straights near the length limit: any closing path makes it too long.
    let text = format!(
        r#"{{"format": "stb-track", "version": 2, "track": {{"elements": [
        {{"kind": "straight", "widthM": 10, "lengthM": {}}},
        {{"kind": "straight", "widthM": 10, "lengthM": 4}}]}}}}"#,
        MAX_LAYOUT_LENGTH_M - 5.0
    );
    let mut editor = Editor::default();
    editor
        .open(crate::editor::open_file(&text).unwrap(), 0)
        .unwrap();
    let before = editor.document().clone();
    let err = editor.auto_close(1_000).unwrap_err();
    assert_eq!(err, EditError::BadField(AUTO_CLOSE_REFUSAL.to_owned()));
    assert_eq!(editor.document(), &before);
}

/// An open kart hairpin: 5 m wide, with no straight long enough for the grid.
const KART: &str = r#"{"format": "stb-track", "version": 2, "track": {"elements": [
    {"kind": "straight", "widthM": 5, "lengthM": 30},
    {"kind": "corner", "widthM": 5, "direction": "right", "tightness": 1, "turnDeg": 180,
      "radiusChange": 0, "widthChange": 0, "apexType": "single"},
    {"kind": "straight", "widthM": 5, "lengthM": 40}]}}"#;

#[test]
fn a_track_with_no_room_for_the_grid_gets_a_lead_straight() {
    let mut editor = Editor::default();
    editor
        .open(crate::editor::open_file(KART).unwrap(), 0)
        .unwrap();
    editor.auto_close(1_000).unwrap();
    let track = editor.document().track();
    assert_eq!(
        track.elements[3],
        ElementSpec::Straight(StraightSpec {
            width_m: 5.0,
            length_m: Some(grid_lead_m(&GridShape::default())),
        })
    );
    let line = editor.layout().centreline().unwrap();
    assert!(straightest_start(&line, SMALLEST_MARKERS, &GridShape::default()).is_ok());
}

#[test]
fn the_grid_lead_covers_the_smallest_grid_with_margin() {
    let (behind, ahead) = marker_extent(SMALLEST_MARKERS, &GridShape::default());
    assert!(
        (grid_lead_m(&GridShape::default()) - behind - ahead - GRID_LEAD_MARGIN_M).abs() < 1e-12
    );
}

#[test]
fn grid_fits_needs_a_closed_track_with_a_long_straight() {
    let open = Editor::default();
    assert!(!grid_fits(open.document().track(), &GridShape::default()));
    let mut editor = preset(0);
    editor.auto_close(1_000).unwrap();
    assert!(grid_fits(editor.document().track(), &GridShape::default()));
}

#[test]
fn closing_for_export_keeps_a_plain_closing_that_fits_the_grid() {
    let editor = preset(0);
    let (spec, layout) = (editor.document().track(), editor.layout());
    assert_eq!(
        closing_for_export(spec, layout, &GridShape::default()),
        closing_elements(spec, layout, 0.0)
    );
}

#[test]
fn auto_closing_again_replaces_the_elements_it_made() {
    let mut editor = preset(0);
    let report = editor.auto_close(1_000).unwrap();
    assert!(!report.added.is_empty() && report.replaced == 0);
    let made = editor.document().track().elements.len();
    // Pull the ends apart by lengthening the first straight, then ask again.
    let straight = editor
        .document()
        .track()
        .elements
        .iter()
        .position(|e| matches!(e, ElementSpec::Straight(_)))
        .unwrap();
    editor
        .set_field(straight, "lengthM", serde_json::json!(300.0), 2_000)
        .unwrap();
    assert!(editor.can_auto_close());
    let again = editor.auto_close(3_000).unwrap();
    assert_eq!(again.replaced, report.added.len());
    // Re-solved, not piled on: no more elements than a fresh closing would need (at most three).
    assert!(editor.document().track().elements.len() <= made - report.added.len() + 3);
    assert!(editor.layout().closed);
}

#[test]
fn a_hand_edited_closing_element_is_kept() {
    let mut editor = preset(0);
    editor.auto_close(1_000).unwrap();
    let last = editor.document().track().elements.len() - 1;
    editor
        .set_field(last, "widthM", serde_json::json!(15.0), 2_000)
        .unwrap();
    let before = editor.document().track().elements.len();
    let again = editor.auto_close(3_000);
    // Either it closes fresh or refuses, but it never removed the user's element.
    if let Ok(report) = again {
        assert_eq!(report.replaced, 0);
        assert!(editor.document().track().elements.len() >= before);
    }
}

#[test]
fn the_summary_names_each_new_element() {
    let mut editor = preset(0);
    let report = editor.auto_close(1_000).unwrap();
    let text = report.summary();
    assert!(text.starts_with("Auto-close added"), "{text}");
    assert!(text.contains(" m straight") || text.contains('°'), "{text}");
    assert_eq!(
        AutoCloseReport::default().summary(),
        "Closed the loop; the ends already met."
    );
    let one = AutoCloseReport {
        added: vec![report.added[0].clone()],
        replaced: 2,
    };
    assert!(
        one.summary()
            .contains("1 element (replacing the 2 from the last auto-close)")
    );
}
