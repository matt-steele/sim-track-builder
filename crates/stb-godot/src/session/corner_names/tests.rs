//! Unit tests for corner names in the session.

use crate::session::Session;
use crate::session::tests::stadium;

#[test]
fn an_element_has_no_name_until_it_is_named() {
    assert_eq!(stadium().corner_name(1), "");
}

#[test]
fn a_name_is_set_shown_in_the_summary_and_undone() {
    let mut s = stadium();
    s.set_corner_name(1, " Corkscrew ").unwrap();
    assert_eq!(s.corner_name(1), "Corkscrew");
    assert!(s.summary(1).starts_with("Corkscrew · Corner"));
    assert!(s.undo());
    assert_eq!(s.corner_name(1), "");
}

#[test]
fn naming_a_missing_element_is_refused_with_a_reason() {
    let reason = stadium().set_corner_name(99, "x").unwrap_err();
    assert!(reason.contains("no element"));
}

#[test]
fn the_name_limit_comes_from_the_core() {
    assert_eq!(
        Session::max_corner_name_chars(),
        stb_core::editor::MAX_CORNER_NAME_CHARS
    );
}

#[test]
fn an_export_holds_a_save_that_reopens_with_the_names() {
    let dir = tempfile::tempdir().expect("temp");
    let mut s = stadium();
    s.set_corner_name(1, "Corkscrew").unwrap();
    let report = s.export(dir.path(), "named").expect("export");
    let folder = std::path::Path::new(&report.folder);
    let sections = std::fs::read_to_string(folder.join("data/sections.ini")).unwrap();
    assert!(sections.contains("TEXT=Corkscrew"));
    // The save inside the export opens as the same track, name and all.
    let mut other = stadium();
    other.open_path(&folder.join("named.stbtrack")).unwrap();
    assert_eq!(other.corner_name(1), "Corkscrew");
}
