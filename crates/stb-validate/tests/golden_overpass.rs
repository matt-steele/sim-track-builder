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

#[test]
fn the_pit_bridge_exports_clean_with_default_areas() {
    let crossing = include_str!("fixtures/pit-crossing-circuit.stbtrack");
    exports_clean(crossing, true, &PIT_EXPORT_WARNINGS);
}
