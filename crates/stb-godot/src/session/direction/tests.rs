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
fn a_pit_lane_is_reversed_with_the_track_and_undo_brings_it_back() {
    let mut s = stadium();
    s.editor.add_pit_lane(0, 0).expect("pit lane");
    let before = s.editor().document().clone();
    s.reverse_direction().expect("reverses with its pit lane");
    assert_ne!(s.editor().document().pit_lane(), before.pit_lane());
    assert!(s.undo());
    assert_eq!(s.editor().document(), &before);
}

#[test]
fn a_refused_reversal_gives_its_reason() {
    let mut s = stadium();
    s.editor.add_pit_lane(0, 0).expect("pit lane");
    // A body that angles away from the far side, so its end is too far out to anchor.
    for (path, value) in [
        ("/anchor/at/side", serde_json::json!("right")),
        ("/anchor/gapM", serde_json::json!(495.0)),
        ("/anchor/headingDeg", serde_json::json!(-20.0)),
    ] {
        s.editor.set_pit_setting(path, value, 0).expect("setting");
    }
    let why = s.reverse_direction().expect_err("the body is too far out");
    assert!(why.contains("reversed pit lane"), "{why}");
}
