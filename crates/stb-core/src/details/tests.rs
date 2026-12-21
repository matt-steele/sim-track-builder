//! Unit tests for the parent module.
use super::*;

#[test]
fn every_listed_field_can_be_read_and_set() {
    // The UI list and the getter and setter agree on every name.
    let mut details = TrackDetails::default();
    for field in DETAIL_FIELDS {
        assert_eq!(details.get(field.name).unwrap(), "");
        details.set(field.name, "x").unwrap();
        assert_eq!(details.get(field.name).unwrap(), "x");
    }
    assert!(!details.is_empty());
}

#[test]
fn text_is_trimmed_and_unknown_names_refused() {
    let mut details = TrackDetails::default();
    details.set("city", "  Scarperia \n").unwrap();
    assert_eq!(details.city, "Scarperia");
    assert_eq!(
        details.set("colour", "red"),
        Err(DetailError::Unknown("colour".into()))
    );
    assert_eq!(
        details.get("colour"),
        Err(DetailError::Unknown("colour".into()))
    );
    assert!(
        DetailError::Unknown("colour".into())
            .to_string()
            .contains("colour")
    );
}

#[test]
fn long_text_is_refused_and_changes_nothing() {
    let mut details = TrackDetails::default();
    details.set("author", "Me").unwrap();
    let long = "a".repeat(MAX_TEXT_CHARS + 1);
    let err = details.set("author", &long).unwrap_err();
    assert_eq!(err, DetailError::TooLong("Author"));
    assert!(err.to_string().contains("Author"));
    assert_eq!(details.author, "Me");
    // Exactly the limit is fine, counted in characters not bytes.
    details.set("author", &"é".repeat(MAX_TEXT_CHARS)).unwrap();
    // An unknown name still reports a generic label.
    assert_eq!(label_of("nope"), "The text");
}

#[test]
fn tags_split_trim_and_drop_repeats() {
    let mut details = TrackDetails::default();
    details
        .set("tags", " circuit, Italy ,, circuit,ITALY ,hilly")
        .unwrap();
    assert_eq!(details.tags, ["circuit", "Italy", "hilly"]);
    assert_eq!(details.get("tags").unwrap(), "circuit, Italy, hilly");
    // Clearing the text clears the tags.
    details.set("tags", "").unwrap();
    assert!(details.tags.is_empty());
}

#[test]
fn too_many_or_too_long_tags_are_refused() {
    let mut details = TrackDetails::default();
    details.set("tags", "keep").unwrap();
    let many = (0..=MAX_TAGS)
        .map(|i| format!("t{i}"))
        .collect::<Vec<_>>()
        .join(",");
    assert_eq!(details.set("tags", &many), Err(DetailError::BadTags));
    let long = "t".repeat(MAX_TAG_CHARS + 1);
    assert_eq!(details.set("tags", &long), Err(DetailError::BadTags));
    assert_eq!(details.tags, ["keep"]);
    assert!(DetailError::BadTags.to_string().contains("tags"));
}

#[test]
fn apply_changes_only_what_is_set() {
    let spec = ExportSpec::new("my_track");
    // Nothing set: the spec is untouched (the old export).
    assert_eq!(TrackDetails::default().apply(&spec), spec);
    let mut details = TrackDetails::default();
    for (name, text) in [
        ("displayName", "My Track"),
        ("country", "Italy"),
        ("city", "Scarperia"),
        ("description", "Fast"),
        ("tags", "circuit, original"),
        ("author", "Me"),
        ("version", "1.0"),
    ] {
        details.set(name, text).unwrap();
    }
    let out = details.apply(&spec);
    assert_eq!(out.display_name, "My Track");
    assert_eq!(out.country, "Italy");
    assert_eq!(out.city, "Scarperia");
    assert_eq!(out.description, "Fast");
    assert_eq!(out.tags, ["circuit", "original"]);
    assert_eq!((out.author.as_str(), out.version.as_str()), ("Me", "1.0"));
}

#[test]
fn an_empty_display_name_keeps_the_files_name() {
    let mut spec = ExportSpec::new("id");
    spec.display_name = "From the file".into();
    assert_eq!(
        TrackDetails::default().apply(&spec).display_name,
        "From the file"
    );
}

#[test]
fn saves_as_camel_case_and_reads_partial_objects() {
    let mut details = TrackDetails::default();
    details.set("displayName", "N").unwrap();
    let value = serde_json::to_value(&details).unwrap();
    assert_eq!(value["displayName"], "N");
    let back: TrackDetails = serde_json::from_value(serde_json::json!({"city": "C"})).unwrap();
    assert_eq!(back.city, "C");
    assert!(TrackDetails::default().is_empty());
}

