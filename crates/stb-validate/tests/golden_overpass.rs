//! Golden test for bridges over the track after deck end ties were cut into short
//! pieces (T-086): the T-129 figure-eights, and the pit lane bridge with default
//! areas round it, export with no ground gaps.

use stb_core::editor::{Editor, open_file};
use stb_core::export::{ExportSpec, write_files};

#[allow(
    dead_code,
    reason = "shared by several test files, each uses part of it"
)]
mod common;
use common::{EXPORT_WARNINGS, PIT_EXPORT_WARNINGS, TEXTURE_SIDE, assert_warnings, validate};

/// `text` (a `.stbtrack` save) opened, with default areas when `areas`, exported and
/// validated against the `expected` warnings.
fn exports_clean(text: &str, areas: bool, expected: &[&str]) {
    let mut editor = Editor::default();
    editor.open(open_file(text).unwrap(), 0).unwrap();
    if areas {
        editor.place_default_areas(0).unwrap();
    }
    let mut spec = ExportSpec::new("bridge");
    spec.texture_side = TEXTURE_SIDE;
    let built = editor.build_export(&spec).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let folder = write_files(dir.path(), &built.files).unwrap();
    assert_warnings(&validate(&folder), expected);
}

#[test]
fn the_figure_eight_bridges_still_export_clean() {
    let overpass = include_str!("fixtures/overpass-circuit.stbtrack");
    exports_clean(overpass, false, &EXPORT_WARNINGS);
    exports_clean(overpass, true, &EXPORT_WARNINGS);
    let hill = include_str!("fixtures/overpass-hill-circuit.stbtrack");
    exports_clean(hill, false, &EXPORT_WARNINGS);
}

/// The names of the meshes in the `.kn5` of the circuit `text` exports, after `edit`.
fn mesh_names(text: &str, edit: impl FnOnce(&mut Editor)) -> Vec<String> {
    let mut editor = Editor::default();
    editor.open(open_file(text).unwrap(), 0).unwrap();
    edit(&mut editor);
    let mut spec = ExportSpec::new("bridge");
    spec.texture_side = TEXTURE_SIDE;
    let built = editor.build_export(&spec).unwrap();
    let kn5 = stb_core::kn5::read_kn5(built.files.get("bridge.kn5").unwrap()).unwrap();
    kn5.root
        .walk()
        .into_iter()
        .map(|n| n.name.clone())
        .collect()
}

#[test]
fn the_road_crossing_itself_has_a_slab_walls_and_optional_piers() {
    let overpass = include_str!("fixtures/overpass-circuit.stbtrack");
    // The default bridge: a visual slab, with collision parapets and abutments.
    let plain = mesh_names(overpass, |_| {});
    assert!(plain.iter().any(|n| n.starts_with("BRIDGE")));
    assert!(plain.iter().any(|n| n.contains("WALL")));
    // Piers add walls; with every part set to zero the bridge is only the road.
    let piers = mesh_names(overpass, |e| {
        e.set_road_bridge_field("pierSpacingM", 6.0, 1).unwrap();
    });
    assert!(piers.len() > plain.len());
    let bare = mesh_names(overpass, |e| {
        for name in ["deckThicknessM", "parapetHeightM", "abutmentM"] {
            e.set_road_bridge_field(name, 0.0, 1).unwrap();
        }
    });
    assert!(!bare.iter().any(|n| n.starts_with("BRIDGE")));
}

#[test]
fn the_road_bridge_with_piers_exports_clean() {
    let mut editor = Editor::default();
    let overpass = include_str!("fixtures/overpass-circuit.stbtrack");
    editor.open(open_file(overpass).unwrap(), 0).unwrap();
    editor
        .set_road_bridge_field("pierSpacingM", 6.0, 1)
        .unwrap();
    let mut spec = ExportSpec::new("bridge");
    spec.texture_side = TEXTURE_SIDE;
    let built = editor.build_export(&spec).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let folder = write_files(dir.path(), &built.files).unwrap();
    assert_warnings(&validate(&folder), &EXPORT_WARNINGS);
}

#[test]
fn the_pit_bridge_exports_clean_with_default_areas() {
    let crossing = include_str!("fixtures/pit-crossing-circuit.stbtrack");
    exports_clean(crossing, true, &PIT_EXPORT_WARNINGS);
}
