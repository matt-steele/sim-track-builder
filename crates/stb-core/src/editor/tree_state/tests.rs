//! Unit tests for the parent module.
use super::*;
use crate::editor::{Document, FileMeta};
use crate::pit::test_support::{STRAIGHT_M, ids, stadium_spec};
use crate::scenery::DEFAULT_FROM_ROAD_M;

/// An editor holding the stadium, opened at time 0.
fn editor() -> Editor {
    let mut editor = Editor::default();
    let doc = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    editor.open(doc, 0).unwrap();
    editor
}

/// Adds a band on the right from 50 m to 150 m; returns its id.
fn add(ed: &mut Editor, now_ms: u64) -> String {
    ed.add_tree_band(Side::Right, (50.0, 150.0), DEFAULT_FROM_ROAD_M, now_ms)
        .unwrap()
}

#[test]
fn each_edit_is_an_undo_step_and_the_layout_holds_still() {
    let mut ed = editor();
    let samples = ed.layout().samples.clone();
    let id = add(&mut ed, 1_000);
    ed.set_tree_rule(&id, TreeRule::Depth, 40.0, 3_000).unwrap();
    ed.set_tree_weight(&id, TreeSpecies::Pine, 2.0, 5_000)
        .unwrap();
    ed.set_tree_side(&id, Side::Left, 7_000).unwrap();
    ed.set_tree_seed(&id, 42, 9_000).unwrap();
    ed.move_tree_band_end(&id, BandEnd::End, STRAIGHT_M / 2.0, 11_000)
        .unwrap();
    ed.move_tree_band_end(&id, BandEnd::Start, 10.0, 13_000)
        .unwrap();
    let b = ed.document().tree_bands()[0].clone();
    assert_eq!(
        (b.depth_m, b.mix.pine, b.side, b.seed),
        (40.0, 2.0, Side::Left, 42)
    );
    assert_eq!((b.start.fraction, b.end.fraction), (10.0 / STRAIGHT_M, 0.5));
    ed.remove_tree_band(&id, 15_000).unwrap();
    assert!(ed.document().tree_bands().is_empty());
    assert_eq!(ed.layout().samples, samples);
    for _ in 0..8 {
        assert!(ed.undo());
    }
    assert!(ed.document().tree_bands().is_empty());
}

#[test]
fn a_drag_is_one_undo_step() {
    let mut ed = editor();
    let id = add(&mut ed, 1_000);
    for (i, depth) in [31.0, 32.0, 33.0].into_iter().enumerate() {
        ed.set_tree_rule(&id, TreeRule::Depth, depth, 10_000 + i as u64 * 10)
            .unwrap();
    }
    assert!(ed.undo());
    assert_eq!(ed.document().tree_bands()[0].depth_m, 30.0);
}

#[test]
fn spans_report_fit_and_bad_edits_are_refused() {
    let mut ed = editor();
    let id = add(&mut ed, 1_000);
    let spans = ed.tree_band_spans();
    assert!((spans[0].1.as_ref().unwrap().length_m() - 100.0).abs() < 1e-6);
    assert!(ed.set_tree_seed(&id, u32::MAX, 2_000).is_err());
    assert!(
        ed.move_tree_band_end(&id, BandEnd::End, f64::NAN, 3_000)
            .is_err()
    );
    assert!(ed.set_tree_side("t9", Side::Left, 4_000).is_err());
    assert!(ed.remove_tree_band("t9", 5_000).is_err());
}
