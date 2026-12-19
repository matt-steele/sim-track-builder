//! Unit tests for the parent module.
use super::*;
use crate::editor::{Document, FileMeta};
use crate::pit::test_support::{ids, stadium_spec};

/// A closed circuit with no sector lines or names.
fn circuit() -> Editor {
    let mut editor = Editor::default();
    editor
        .open(
            Document::from_track(stadium_spec(), ids(), FileMeta::default()),
            0,
        )
        .unwrap();
    editor
}

/// Markers of `kind`.
fn of(markers: &[Marker], kind: MarkerKind) -> Vec<&Marker> {
    markers.iter().filter(|m| m.kind == kind).collect()
}

#[test]
fn an_untimed_track_shows_the_start_line_and_the_automatic_sectors() {
    let markers = circuit().racing_line_markers();
    assert_eq!(of(&markers, MarkerKind::StartFinish).len(), 1);
    let sectors = of(&markers, MarkerKind::Sector);
    assert!(!sectors.is_empty());
    assert_eq!(sectors[0].label, "S1");
    assert!(of(&markers, MarkerKind::Corner).is_empty());
}

#[test]
fn markers_run_in_order_along_the_line() {
    let markers = circuit().racing_line_markers();
    assert!(markers.windows(2).all(|w| w[0].s <= w[1].s));
    assert_eq!(markers[0].kind, MarkerKind::StartFinish);
}

#[test]
fn a_named_element_marks_its_corner() {
    let mut editor = circuit();
    editor.set_corner_name(1, "Hairpin", 0).unwrap();
    let markers = editor.racing_line_markers();
    let corners = of(&markers, MarkerKind::Corner);
    assert_eq!(corners.len(), 1);
    assert_eq!(corners[0].label, "Hairpin");
    assert!(corners[0].s > 0.0);
}

#[test]
fn the_racing_line_path_carries_the_markers() {
    let path = circuit()
        .camera_path(crate::camera_path::PathKind::RacingLine)
        .unwrap();
    assert!(path.markers().iter().any(|m| m.kind == MarkerKind::Sector));
}