#[test]
fn the_export_target_is_read_set_and_kept_out_of_the_picker_fields() {
    let mut details = TrackDetails::default();
    details.set(EXPORT_ID_KEY, " laguna ").unwrap();
    details.set(EXPORT_FOLDER_KEY, "/tracks").unwrap();
    assert_eq!(details.get(EXPORT_ID_KEY).unwrap(), "laguna");
    assert_eq!(details.get(EXPORT_FOLDER_KEY).unwrap(), "/tracks");
    assert!(!details.is_empty());
    // The picker's field list stays the editable text fields only.
    assert!(
        DETAIL_FIELDS
            .iter()
            .all(|f| f.name != EXPORT_ID_KEY && f.name != EXPORT_FOLDER_KEY)
    );
}

#[test]
fn the_boundary_wall_switch_reads_and_writes_on_and_off() {
    let mut details = TrackDetails::default();
    // On by default; the saved flag is the opposite, so an untouched track saves nothing.
    assert_eq!(details.get(BOUNDARY_WALL_KEY).unwrap(), SWITCH_ON);
    assert!(details.is_empty());
    details.set(BOUNDARY_WALL_KEY, SWITCH_OFF).unwrap();
    assert!(details.no_boundary_wall);
    assert_eq!(details.get(BOUNDARY_WALL_KEY).unwrap(), SWITCH_OFF);
    details.set(BOUNDARY_WALL_KEY, SWITCH_ON).unwrap();
    assert!(details.is_empty());
    // Anything else is refused and changes nothing.
    assert_eq!(
        details.set(BOUNDARY_WALL_KEY, "maybe"),
        Err(DetailError::BadSwitch)
    );
    assert!(DetailError::BadSwitch.to_string().contains("on"));
}

#[test]
fn the_performance_preset_defaults_to_high_and_saves_only_a_change() {
    let mut details = TrackDetails::default();
    // High by default, and an untouched track saves nothing.
    assert_eq!(details.get(PERFORMANCE_PRESET_KEY).unwrap(), "high");
    details.set(PERFORMANCE_PRESET_KEY, " Low ").unwrap();
    assert_eq!(details.get(PERFORMANCE_PRESET_KEY).unwrap(), "low");
    assert!(!details.is_empty());
    // Picking the default again leaves nothing to save.
    details.set(PERFORMANCE_PRESET_KEY, "high").unwrap();
    assert!(details.is_empty());
    // Anything else is refused and changes nothing.
    details.set(PERFORMANCE_PRESET_KEY, "medium").unwrap();
    assert_eq!(
        details.set(PERFORMANCE_PRESET_KEY, "ultra"),
        Err(DetailError::BadPreset)
    );
    assert_eq!(details.preset_name(), "medium");
    assert!(DetailError::BadPreset.to_string().contains("medium"));
}

#[test]
fn performance_overrides_are_details_with_their_own_errors() {
    let mut details = TrackDetails::default();
    details.set("maxMaterials", "50").unwrap();
    assert_eq!(details.get("maxMaterials").unwrap(), "50");
    assert!(!details.is_empty());
    let bad = details.set("maxMaterials", "2").unwrap_err();
    assert!(matches!(bad, DetailError::BadOverride(_)));
    assert!(bad.to_string().contains("Max materials"));
    // The old value stands, and clearing returns the details to empty.
    assert_eq!(details.get("maxMaterials").unwrap(), "50");
    details.set("maxMaterials", "").unwrap();
    assert!(details.is_empty());
}

#[test]
fn the_biome_is_auto_until_picked_and_saves_only_a_pick() {
    let mut details = TrackDetails::default();
    assert_eq!(details.get(BIOME_KEY).unwrap(), "");
    details.set(BIOME_KEY, " Arid ").unwrap();
    assert_eq!(details.get(BIOME_KEY).unwrap(), "arid");
    assert!(!details.is_empty());
    // Auto again leaves nothing to save.
    details.set(BIOME_KEY, "").unwrap();
    assert!(details.is_empty());
    // A name that is no biome is refused and changes nothing.
    details.set(BIOME_KEY, "temperate").unwrap();
    assert_eq!(details.set(BIOME_KEY, "forest"), Err(DetailError::BadBiome));
    assert_eq!(details.biome, "temperate");
    assert!(DetailError::BadBiome.to_string().contains("arid"));
}

#[test]
fn a_save_with_an_unlisted_biome_keeps_it() {
    let details: TrackDetails = serde_json::from_str(r#"{"biome":"forest"}"#).unwrap();
    assert_eq!(details.get(BIOME_KEY).unwrap(), "forest");
}
