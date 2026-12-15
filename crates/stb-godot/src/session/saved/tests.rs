//! Unit tests for the unsaved-edits mark.

use crate::session::Session;
use crate::session::tests::stadium;

/// A new file path in a fresh folder.
fn temp_file() -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("t.stbtrack");
    (dir, path)
}

#[test]
fn a_new_session_is_not_modified() {
    assert!(!Session::default().is_modified());
}

#[test]
fn an_edit_marks_it_and_undo_clears_it() {
    let mut s = Session::default();
    s.set_track_detail("city", "Rome").unwrap();
    assert!(s.is_modified());
    assert!(s.undo());
    assert!(!s.is_modified());
    assert!(s.redo());
    assert!(s.is_modified());
}

#[test]
fn saving_clears_it_and_a_later_edit_marks_it_again() {
    let (_dir, path) = temp_file();
    let mut s = stadium();
    s.set_track_detail("city", "Rome").unwrap();
    s.save_path(&path, "t").unwrap();
    assert!(!s.is_modified());
    s.set_track_detail("city", "Milan").unwrap();
    assert!(s.is_modified());
}

#[test]
fn a_failed_save_leaves_it_marked() {
    let mut s = stadium();
    s.set_track_detail("city", "Rome").unwrap();
    let missing = std::path::Path::new("/nonexistent-folder/t.stbtrack");
    assert!(s.save_path(missing, "t").is_err());
    assert!(s.is_modified());
}

#[test]
fn opening_a_file_a_preset_or_a_new_track_starts_clean() {
    let (_dir, path) = temp_file();
    let mut s = stadium();
    s.save_path(&path, "t").unwrap();
    s.set_track_detail("city", "Rome").unwrap();
    s.open_path(&path).unwrap();
    assert!(!s.is_modified());
    s.set_track_detail("city", "Rome").unwrap();
    s.load_preset(0).unwrap();
    assert!(!s.is_modified());
    s.set_track_detail("city", "Rome").unwrap();
    s.new_track().unwrap();
    assert!(!s.is_modified());
}
