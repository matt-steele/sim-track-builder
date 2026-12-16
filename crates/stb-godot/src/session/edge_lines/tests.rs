//! Unit tests for the parent module.
use super::*;

#[test]
fn a_new_track_has_the_line_and_a_toggle_is_one_undo_step() {
    let mut session = Session::default();
    assert!(session.edge_lines());
    session.set_edge_lines(false).unwrap();
    assert!(!session.edge_lines());
    assert!(session.editor.undo());
    assert!(session.edge_lines());
}
