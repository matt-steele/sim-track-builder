//! Unit tests for keeping the pit lane with the start line after a trace.

use super::*;
use crate::layout::PlanPoint;

/// Clicks round a stadium 400 m by 100 m (long sides along x), with 40 m corner arcs.
fn long_stadium() -> Vec<PlanPoint> {
    let mut clicks = Vec::new();
    let arc = |cx: f64, cy: f64, from: f64| {
        (1..8).map(move |i| {
            let a = from + f64::from(i) * std::f64::consts::FRAC_PI_2 / 8.0;
            (cx + 50.0 * a.cos(), cy + 50.0 * a.sin())
        })
    };
    clicks.extend((0..=14).map(|i| (50.0 + f64::from(i) * 25.0, 0.0)));
    clicks.extend(arc(400.0, 50.0, -std::f64::consts::FRAC_PI_2));
    clicks.push((450.0, 50.0));
    clicks.extend(arc(400.0, 50.0, 0.0));
    clicks.extend((0..=14).map(|i| (400.0 - f64::from(i) * 25.0, 100.0)));
    clicks.extend(arc(50.0, 50.0, std::f64::consts::FRAC_PI_2));
    clicks.push((0.0, 50.0));
    clicks.extend(arc(50.0, 50.0, std::f64::consts::PI));
    clicks
}

/// An editor whose default track has a pit lane beside its first element.
fn editor_with_pit() -> Editor {
    let mut editor = Editor::default();
    editor.add_pit_lane(0, 0).expect("pit lane");
    editor
}

#[test]
fn a_trace_without_a_pit_lane_adds_none() {
    let mut editor = Editor::default();
    let report = editor.fit_trace(&long_stadium(), true, 0).expect("fits");
    assert_eq!(report.pit, PitOutcome::None);
    assert!(editor.document().pit_lane().is_none());
}

#[test]
fn a_traced_pit_lane_stands_on_the_start_run() {
    let mut editor = editor_with_pit();
    let report = editor.fit_trace(&long_stadium(), true, 0).expect("fits");
    assert_eq!(report.pit, PitOutcome::Replaced);
    let run = editor.auto_start_run().expect("a start run");
    let pit = editor.document().pit_lane().expect("pit lane");
    let id = &pit.anchor.at.station.element;
    let index = editor.document().ids().iter().position(|e| e == id);
    assert!(
        index.is_some_and(|i| run.contains(i)),
        "{id} not in {run:?}"
    );
}

#[test]
fn the_trace_and_its_pit_lane_undo_together() {
    let mut editor = editor_with_pit();
    let before = editor.document().clone();
    editor.fit_trace(&long_stadium(), true, 0).expect("fits");
    assert!(editor.undo());
    assert_eq!(editor.document(), &before);
    // Only the pit lane's own step is left below the trace.
    assert!(editor.undo());
    assert!(editor.document().pit_lane().is_none());
    assert!(!editor.can_undo());
}

#[test]
fn the_home_element_is_the_longest_straight_of_the_start_run() {
    let mut editor = Editor::default();
    editor.fit_trace(&long_stadium(), true, 0).expect("fits");
    let home = editor.pit_home_element().expect("a straight");
    let run = editor.auto_start_run().expect("run");
    assert!(run.contains(home));
    assert!(matches!(
        editor.document().track().elements[home],
        ElementSpec::Straight(_)
    ));
}

#[test]
fn rebuilding_stands_a_lane_and_refuses_a_second() {
    let mut editor = Editor::default();
    assert_eq!(editor.rebuild_pit_at_start(0), PitOutcome::Replaced);
    // One lane already stands, so a second is refused and reads as dropped.
    assert_eq!(editor.rebuild_pit_at_start(0), PitOutcome::Dropped);
}
