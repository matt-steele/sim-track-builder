//! Unit tests for files, presets and export.

use super::*;
use crate::session::tests::stadium;

#[test]
fn timestamps_are_iso_utc() {
    assert_eq!(iso_utc(0), "1970-01-01T00:00:00.000Z");
    assert_eq!(iso_utc(951_782_400), "2000-02-29T00:00:00.000Z");
    assert_eq!(iso_utc(1_797_306_077), "2026-12-15T03:41:17.000Z");
    assert!(now_iso().ends_with('Z'));
    assert_eq!(civil_from_days(0), (1970, 1, 1));
}

#[test]
fn saving_and_opening_round_trip() {
    let dir = tempfile::tempdir().expect("temp");
    let path = dir.path().join("t.stbtrack");
    let mut saved = stadium();
    saved.save_path(&path, "Stadium").expect("save");
    let mut s = Session::default();
    s.open_path(&path).expect("open");
    assert_eq!(
        s.editor().document().track(),
        saved.editor().document().track()
    );
    assert_eq!(s.name(), "Stadium");
    assert!(s.undo(), "opening is undoable");
}

#[test]
fn bad_files_are_reported() {
    let dir = tempfile::tempdir().expect("temp");
    let mut s = Session::default();
    assert!(s.open_path(&dir.path().join("missing.stbtrack")).is_err());
    let junk = dir.path().join("junk.stbtrack");
    fs::write(&junk, "not json").expect("write");
    assert!(s.open_path(&junk).is_err());
    let huge = dir.path().join("huge.stbtrack");
    fs::File::create(&huge)
        .and_then(|f| f.set_len(MAX_FILE_BYTES as u64 + 1))
        .expect("huge");
    assert!(s.open_path(&huge).unwrap_err().contains("larger"));
    assert!(
        s.save_path(dir.path(), "").is_err(),
        "a folder is not a file"
    );
}

#[test]
fn presets_are_listed_and_load() {
    let names = Session::preset_names();
    assert_eq!(names.len(), PRESET_COUNT);
    let mut s = Session::default();
    s.load_preset(2).expect("load");
    assert_eq!(s.name(), names[2]);
    assert!(s.load_preset(PRESET_COUNT).is_err());
    assert!(s.load_preset(usize::MAX).is_err());
}

#[test]
fn closed_layouts_export_and_open_ones_say_why_not() {
    let dir = tempfile::tempdir().expect("temp");
    assert!(
        Session::default()
            .export(dir.path(), "x")
            .unwrap_err()
            .contains("close")
    );
    assert!(
        stadium()
            .export(Path::new(""), "x")
            .unwrap_err()
            .contains("folder")
    );
    let mut s = stadium();
    let file = dir.path().join("named.stbtrack");
    s.save_path(&file, "My Stadium").expect("save");
    s.open_path(&file).expect("open");
    let report = s.export(dir.path(), "stadium").expect("export");
    // The stadium's straights hold the full grid, so there is nothing to tell the user.
    assert_eq!(report.note, None);
    let folder = report.folder;
    assert!(Path::new(&folder).join("stadium.kn5").is_file());
    let ui = fs::read_to_string(Path::new(&folder).join("ui/ui_track.json")).expect("ui");
    assert!(ui.contains("My Stadium"));
    // The AI line follows the racing line: its first point sits off the centreline.
    let ai = fs::read(Path::new(&folder).join("ai/fast_lane.ai")).expect("ai");
    let points = stb_core::acdata::read_fast_lane(&ai).expect("read ai");
    assert!((points[0].left - points[0].right).abs() > 0.5);
}

#[test]
fn a_short_straight_exports_with_a_note() {
    let dir = tempfile::tempdir().expect("temp");
    let mut s = stadium();
    s.set_field(0, "lengthM", serde_json::json!(60.0))
        .expect("short");
    s.set_field(2, "lengthM", serde_json::json!(60.0))
        .expect("short");
    let report = s.export(dir.path(), "short").expect("export");
    assert!(report.note.expect("noted").contains("grid slots"));
}

#[test]
fn an_export_job_keeps_the_layout_it_was_taken_from() {
    let dir = tempfile::tempdir().expect("temp");
    let mut s = stadium();
    let job = s.export_job(dir.path(), "snap").expect("job");
    // Opening the loop afterwards must not change the job: it still exports.
    s.set_closed(false).expect("open the loop");
    let reason = s.export(dir.path(), "open").unwrap_err();
    assert!(reason.starts_with(BUILD_STEP), "{reason}");
    let report = job.run().expect("the snapshot is still a closed loop");
    assert!(Path::new(&report.folder).join("snap.kn5").is_file());
    // A job needs a folder, like an export.
    assert!(
        s.export_job(Path::new(""), "x")
            .unwrap_err()
            .contains("folder")
    );
}

#[test]
fn new_track_replaces_the_layout_and_can_be_undone() {
    let mut s = Session::default();
    let default_count = s.editor().document().track().elements.len();
    s.load_preset(2).expect("load");
    let preset_count = s.editor().document().track().elements.len();
    s.new_track().expect("new");
    assert_eq!(s.editor().document().track().elements.len(), default_count);
    assert!(s.undo());
    assert_eq!(s.editor().document().track().elements.len(), preset_count);
}

#[test]
fn an_export_that_cannot_write_names_the_writing_step() {
    let dir = tempfile::tempdir().expect("temp");
    // A file where the export's folder must go cannot be written into.
    let blocker = dir.path().join("blocked");
    fs::write(&blocker, "x").expect("file");
    let reason = stadium().export(&blocker, "t").unwrap_err();
    assert!(reason.starts_with(WRITE_STEP), "{reason}");
}

#[test]
fn a_step_failure_puts_the_step_before_the_reason() {
    assert_eq!(step_failure("Step", &"why"), "Step: why");
}

#[test]
fn a_folder_that_fails_validation_is_a_failed_export() {
    // T-194: the files were written, but the report is an error naming why.
    let dir = tempfile::tempdir().expect("temp");
    let bad = dir.path().join("bad_track");
    fs::create_dir_all(&bad).expect("folder");
    let failure = report_for(&bad, None).unwrap_err();
    assert!(failure.contains("fails validation"), "{failure}");
}

#[test]
fn a_folder_that_validates_reports_its_note() {
    let dir = tempfile::tempdir().expect("temp");
    let report = stadium().export(dir.path(), "ok_track").expect("export");
    let again = report_for(Path::new(&report.folder), Some("cut".to_owned())).expect("passes");
    assert_eq!(again.note.as_deref(), Some("cut"));
}
