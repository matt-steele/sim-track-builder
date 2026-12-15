//! Unit tests for reversing the direction in the session.

use crate::session::tests::stadium;

#[test]
fn reversing_flips_the_corners_and_undo_brings_them_back() {
    let mut s = stadium();
    let before = s.editor().document().clone();
    s.reverse_direction().expect("reverses");
    assert_ne!(s.editor().document(), &before);
    assert!(s.undo());
    assert_eq!(s.editor().document(), &before);
}

#[test]
fn a_refused_reversal_gives_its_reason() {
    let mut s = stadium();
    s.editor.add_pit_lane(0, 0).expect("pit lane");
    let why = s.reverse_direction().expect_err("pit lane blocks it");
    assert!(why.contains("pit lane"), "{why}");
}
