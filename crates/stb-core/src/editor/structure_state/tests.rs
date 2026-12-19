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

#[test]
fn each_edit_is_an_undo_step_and_the_layout_holds_still() {
    let mut ed = editor();
    let samples = ed.layout().samples.clone();
    let id = ed
        .add_structure(StructureKind::Building, (1.0, 2.0), 1_000)
        .unwrap();
    ed.move_structure(&id, (30.0, 40.0), 3_000).unwrap();
    ed.set_structure_field(&id, StructureField::Height, 12.0, 5_000)
        .unwrap();
    ed.set_structure_kind(&id, StructureKind::Grandstand, 7_000)
        .unwrap();
    ed.set_structure_collides(&id, false, 8_000).unwrap();
    assert!(!ed.document().structures()[0].collides);
    ed.set_structure_on_road(&id, true, 8_500).unwrap();
    assert!(ed.document().structures()[0].on_road);
    let s = ed.document().structures()[0].clone();
    assert_eq!(
        (s.x, s.z, s.height_m, s.kind),
        (30.0, 40.0, 12.0, StructureKind::Grandstand)
    );
    ed.remove_structure(&id, 9_000).unwrap();
    assert!(ed.document().structures().is_empty());
    assert_eq!(ed.layout().samples, samples);
    for _ in 0..7 {
        assert!(ed.undo());
    }
    assert!(ed.document().structures().is_empty());
    assert!(ed.redo());
    assert_eq!(ed.document().structures().len(), 1);
}

#[test]
fn a_drag_is_one_undo_step() {
    let mut ed = editor();
    let id = ed
        .add_structure(StructureKind::Wall, (0.0, 0.0), 1_000)
        .unwrap();
    for (i, x) in [1.0, 2.0, 3.0].into_iter().enumerate() {
        ed.move_structure(&id, (x, 0.0), 10_000 + i as u64 * 10)
            .unwrap();
    }
    for (i, h) in [4.0, 5.0].into_iter().enumerate() {
        ed.set_structure_field(&id, StructureField::Height, h, 20_000 + i as u64 * 10)
            .unwrap();
    }
    assert!(ed.undo());
    assert_eq!(ed.document().structures()[0].height_m, 3.0);
    assert!(ed.undo());
    assert_eq!(ed.document().structures()[0].x, 0.0);
}

#[test]
fn a_refused_edit_records_nothing() {
    let mut ed = editor();
    let id = ed
        .add_structure(StructureKind::Wall, (0.0, 0.0), 1_000)
        .unwrap();
    let before = ed.document().clone();
    assert!(
        ed.add_structure(StructureKind::Wall, (f64::NAN, 0.0), 2_000)
            .is_err()
    );
    assert!(ed.remove_structure("s9", 3_000).is_err());
    assert_eq!(ed.document(), &before);
    // The one undo step is the add: it takes the structure away again.
    assert!(ed.undo());
    assert!(ed.document().structures().iter().all(|s| s.id != id));
}

#[test]
fn typing_a_sign_face_is_one_undo_step_and_locking_is_its_own() {
    let mut ed = editor();
    let id = ed
        .add_structure(StructureKind::BrakingBoard, (1.0, 2.0), 1_000)
        .unwrap();
    let mut face = ed.document().structures()[0].face.clone().unwrap();
    for (n, text) in ["5", "50"].into_iter().enumerate() {
        face.text = text.into();
        ed.set_structure_face(&id, face.clone(), 2_000 + 100 * n as u64)
            .unwrap();
    }
    ed.set_structure_locked(&id, true, 9_000).unwrap();
    assert!(ed.document().structures()[0].locked);
    assert!(ed.undo());
    assert!(!ed.document().structures()[0].locked);
    assert!(ed.undo());
    assert_eq!(
        ed.document().structures()[0].face.as_ref().unwrap().text,
        "100"
    );
}
