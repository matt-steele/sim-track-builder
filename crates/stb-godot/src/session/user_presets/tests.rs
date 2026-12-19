//! Unit tests for the parent module.
use super::super::tests::stadium;
use super::*;

/// The stadium with one slice 100 m along the first straight and one kerb.
fn with_both() -> (Session, String, String) {
    let mut s = stadium();
    let slice = s
        .add_profile_slice_at(super::super::profile::tests::on_track(100.0))
        .unwrap();
    let kerb = s
        .add_kerb_at(super::super::profile::tests::on_track(50.0))
        .unwrap();
    (s, slice, kerb)
}

/// A scratch file path for the library.
fn file() -> (tempfile::TempDir, String) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("presets.json").display().to_string();
    (dir, path)
}

#[test]
fn a_saved_profile_applies_to_another_slice_and_undoes() {
    let (mut s, a, _) = with_both();
    let b = s
        .add_profile_slice_at(super::super::profile::tests::on_track(200.0))
        .unwrap();
    s.set_profile_preset(&a, "camberLeft").unwrap();
    s.save_user_profile_preset(&a, " Banked ").unwrap();
    assert_eq!(s.user_profile_presets(), vec!["Banked"]);
    s.apply_user_profile_preset(&b, "banked").unwrap();
    assert_eq!(s.profile_points(&b), s.profile_points(&a));
    assert!(s.apply_user_profile_preset(&b, "nope").is_err());
    assert!(s.apply_user_profile_preset("v99", "Banked").is_err());
    assert!(s.save_user_profile_preset("v99", "X").is_err());
    assert!(s.save_user_profile_preset(&a, " ").is_err());
}

#[test]
fn profile_presets_delete_by_name() {
    let (mut s, a, _) = with_both();
    s.save_user_profile_preset(&a, "One").unwrap();
    s.delete_user_profile_preset("one").unwrap();
    assert!(s.user_profile_presets().is_empty());
    assert!(s.delete_user_profile_preset("one").is_err());
}

#[test]
fn a_saved_kerb_look_applies_to_another_kerb() {
    let (mut s, _, a) = with_both();
    s.set_kerb_width(&a, 2.5).unwrap();
    s.save_user_kerb_preset(&a, "Wide").unwrap();
    assert_eq!(s.user_kerb_presets(), vec!["Wide"]);
    let b = s
        .add_kerb_at(super::super::profile::tests::on_track(300.0))
        .unwrap();
    s.apply_user_kerb_preset(&b, "wide").unwrap();
    let widths: Vec<f64> = s.kerb_views().iter().map(|k| k.width_m).collect();
    assert_eq!(widths, vec![2.5, 2.5]);
    assert!(s.apply_user_kerb_preset(&b, "nope").is_err());
    assert!(s.apply_user_kerb_preset("k99", "Wide").is_err());
    assert!(s.save_user_kerb_preset("k99", "X").is_err());
    s.delete_user_kerb_preset("Wide").unwrap();
    assert!(s.delete_user_kerb_preset("Wide").is_err());
}

#[test]
fn presets_persist_in_the_file_across_sessions() {
    let (_dir, path) = file();
    let (mut s, slice, kerb) = with_both();
    assert_eq!(s.open_preset_file(&path), "");
    s.save_user_profile_preset(&slice, "P").unwrap();
    s.save_user_kerb_preset(&kerb, "K").unwrap();
    let mut fresh = stadium();
    assert_eq!(fresh.open_preset_file(&path), "");
    assert_eq!(fresh.user_profile_presets(), vec!["P"]);
    assert_eq!(fresh.user_kerb_presets(), vec!["K"]);
    fresh.delete_user_kerb_preset("K").unwrap();
    let mut again = stadium();
    again.open_preset_file(&path);
    assert!(again.user_kerb_presets().is_empty());
}

#[test]
fn a_change_that_cannot_be_written_is_not_kept() {
    let (dir, _) = file();
    let (mut s, slice, _) = with_both();
    // A file where the folder should be, so the write fails.
    let blocker = dir.path().join("blocker");
    std::fs::write(&blocker, "x").unwrap();
    s.open_preset_file(&blocker.join("presets.json").display().to_string());
    assert!(s.save_user_profile_preset(&slice, "P").is_err());
    assert!(s.user_profile_presets().is_empty());
}

#[test]
fn an_unreadable_file_is_reported_and_set_aside() {
    let (_dir, path) = file();
    std::fs::write(&path, "junk").unwrap();
    let mut s = stadium();
    assert!(s.open_preset_file(&path).contains("kept as"));
    assert!(s.user_profile_presets().is_empty());
}

#[test]
fn an_unreadable_file_locks_saving_and_is_not_overwritten() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("presets.json");
    // A folder where the file should be cannot be read as a file.
    std::fs::create_dir(&path).unwrap();
    let (mut s, slice, _) = with_both();
    assert!(
        s.open_preset_file(&path.display().to_string())
            .contains("will not be saved")
    );
    assert!(s.save_user_profile_preset(&slice, "P").is_err());
    assert!(path.is_dir());
}
