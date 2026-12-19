//! Tests for the user preset library.

use super::*;
use crate::kerb::{ProfilePoint as KerbPoint, Ribs};
use crate::layout::Station;
use crate::pit::Side;
use crate::surface::{Pivot, ProfilePreset};

/// A cross-section to save.
pub(super) fn shape() -> ProfileShape {
    ProfileShape::preset(ProfilePreset::ALL[1])
}

/// A kerb with an edited look.
pub(super) fn kerb() -> Kerb {
    Kerb {
        id: "k1".to_owned(),
        side: Side::Left,
        start: Station::new("e1", 0.1),
        end: Station::new("e1", 0.9),
        width_m: 1.5,
        height_m: 0.08,
        profile: KerbProfile::Custom,
        look: KerbLook {
            profile_points: Some(vec![KerbPoint { t: 0.5, rise: 0.7 }]),
            ribs: None,
            colours: None,
        },
    }
}

/// A scratch folder for file tests.
pub(super) fn folder() -> tempfile::TempDir {
    tempfile::tempdir().expect("scratch folder")
}

#[test]
fn clean_name_trims_and_rejects_empty_or_long() {
    assert_eq!(clean_name("  Wet kerb ").unwrap(), "Wet kerb");
    assert!(clean_name("   ").is_err());
    assert!(clean_name(&"x".repeat(MAX_NAME_CHARS + 1)).is_err());
    assert!(clean_name(&"x".repeat(MAX_NAME_CHARS)).is_ok());
}

#[test]
fn same_name_ignores_case() {
    assert!(same_name("Crown", "crown"));
    assert!(!same_name("Crown", "Crowns"));
}

#[test]
fn profiles_save_find_replace_and_delete() {
    let mut library = PresetLibrary::default();
    library.save_profile(" Mine ", shape()).unwrap();
    assert_eq!(library.profile_names(), vec!["Mine"]);
    assert_eq!(library.profile("mine"), Some(&shape()));
    // Saving under the same name (any case) replaces rather than adds.
    let mut other = shape();
    other.pivot = Pivot::LeftEdge;
    library.save_profile("MINE", other.clone()).unwrap();
    assert_eq!(library.profiles.len(), 1);
    assert_eq!(library.profile("Mine"), Some(&other));
    assert!(library.delete_profile("mine"));
    assert!(!library.delete_profile("mine"));
    assert!(library.profile("Mine").is_none());
}

#[test]
fn profile_save_refuses_bad_names_and_shapes() {
    let mut library = PresetLibrary::default();
    assert!(library.save_profile("", shape()).is_err());
    let mut bad = shape();
    bad.points.truncate(1);
    assert!(library.save_profile("Bad", bad).is_err());
    assert!(library.profiles.is_empty());
}

#[test]
fn kerbs_save_find_replace_and_delete() {
    let mut library = PresetLibrary::default();
    library
        .save_kerb(KerbPreset::from_kerb(" Sausage ", &kerb()))
        .unwrap();
    assert_eq!(library.kerb_names(), vec!["Sausage"]);
    let found = library.kerb("sausage").expect("saved");
    assert_eq!((found.width_m, found.profile), (1.5, KerbProfile::Custom));
    // The place on the track is not saved.
    let json = library.to_json();
    assert!(!json.contains("start") && !json.contains("\"side\""));
    library
        .save_kerb(KerbPreset::from_kerb("SAUSAGE", &kerb()))
        .unwrap();
    assert_eq!(library.kerbs.len(), 1);
    assert!(library.delete_kerb("Sausage"));
    assert!(!library.delete_kerb("Sausage"));
}

#[test]
fn kerb_save_refuses_numbers_out_of_range() {
    let mut library = PresetLibrary::default();
    let mut wide = KerbPreset::from_kerb("Wide", &kerb());
    wide.width_m = MAX_WIDTH_M + 1.0;
    assert!(library.save_kerb(wide).is_err());
    let mut tall = KerbPreset::from_kerb("Tall", &kerb());
    tall.height_m = MAX_HEIGHT_M + 1.0;
    assert!(library.save_kerb(tall).is_err());
    let mut ribs = KerbPreset::from_kerb("Ribs", &kerb());
    ribs.look.ribs = Some(Ribs {
        height_m: 9.0,
        width_m: 9.0,
        spacing_m: 9.0,
    });
    assert!(library.save_kerb(ribs).is_err());
    assert!(
        library
            .save_kerb(KerbPreset::from_kerb("", &kerb()))
            .is_err()
    );
    assert!(library.kerbs.is_empty());
}

#[test]
fn a_full_list_refuses_a_new_name_but_still_replaces() {
    let mut library = PresetLibrary::default();
    for k in 0..MAX_PRESETS {
        library.save_profile(&format!("p{k}"), shape()).unwrap();
    }
    assert!(library.save_profile("one more", shape()).is_err());
    assert!(library.save_profile("P0", shape()).is_ok());
    assert_eq!(library.profiles.len(), MAX_PRESETS);
}

#[test]
fn json_round_trips_both_kinds() {
    let mut library = PresetLibrary::default();
    library.save_profile("A", shape()).unwrap();
    library
        .save_kerb(KerbPreset::from_kerb("B", &kerb()))
        .unwrap();
    let again = PresetLibrary::from_json(&library.to_json()).unwrap().0;
    assert_eq!(again, library);
}

#[test]
fn from_json_rejects_junk_and_newer_versions_and_tidies() {
    assert!(PresetLibrary::from_json("{").is_err());
    assert!(PresetLibrary::from_json(r#"{"version": 99}"#).is_err());
    let mut library = PresetLibrary::default();
    library.save_profile("Keep", shape()).unwrap();
    library.profiles.push(ProfileEntry {
        name: String::new(),
        shape: shape(),
    });
    let mut broken = KerbPreset::from_kerb("Broken", &kerb());
    broken.width_m = 99.0;
    library.kerbs.push(broken);
    let (read, dropped) = PresetLibrary::from_json(&library.to_json()).unwrap();
    assert_eq!(dropped, 2);
    assert_eq!(read.profile_names(), vec!["Keep"]);
    assert!(read.kerbs.is_empty());
}

#[test]
fn tidy_cuts_a_list_to_the_limit() {
    let mut library = PresetLibrary::default();
    for k in 0..=MAX_PRESETS {
        library.profiles.push(ProfileEntry {
            name: format!("p{k}"),
            shape: shape(),
        });
    }
    assert_eq!(library.tidy(), 1);
    assert_eq!(library.profiles.len(), MAX_PRESETS);
}
