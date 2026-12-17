//! Unit tests for tracing in the editor.

use super::*;
use crate::ground::{DEFAULT_RADIUS_M, TerrainPoint};
use crate::layout::{ElementSpec, Pose, StraightSpec};

/// Clicks round a rounded rectangle 200 m by 100 m: long sides along x.
fn stadium_clicks() -> Vec<PlanPoint> {
    let mut clicks = Vec::new();
    // Each side as a run of points, the corners as quarter arcs of radius 30 m.
    let arc = |cx: f64, cy: f64, from: f64| {
        (1..6).map(move |i| {
            let a = from + f64::from(i) * std::f64::consts::FRAC_PI_2 / 6.0;
            (cx + 30.0 * a.cos(), cy + 30.0 * a.sin())
        })
    };
    clicks.extend((0..=7).map(|i| (30.0 + f64::from(i) * 20.0, 0.0)));
    clicks.extend(arc(170.0, 30.0, -std::f64::consts::FRAC_PI_2));
    clicks.extend((0..=2).map(|i| (200.0, 30.0 + f64::from(i) * 20.0)));
    clicks.extend(arc(170.0, 70.0, 0.0));
    clicks.extend((0..=7).map(|i| (170.0 - f64::from(i) * 20.0, 100.0)));
    clicks.extend(arc(30.0, 70.0, std::f64::consts::FRAC_PI_2));
    clicks.extend((0..=2).map(|i| (0.0, 70.0 - f64::from(i) * 20.0)));
    clicks.extend(arc(30.0, 30.0, std::f64::consts::PI));
    clicks
}

#[test]
fn a_closed_trace_replaces_the_layout_in_one_undo_step() {
    let mut editor = Editor::default();
    editor.select(Some(0)).expect("select");
    let before = editor.document().track().clone();
    let report = editor.fit_trace(&stadium_clicks(), true, 0).expect("fits");
    assert!(report.closed && editor.layout().closed);
    assert_eq!(report.elements, editor.document().track().elements.len());
    assert!(report.max_error_m < 3.0, "{}", report.max_error_m);
    assert_eq!(editor.selected(), None);
    // The width is the old first element's.
    let width = before.elements[0].width_m();
    assert!(
        editor
            .document()
            .track()
            .elements
            .iter()
            .all(|e| e.width_m() == width)
    );
    assert!(editor.undo());
    assert_eq!(editor.document().track(), &before);
}

#[test]
fn a_trace_that_cannot_be_fitted_changes_nothing() {
    let mut editor = Editor::default();
    let before = editor.document().clone();
    let few = editor.fit_trace(&[(0.0, 0.0), (10.0, 0.0)], false, 0);
    assert!(matches!(few, Err(EditError::BadField(why)) if why.contains("at least")));
    let straight: Vec<PlanPoint> = (0..10).map(|i| (f64::from(i) * 20.0, 0.0)).collect();
    let one = editor.fit_trace(&straight, false, 0);
    assert_eq!(one, Err(EditError::BadField(TRACE_TOO_SIMPLE.to_owned())));
    assert_eq!(editor.document(), &before);
    assert!(!editor.can_undo());
}

#[test]
fn the_summary_says_what_was_made_and_how_close() {
    let report = TraceReport {
        elements: 12,
        closed: true,
        max_error_m: 3.25,
        mean_error_m: 0.9,
        pit: PitOutcome::None,
    };
    let text = report.summary();
    assert!(text.contains("12 elements") && text.contains("3.2 m") && text.contains("0.9 m"));
    assert!(!text.contains("Auto-close"));
    let open = TraceReport {
        closed: false,
        ..report
    };
    assert!(open.summary().contains("Auto-close"));
    let replaced = TraceReport {
        pit: PitOutcome::Replaced,
        ..report
    };
    assert!(replaced.summary().contains("pit lane was rebuilt"));
    let dropped = TraceReport {
        pit: PitOutcome::Dropped,
        ..report
    };
    assert!(dropped.summary().contains("pit lane, so it was removed"));
}

#[test]
fn replace_layout_keeps_what_is_not_on_an_element() {
    let mut doc = Document::from_track(
        Document::default().track().clone(),
        Vec::new(),
        crate::editor::FileMeta::default(),
    );
    doc.terrain = vec![TerrainPoint {
        id: "t1".to_owned(),
        x: 1.0,
        z: 2.0,
        height_m: 5.0,
        radius_m: DEFAULT_RADIUS_M,
    }];
    let track = TrackSpec {
        elements: vec![
            ElementSpec::Straight(StraightSpec {
                width_m: 9.0,
                length_m: Some(50.0),
            });
            2
        ],
        start: Some(Pose::default()),
        rotation_rad: None,
        closed: false,
    };
    doc.replace_layout(track.clone());
    assert_eq!(doc.track(), &track);
    assert_eq!(doc.ids(), ["e1", "e2"]);
    assert_eq!(doc.terrain.len(), 1);
}
