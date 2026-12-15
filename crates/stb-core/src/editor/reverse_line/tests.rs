//! Unit tests for carrying racing line edits onto a reversed layout.

use super::*;
use crate::editor::{Editor, open_file};
use crate::line::AddedPoint;

/// A closed stadium: two 300 m straights joined by left 180° corners.
const STADIUM: &str = r#"{"format": "stb-track", "version": 2, "track": {"closed": true, "elements": [
    {"kind": "straight", "widthM": 10, "lengthM": 300},
    {"kind": "corner", "widthM": 10, "direction": "left", "tightness": 0.5, "turnDeg": 180,
      "radiusChange": 0, "widthChange": 0, "apexType": "single"},
    {"kind": "straight", "widthM": 10, "lengthM": 300},
    {"kind": "corner", "widthM": 10, "direction": "left", "tightness": 0.5, "turnDeg": 180,
      "radiusChange": 0, "widthChange": 0, "apexType": "single"}]}}"#;

/// An editor holding the stadium.
fn stadium() -> Editor {
    let mut editor = Editor::default();
    editor.open(open_file(STADIUM).unwrap(), 0).unwrap();
    editor
}

/// The plan point `offset` metres left of the centreline at `s` on `layout`.
fn spot(layout: &Layout, s: f64, offset: f64) -> (f64, f64) {
    crate::layout::offset_point(&layout.track_at(s).pose, offset)
}

#[test]
fn entry_and_exit_swap_and_the_rest_stay() {
    assert_eq!(mirrored_kind(HandleKind::Entry), HandleKind::Exit);
    assert_eq!(mirrored_kind(HandleKind::Exit), HandleKind::Entry);
    assert_eq!(mirrored_kind(HandleKind::Apex), HandleKind::Apex);
    assert_eq!(mirrored_kind(HandleKind::Point), HandleKind::Point);
}

#[test]
fn distances_mirror_and_wrap_on_a_circuit() {
    let circuit = stadium().layout().clone();
    let lap = circuit.length_m;
    assert!((mirrored_s(0.0, &circuit)).abs() < 1e-9);
    assert!((mirrored_s(10.0, &circuit) - (lap - 10.0)).abs() < 1e-9);
    assert!((signed_gap(lap - 5.0, 5.0, &circuit) - 10.0).abs() < 1e-9);
    let open = Editor::default().layout().clone();
    assert!((mirrored_s(0.0, &open) - open.length_m).abs() < 1e-9);
    assert!((signed_gap(5.0, 2.0, &open) + 3.0).abs() < 1e-9);
}

#[test]
fn an_added_point_keeps_its_place_on_the_road() {
    let mut editor = stadium();
    editor
        .add_line_point(100.0, 2.0, Some(HandleKind::Entry), 0)
        .unwrap();
    let before = editor.layout().clone();
    editor.reverse_direction(0).unwrap();
    let point: &AddedPoint = &editor.document().line_edits().added[0];
    assert_eq!(point.kind, Some(HandleKind::Exit));
    let gap = {
        let (a, b) = (
            spot(&before, 100.0, 2.0),
            spot(editor.layout(), point.track_s, point.offset_m),
        );
        (a.0 - b.0).hypot(a.1 - b.1)
    };
    assert!(gap < 1e-3, "{gap} m");
}

#[test]
fn a_moved_default_point_lands_on_the_same_spot() {
    let mut editor = stadium();
    let apex = editor
        .racing_line()
        .handles
        .iter()
        .find(|h| h.kind == HandleKind::Apex)
        .unwrap()
        .clone();
    editor
        .move_line_point(&apex.id, apex.default_track_s + 3.0, apex.offset_m - 1.0, 0)
        .unwrap();
    let before = editor.layout().clone();
    let target = spot(&before, apex.default_track_s + 3.0, apex.offset_m - 1.0);
    editor.reverse_direction(0).unwrap();
    let edits = &editor.document().line_edits().edits;
    assert_eq!(edits.len(), 1);
    let (id, edit) = edits.iter().next().unwrap();
    let handle = editor
        .racing_line()
        .handles
        .iter()
        .find(|h| &h.id == id)
        .unwrap();
    let at = spot(
        editor.layout(),
        handle.default_track_s + edit.along_m,
        edit.offset_m,
    );
    assert!((at.0 - target.0).hypot(at.1 - target.1) < 1e-3);
}

#[test]
fn a_point_with_no_match_on_the_reversed_line_is_dropped() {
    let editor = stadium();
    let old = editor.racing_line().clone();
    let id = old.handles[0].id.clone();
    let mut edits = LineEdits::default();
    edits.edits.insert(
        id,
        HandleEdit {
            along_m: 1.0,
            offset_m: 1.0,
            removed: false,
        },
    );
    let empty = RacingLine {
        handles: Vec::new(),
        ..old.clone()
    };
    let reversed = reversed_line_edits(&old, &edits, &empty, editor.layout());
    assert!(reversed.edits.is_empty() && reversed.added.is_empty());
}

#[test]
fn the_default_line_has_no_edited_points() {
    let line = default_line(stadium().layout());
    assert!(!line.handles.is_empty() && line.handles.iter().all(|h| !h.edited));
}

#[test]
fn the_nearest_of_several_candidates_takes_the_edit() {
    let editor = stadium();
    let layout = editor.layout();
    let old = editor
        .racing_line()
        .handles
        .iter()
        .find(|h| h.kind == HandleKind::Apex)
        .unwrap();
    let at = mirrored_s(old.default_track_s, layout);
    let mut reversed = default_line(layout);
    let mut near = old.clone();
    let mut far = old.clone();
    (near.id, near.default_track_s) = ("near".to_owned(), at + 1.0);
    (far.id, far.default_track_s) = ("far".to_owned(), at + 4.0);
    reversed.handles = vec![far, near];
    let chosen = matching_handle(old, &reversed, layout).expect("a match");
    assert_eq!(chosen.id, "near");
}
