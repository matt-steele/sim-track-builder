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

/// A small PNG-typed image.
fn image() -> ImageAsset {
    ImageAsset::from_bytes("image/png", &[7, 7, 7]).unwrap()
}

#[test]
fn layout_box_holds_both_edges() {
    // Every sample's centre lies inside, and the edges make the box wider than the centres'.
    let ed = editor();
    let b = layout_box(ed.layout()).unwrap();
    let samples = &ed.layout().samples;
    for s in samples {
        assert!((b.min_x..=b.max_x).contains(&s.pose.x));
        assert!((b.min_y..=b.max_y).contains(&s.pose.y));
    }
    let centres = PlanBox::around(samples.iter().map(|s| (s.pose.x, s.pose.y))).unwrap();
    let hw = samples[0].half_width;
    assert!(b.max_x - b.min_x >= centres.max_x - centres.min_x + hw);
    assert!(b.max_y - b.min_y >= centres.max_y - centres.min_y + hw);
    let empty = Layout {
        samples: Vec::new(),
        ..ed.layout().clone()
    };
    assert!(layout_box(&empty).is_none());
}

#[test]
fn a_new_photo_is_centred_on_the_track() {
    let mut ed = editor();
    ed.set_photo(image(), 1.0, 1_000).unwrap();
    let b = layout_box(ed.layout()).unwrap();
    let p = &ed.document().photo().unwrap().placement;
    assert!((p.centre_x - f64::midpoint(b.min_x, b.max_x)).abs() < 1e-9);
    assert!((p.centre_y - f64::midpoint(b.min_y, b.max_y)).abs() < 1e-9);
}

#[test]
fn each_edit_is_an_undo_step_and_the_layout_holds_still() {
    let mut ed = editor();
    let samples = ed.layout().samples.clone();
    ed.set_photo(image(), 0.5, 1_000).unwrap();
    ed.move_photo((1.0, 2.0), 3_000).unwrap();
    ed.turn_photo(0.1, 5_000).unwrap();
    ed.scale_photo(80.0, 7_000).unwrap();
    ed.scale_photo_by_marks(((0.0, 0.0), (10.0, 0.0)), 20.0, 9_000)
        .unwrap();
    ed.set_photo_opacity(0.4, 11_000).unwrap();
    ed.set_photo_locked(true, 13_000).unwrap();
    ed.set_photo_hidden(true, 15_000).unwrap();
    ed.remove_photo(17_000).unwrap();
    assert_eq!(ed.layout().samples, samples);
    for _ in 0..9 {
        assert!(ed.undo());
    }
    assert!(ed.document().photo().is_none());
    // Only opening the stadium is left.
    assert!(ed.undo() && !ed.can_undo());
}

#[test]
fn one_drag_of_one_handle_is_one_undo_step() {
    let mut ed = editor();
    ed.set_photo(image(), 0.5, 1_000).unwrap();
    for (i, t) in (0..5).zip((3_000..).step_by(100)) {
        ed.move_photo((f64::from(i), 0.0), t).unwrap();
    }
    for (i, t) in (0..5).zip((6_000..).step_by(100)) {
        ed.turn_photo(f64::from(i) * 0.1, t).unwrap();
    }
    for (i, t) in (0..5).zip((9_000..).step_by(100)) {
        ed.scale_photo(50.0 + f64::from(i), t).unwrap();
    }
    for (i, t) in (0..5).zip((12_000..).step_by(100)) {
        ed.set_photo_opacity(0.5 + f64::from(i) * 0.1, t).unwrap();
    }
    // Opacity, scale, turn, move, add: five steps, then opening.
    for _ in 0..5 {
        assert!(ed.undo());
    }
    assert!(ed.undo() && !ed.can_undo());
}

#[test]
fn undo_snapshots_share_the_image() {
    // Many edits later, the undone document still points at the same pixels.
    let mut ed = editor();
    ed.set_photo(image(), 0.5, 1_000).unwrap();
    let url = |ed: &Editor| -> *const u8 {
        ed.document()
            .photo()
            .unwrap()
            .image
            .as_ref()
            .unwrap()
            .data_url()
            .as_ptr()
    };
    let first = url(&ed);
    for i in 0..10_u32 {
        ed.set_photo_hidden(i % 2 == 0, 3_000 + u64::from(i) * 2_000)
            .unwrap();
    }
    for _ in 0..10 {
        ed.undo();
    }
    assert_eq!(url(&ed), first);
}

#[test]
fn a_refused_edit_records_nothing() {
    let mut ed = editor();
    assert!(ed.move_photo((0.0, 0.0), 1_000).is_err());
    assert!(ed.undo() && !ed.can_undo());
}
