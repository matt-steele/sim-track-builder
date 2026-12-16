//! Unit tests for the parent module.
use super::*;
use std::fs;

/// A folder that is not a track at all: no files for the structure check to find.
fn empty_track(dir: &Path) -> std::path::PathBuf {
    let folder = dir.join("not_a_track");
    fs::create_dir_all(&folder).expect("folder");
    folder
}

#[test]
fn an_empty_folder_fails_naming_its_errors() {
    let dir = tempfile::tempdir().expect("temp");
    let text = validation_failure(&empty_track(dir.path())).expect("fails");
    assert!(text.contains("fails validation"), "{text}");
    assert!(text.contains("not_a_track"), "{text}");
}

#[test]
fn many_errors_are_listed_up_to_the_limit_and_counted() {
    let dir = tempfile::tempdir().expect("temp");
    let text = validation_failure(&empty_track(dir.path())).expect("fails");
    // An empty folder breaks several checks; the text names three and counts the rest.
    assert_eq!(text.matches("; ").count(), MAX_LISTED_ERRORS - 1, "{text}");
    assert!(text.contains(" more)"), "{text}");
}

#[test]
fn a_missing_folder_cannot_be_read_back() {
    let dir = tempfile::tempdir().expect("temp");
    let text = validation_failure(&dir.path().join("gone")).expect("fails");
    assert!(text.contains("cannot be read back"), "{text}");
}

#[test]
fn a_good_export_passes() {
    // The stadium test track exports with no validator errors.
    let dir = tempfile::tempdir().expect("temp");
    let report = crate::session::tests::stadium()
        .export(dir.path(), "stadium_check")
        .expect("exports and validates");
    assert!(validation_failure(Path::new(&report.folder)).is_none());
}
