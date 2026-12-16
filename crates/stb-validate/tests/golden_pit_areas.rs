//! Golden tests for drivable areas that overlap the pit lane (T-212, T-213): Cholla
//! Ridge's pit entry joins the road inside the default gravel and asphalt, and its pit
//! exit climbs a bridge beside which a verge band can run. The areas used to lie over
//! the lane at another height, and the land's seams stepped where they crossed its edge.

use stb_core::editor::{Editor, open_file};
use stb_core::export::{ExportSpec, write_files};
use stb_core::ground::SurfaceKind;
use stb_core::layout::Station;
use stb_core::pit::Side;

#[allow(
    dead_code,
    reason = "shared by several test files, each uses part of it"
)]
mod common;
use common::{PIT_EXPORT_WARNINGS, TEXTURE_SIDE, assert_warnings, validate};

/// Cholla Ridge as saved (the background photo left out): a pit lane whose exit crosses
/// the start straight on a bridge.
const CHOLLA: &str = include_str!("fixtures/cholla-pit-circuit.stbtrack");

/// How far out the verge band reaches, metres: wide enough to cover the lane's ramps.
const BAND_WIDTH_M: f64 = 14.0;
/// Where the band starts and ends along the long straight (element `e3`), as fractions.
const BAND_SPAN: (f64, f64) = (0.9, 0.999);

/// The track opened with `edit` applied, exported and validated against `expected`.
fn exports_clean(edit: impl FnOnce(&mut Editor), expected: &[&str]) {
    let mut editor = Editor::default();
    editor.open(open_file(CHOLLA).unwrap(), 0).unwrap();
    edit(&mut editor);
    let mut spec = ExportSpec::new("cholla");
    spec.texture_side = TEXTURE_SIDE;
    let built = editor.build_export(&spec).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let folder = write_files(dir.path(), &built.files).unwrap();
    assert_warnings(&validate(&folder), expected);
}

#[test]
fn the_saved_areas_and_the_pit_lane_export_clean() {
    exports_clean(|_| {}, &PIT_EXPORT_WARNINGS);
}

#[test]
fn default_areas_round_the_pit_entry_have_no_ground_gaps() {
    // Five gaps of up to 6 cm where the pit entry crosses the first corner's gravel.
    exports_clean(
        |e| {
            e.place_default_areas(0).unwrap();
        },
        &PIT_EXPORT_WARNINGS,
    );
}

#[test]
fn a_verge_band_beside_the_pit_ramps_has_no_ground_gaps() {
    // A gap of 5 cm where the band's edge crossed the lane's ramp, on top of
    // the areas the track was saved with.
    exports_clean(
        |e| {
            let anchors = (
                Station::new("e3", BAND_SPAN.0),
                Station::new("e3", BAND_SPAN.1),
            );
            e.add_runoff_band(SurfaceKind::Grass, Side::Left, anchors, BAND_WIDTH_M, 1)
                .unwrap();
        },
        &PIT_EXPORT_WARNINGS,
    );
}
