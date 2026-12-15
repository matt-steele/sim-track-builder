//! Unit tests for auto-close in the session.

use crate::session::Session;
use crate::session::tests::stadium;

#[test]
fn an_open_layout_auto_closes_and_undo_opens_it_again() {
    let mut s = Session::default();
    assert!(s.can_auto_close());
    let before = s.editor().document().clone();
    let notice = s.auto_close().expect("closes");
    assert!(notice.starts_with("Auto-close added"), "{notice}");
    assert!(!s.can_auto_close() && s.loop_state().closed);
    assert!(s.undo());
    assert_eq!(s.editor().document(), &before);
}

#[test]
fn a_closed_layout_has_nothing_to_auto_close() {
    let mut s = stadium();
    assert!(!s.can_auto_close());
    let before = s.editor().document().clone();
    assert!(s.auto_close().expect("no-op").contains("already met"));
    assert_eq!(s.editor().document(), &before);
}
