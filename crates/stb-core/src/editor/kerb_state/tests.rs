//! Unit tests for the parent module.
use super::*;
use crate::editor::{Document, FileMeta};
use crate::pit::test_support::{ids, stadium_spec};

/// An editor holding the stadium, opened at time 0.
fn editor() -> Editor {
    let mut editor = Editor::default();
    let doc = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    editor.open(doc, 0).unwrap();
    editor
}

/// A stretch on the first straight.
fn stretch() -> (Station, Station) {
    (Station::new("e1", 0.1), Station::new("e1", 0.3))
}

#[test]
fn default_placement_is_one_undo_step_and_resolves() {
    let mut ed = editor();
    let samples = ed.layout().samples.clone();
    assert_eq!(ed.place_default_kerbs(1_000).unwrap(), 4);
    assert_eq!(ed.document().kerbs().len(), 4);
    assert_eq!(ed.kerb_bands().unwrap().spans.len(), 4);
    assert_eq!(ed.fitting_kerb_bands(), ed.kerb_bands().unwrap());
    // The layout does not move.
    assert_eq!(ed.layout().samples, samples);
    // Placing again changes nothing, so records nothing.
    assert_eq!(ed.place_default_kerbs(5_000).unwrap(), 4);
    assert!(ed.undo());
    assert!(ed.document().kerbs().is_empty());
    assert!(ed.undo() && !ed.can_undo());
}

#[test]
fn each_edit_is_an_undo_step() {
    let mut ed = editor();
    let id = ed.add_kerb(Side::Left, stretch(), 1_000).unwrap();
    ed.set_kerb_profile(&id, KerbProfile::Flat, 3_000).unwrap();
    ed.set_kerb_side(&id, Side::Right, 5_000).unwrap();
    ed.set_kerb_width(&id, 1.5, 7_000).unwrap();
    ed.set_kerb_height(&id, 0.08, 9_000).unwrap();
    ed.move_kerb_end(&id, KerbEnd::End, Station::new("e1", 0.5), 11_000)
        .unwrap();
    let k = ed.document().kerbs()[0].clone();
    assert_eq!((k.profile, k.side), (KerbProfile::Flat, Side::Right));
    assert_eq!((k.width_m, k.height_m, k.end.fraction), (1.5, 0.08, 0.5));
    ed.remove_kerb(&id, 13_000).unwrap();
    for _ in 0..7 {
        assert!(ed.undo());
    }
    assert!(ed.undo() && !ed.can_undo());
}

#[test]
fn one_drag_of_one_kerb_is_one_undo_step() {
    let mut ed = editor();
    let id = ed.add_kerb(Side::Left, stretch(), 1_000).unwrap();
    for (i, t) in (0..5).zip((3_000..).step_by(100)) {
        ed.set_kerb_width(&id, 1.0 + f64::from(i) / 10.0, t)
            .unwrap();
    }
    for (i, t) in (0..5).zip((6_000..).step_by(100)) {
        ed.set_kerb_height(&id, f64::from(i) / 100.0, t).unwrap();
    }
    for (i, t) in (0..5).zip((9_000..).step_by(100)) {
        let to = Station::new("e1", 0.4 + f64::from(i) / 100.0);
        ed.move_kerb_end(&id, KerbEnd::End, to, t).unwrap();
    }
    // End, height, width, add: four steps.
    for _ in 0..4 {
        assert!(ed.undo());
    }
    assert!(ed.undo() && !ed.can_undo());
}

#[test]
fn refused_edits_change_nothing() {
    let mut ed = editor();
    assert!(ed.set_kerb_width("k1", 1.0, 1_000).is_err());
    assert!(ed.remove_kerb("k1", 1_000).is_err());
    assert!(ed.undo() && !ed.can_undo());
}

#[test]
fn profile_point_edits_merge_into_one_undo_step_per_kerb() {
    use crate::kerb::ProfilePoint;
    let mut ed = editor();
    let id = ed.add_kerb(Side::Left, stretch(), 1_000).unwrap();
    for (i, t) in (0..5).zip((3_000..).step_by(100)) {
        let points = vec![ProfilePoint {
            t: 0.5,
            rise: f64::from(i) / 10.0,
        }];
        ed.set_kerb_points(&id, points, t).unwrap();
    }
    assert_eq!(ed.document().kerbs()[0].profile, KerbProfile::Custom);
    // The edits are one step, then the add, then the opening state.
    assert!(ed.undo());
    assert_eq!(ed.document().kerbs()[0].look.profile_points, None);
    assert!(ed.undo());
    assert!(ed.undo() && !ed.can_undo());
}

#[test]
fn rib_edits_are_undoable_and_merge_per_kerb() {
    use crate::kerb::Ribs;
    let mut ed = editor();
    let id = ed.add_kerb(Side::Left, stretch(), 1_000).unwrap();
    for (i, t) in (0..4).zip((3_000..).step_by(100)) {
        let ribs = Ribs {
            height_m: 0.01 + f64::from(i) / 1000.0,
            ..Ribs::default()
        };
        ed.set_kerb_ribs(&id, Some(ribs), t).unwrap();
    }
    assert!(ed.document().kerbs()[0].look.ribs.is_some());
    assert!(ed.undo());
    assert_eq!(ed.document().kerbs()[0].look.ribs, None);
}

#[test]
fn colour_edits_are_undoable_and_merge_per_kerb() {
    use crate::kerb::KerbColours;
    let mut ed = editor();
    let id = ed.add_kerb(Side::Left, stretch(), 1_000).unwrap();
    for (i, t) in (0..4).zip((3_000..).step_by(100)) {
        let colours = KerbColours {
            band_m: 0.5 + f64::from(i) / 10.0,
            ..KerbColours::default()
        };
        ed.set_kerb_colours(&id, Some(colours), t).unwrap();
    }
    assert!(ed.document().kerbs()[0].look.colours.is_some());
    assert!(ed.undo());
    assert_eq!(ed.document().kerbs()[0].look.colours, None);
}
