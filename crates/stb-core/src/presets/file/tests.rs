//! Tests for the preset file's reading and writing.

use super::*;
use crate::presets::tests::{folder, kerb, shape};
use crate::presets::{KerbPreset, ProfileEntry};

#[test]
fn save_then_load_round_trips_through_a_file_and_makes_the_folder() {
    let dir = folder();
    let path = dir.path().join("deeper").join("presets.json");
    let mut library = PresetLibrary::default();
    library
        .save_kerb(KerbPreset::from_kerb("B", &kerb()))
        .unwrap();
    library.save(&path).unwrap();
    assert!(
        !with_suffix(&path, TEMP_SUFFIX).exists(),
        "scratch file left behind"
    );
    let loaded = PresetLibrary::load(&path);
    assert_eq!(
        (loaded.library, loaded.note, loaded.locked),
        (library, None, false)
    );
}

#[test]
fn load_of_a_missing_file_is_an_empty_library() {
    let dir = folder();
    let loaded = PresetLibrary::load(&dir.path().join("nothing.json"));
    assert_eq!(loaded, Loaded::default());
}

#[test]
fn load_of_a_broken_file_sets_it_aside() {
    let dir = folder();
    let path = dir.path().join("presets.json");
    fs::write(&path, "not json").unwrap();
    let loaded = PresetLibrary::load(&path);
    assert_eq!(loaded.library, PresetLibrary::default());
    assert!(!loaded.locked);
    assert!(loaded.note.expect("a reason").contains("kept as"));
    assert!(!path.exists());
    assert_eq!(
        fs::read_to_string(with_suffix(&path, BAD_SUFFIX)).unwrap(),
        "not json"
    );
}

#[test]
fn save_reports_a_folder_it_cannot_make() {
    let dir = folder();
    // A file where the folder should be.
    let blocker = dir.path().join("blocker");
    fs::write(&blocker, "x").unwrap();
    let error = PresetLibrary::default()
        .save(&blocker.join("presets.json"))
        .unwrap_err();
    assert!(error.contains("could not save"));
}

#[test]
fn with_suffix_appends_after_the_whole_name() {
    assert_eq!(
        with_suffix(Path::new("/a/presets.json"), "bad"),
        PathBuf::from("/a/presets.json.bad")
    );
}

#[test]
fn save_reports_a_file_it_cannot_replace() {
    let dir = folder();
    // A folder sits where the file should go, so the final rename fails.
    let path = dir.path().join("presets.json");
    fs::create_dir(&path).unwrap();
    fs::write(path.join("x"), "x").unwrap();
    assert!(
        PresetLibrary::default()
            .save(&path)
            .unwrap_err()
            .contains("could not save")
    );
    // And a scratch file that cannot be written.
    fs::remove_file(with_suffix(&path, TEMP_SUFFIX)).unwrap();
    fs::create_dir(with_suffix(&path, TEMP_SUFFIX)).unwrap();
    assert!(PresetLibrary::default().save(&path).is_err());
}

#[test]
fn a_file_that_is_not_text_is_set_aside_not_treated_as_missing() {
    let dir = folder();
    let path = dir.path().join("presets.json");
    fs::write(&path, [0xff, 0xfe, 0x00, 0x9f]).unwrap();
    let loaded = PresetLibrary::load(&path);
    assert!(loaded.note.expect("a reason").contains("kept as"));
    assert!(!path.exists());
    assert_eq!(
        fs::read(with_suffix(&path, BAD_SUFFIX)).unwrap(),
        [0xff, 0xfe, 0x00, 0x9f]
    );
}

#[test]
fn a_file_that_cannot_be_read_locks_the_store_and_stays_put() {
    let dir = folder();
    // A folder where the file should be: reading it fails with something other than not-found.
    let path = dir.path().join("presets.json");
    fs::create_dir(&path).unwrap();
    let loaded = PresetLibrary::load(&path);
    assert!(loaded.locked);
    assert!(loaded.note.expect("a reason").contains("will not be saved"));
    assert!(path.is_dir());
}

#[test]
fn an_earlier_bad_file_is_never_replaced() {
    let dir = folder();
    let path = dir.path().join("presets.json");
    fs::write(&path, "first").unwrap();
    let _ = PresetLibrary::load(&path);
    fs::write(&path, "second").unwrap();
    let _ = PresetLibrary::load(&path);
    assert_eq!(
        fs::read_to_string(with_suffix(&path, BAD_SUFFIX)).unwrap(),
        "first"
    );
    let second = with_suffix(&with_suffix(&path, BAD_SUFFIX), "1");
    assert_eq!(fs::read_to_string(second).unwrap(), "second");
}

#[test]
fn dropped_entries_are_mentioned_in_the_load_note() {
    let dir = folder();
    let path = dir.path().join("presets.json");
    let mut library = PresetLibrary::default();
    library.save_profile("Keep", shape()).unwrap();
    library.profiles.push(ProfileEntry {
        name: String::new(),
        shape: shape(),
    });
    fs::write(&path, library.to_json()).unwrap();
    let loaded = PresetLibrary::load(&path);
    assert_eq!(loaded.library.profile_names(), vec!["Keep"]);
    assert!(loaded.note.expect("a note").contains("1 saved preset"));
}
