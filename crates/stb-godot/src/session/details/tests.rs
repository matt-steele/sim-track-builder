//! Unit tests for the track details in the session.

use crate::session::Session;
use crate::session::tests::stadium;

#[test]
fn every_field_is_listed_empty_at_first() {
    let rows = stadium().track_detail_rows();
    assert_eq!(rows.len(), stb_core::details::DETAIL_FIELDS.len());
    assert_eq!(rows[0].name, "displayName");
    assert!(
        rows.iter()
            .all(|r| r.value.is_empty() && !r.label.is_empty())
    );
    assert!(rows.iter().any(|r| r.multiline));
}

#[test]
fn a_detail_is_set_shown_and_undone() {
    let mut s = stadium();
    s.set_track_detail("tags", "circuit, hilly").unwrap();
    let rows = s.track_detail_rows();
    let tags = rows.iter().find(|r| r.name == "tags").unwrap();
    assert_eq!(tags.value, "circuit, hilly");
    assert!(s.undo());
    assert!(s.track_detail_rows().iter().all(|r| r.value.is_empty()));
}

#[test]
fn a_bad_detail_is_refused_with_a_reason() {
    let mut s = stadium();
    assert!(
        s.set_track_detail("colour", "red")
            .unwrap_err()
            .contains("colour")
    );
    assert!(s.set_track_detail("author", &"a".repeat(999)).is_err());
}

#[test]
fn the_export_target_is_remembered_saved_and_reopened() {
    let dir = tempfile::tempdir().expect("temp");
    let mut s = stadium();
    assert_eq!(s.export_target(), (String::new(), String::new()));
    s.set_export_target("laguna", "/tracks").unwrap();
    assert_eq!(s.export_target(), ("laguna".into(), "/tracks".into()));
    // It is not a picker field, so the details list does not show it.
    assert!(s.track_detail_rows().iter().all(|r| r.value.is_empty()));
    // It survives a save and a reopen.
    let path = dir.path().join("t.stbtrack");
    s.save_path(&path, "").unwrap();
    let mut reopened = Session::default();
    reopened.open_path(&path).unwrap();
    assert_eq!(
        reopened.export_target(),
        ("laguna".into(), "/tracks".into())
    );
    // Too long a folder is refused with a reason.
    assert!(s.set_export_target("x", &"f".repeat(999)).is_err());
}

#[test]
fn remembering_the_export_target_is_not_an_edit() {
    let mut s = stadium();
    s.mark_saved();
    let steps = s.editor().can_undo();
    s.set_export_target("laguna", "/tracks").unwrap();
    assert!(!s.is_modified());
    assert_eq!(s.editor().can_undo(), steps);
    // A later edit and its undo leave the target alone.
    s.set_field(0, "lengthM", serde_json::json!(60.0)).unwrap();
    s.set_export_target("other", "/more").unwrap();
    assert!(s.undo());
    assert_eq!(s.export_target(), ("other".into(), "/more".into()));
    assert!(s.redo());
    assert_eq!(s.export_target(), ("other".into(), "/more".into()));
}

#[test]
fn the_boundary_wall_is_on_until_switched_off_and_undoes() {
    let mut s = stadium();
    assert!(s.boundary_wall());
    s.set_boundary_wall(false).unwrap();
    assert!(!s.boundary_wall());
    assert!(s.undo());
    assert!(s.boundary_wall());
}

#[test]
fn the_performance_preset_is_high_until_picked_and_undoes() {
    let mut s = stadium();
    assert_eq!(s.performance_presets(), ["low", "medium", "high"]);
    assert_eq!(s.performance_preset(), "high");
    s.set_performance_preset("low").unwrap();
    assert_eq!(s.performance_preset(), "low");
    assert!(s.undo());
    assert_eq!(s.performance_preset(), "high");
    // A name that is not a preset is refused and changes nothing.
    assert!(s.set_performance_preset("ultra").is_err());
    assert_eq!(s.performance_preset(), "high");
}

#[test]
fn performance_overrides_are_listed_set_undone_and_saved() {
    let dir = tempfile::tempdir().expect("temp");
    let mut s = stadium();
    let rows = s.performance_override_rows();
    assert_eq!(rows.len(), stb_core::performance::OVERRIDE_FIELDS.len());
    assert!(rows.iter().all(|r| r.value.is_empty() && r.min < r.max));
    // One set is one undo step, and clearing with empty text works.
    s.set_track_detail("maxDrawCalls", "900").unwrap();
    assert_eq!(s.performance_override_rows()[1].value, "900");
    assert!(s.undo());
    assert!(s.performance_override_rows()[1].value.is_empty());
    // A value outside the range is refused with a reason, and kept off the track.
    let reason = s.set_track_detail("lodScalePct", "5").unwrap_err();
    assert!(reason.contains("LOD scale"));
    // It survives a save and a reopen.
    s.set_track_detail("scatterDensityPct", "40").unwrap();
    let path = dir.path().join("t.stbtrack");
    s.save_path(&path, "").unwrap();
    let mut reopened = Session::default();
    reopened.open_path(&path).unwrap();
    assert_eq!(reopened.performance_override_rows()[3].value, "40");
}

#[test]
fn the_budget_summary_follows_the_preset_and_the_overrides() {
    let mut s = stadium();
    // Before a pick the default preset speaks, with the cars' reserve already taken off.
    let before = s.performance_budget_summary();
    assert!(before.contains("The track may use"));
    // A different preset and a cap the reserve swallows both show.
    s.set_performance_preset("low").unwrap();
    assert_ne!(s.performance_budget_summary(), before);
    s.set_track_detail("maxDrawCalls", "50").unwrap();
    assert!(
        s.performance_budget_summary()
            .contains("all taken by the cars")
    );
    // Clearing the cap puts the plain summary back.
    s.set_track_detail("maxDrawCalls", "").unwrap();
    assert!(!s.performance_budget_summary().contains("all taken"));
}

#[test]
fn the_biome_is_auto_until_picked_and_undoes() {
    let mut s = stadium();
    assert_eq!(s.biomes(), ["arid", "temperate", "forest", "tropical"]);
    assert_eq!(s.biome(), "");
    assert_eq!(s.biome_note(), stb_core::biome::AUTO_HINT);
    s.set_biome("arid").unwrap();
    assert_eq!(s.biome(), "arid");
    assert!(s.undo());
    assert_eq!(s.biome(), "");
    // A name that is not a biome is refused and changes nothing.
    assert!(s.set_biome("arctic").is_err());
    assert_eq!(s.biome(), "");
}
