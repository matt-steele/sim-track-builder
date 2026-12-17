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

/// Cholla Ridge on flat natural ground with no areas (T-221): no imported ground,
/// terrain points, curves or relief, so every gap is the land's own at the bridge.
const CHOLLA_FLAT: &str = include_str!("fixtures/cholla-flat-pit-circuit.stbtrack");

/// Cholla Ridge as saved with its verge band "Grass 1" (the background photo left out,
/// T-249): the band's outer edge runs 0.3 to 0.7 m beside the pit lane's raised ramp.
const CHOLLA_VERGE: &str = include_str!("fixtures/cholla-verge-circuit.stbtrack");

/// How far out the verge band reaches, metres: wide enough to cover the lane's ramps.
const BAND_WIDTH_M: f64 = 14.0;
/// Where the band starts and ends along the long straight (element `e3`), as fractions.
const BAND_SPAN: (f64, f64) = (0.9, 0.999);

/// The track `saved` opened with `edit` applied, exported and validated against `expected`.
fn exports_clean_from(saved: &str, edit: impl FnOnce(&mut Editor), expected: &[&str]) {
    let mut editor = Editor::default();
    editor.open(open_file(saved).unwrap(), 0).unwrap();
    edit(&mut editor);
    let mut spec = ExportSpec::new("cholla");
    spec.texture_side = TEXTURE_SIDE;
    let built = editor.build_export(&spec).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let folder = write_files(dir.path(), &built.files).unwrap();
    assert_warnings(&validate(&folder), expected);
}

/// [`exports_clean_from`] the saved Cholla Ridge.
fn exports_clean(edit: impl FnOnce(&mut Editor), expected: &[&str]) {
    exports_clean_from(CHOLLA, edit, expected);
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

#[test]
fn flat_ground_and_no_areas_leave_no_gap_at_the_bridge_ends() {
    // Three gaps of up to 9 cm where the land's tie left the deck's edge in one step.
    exports_clean_from(CHOLLA_FLAT, |_| {}, &PIT_EXPORT_WARNINGS);
}

#[test]
fn a_verge_band_beside_the_raised_pit_lane_has_no_ground_gaps() {
    // One gap of 7 cm at the pit exit's ramp: the band's edge was 0.28 m from the lane
    // edge, 1 m below it, and the land between fell 1 m in that, too steep to be level
    // and too gentle to be a wall.
    exports_clean_from(CHOLLA_VERGE, |_| {}, &PIT_EXPORT_WARNINGS);
}

#[test]
fn a_verge_band_under_the_deck_end_on_flat_ground_has_no_gaps() {
    // The band's edge runs under the deck's end, beside the land's drop at the tie.
    exports_clean_from(
        CHOLLA_FLAT,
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

/// How far the entry road hugs the track edge before leaving it, metres (T-224). It
/// stays within the run from the merge to the pit body; a longer one overshoots it.
const LONG_EDGE_TAPER_M: f64 = 150.0;
/// Flare and taper into the pit area, metres: far past the old slider's 200 m top.
const LONG_BLEND_TAPER_M: f64 = 400.0;

#[test]
fn long_tapers_at_the_pit_entry_and_exit_have_no_ground_gaps() {
    // A road that hugs the edge for 150 m, opens out over 400 m and eases into the pit
    // area over 400 m. Its seam runs along the track's own edge, which used to panic
    // the land's triangulation.
    exports_clean(
        |e| {
            for end in ["entry", "exit"] {
                for (field, value) in [
                    ("flareM", LONG_BLEND_TAPER_M),
                    ("areaTaperM", LONG_BLEND_TAPER_M),
                ] {
                    e.set_pit_setting(&format!("/{end}/{field}"), serde_json::json!(value), 0)
                        .unwrap();
                }
            }
            e.set_pit_setting("/entry/taperM", serde_json::json!(LONG_EDGE_TAPER_M), 0)
                .unwrap();
        },
        &PIT_EXPORT_WARNINGS,
    );
}

/// Edge tapers past the run from the merge to the pit body, metres (T-240, T-243): the
/// run on Cholla Ridge is about 300 m, so these used to overshoot the body.
const OVERSHOOT_TAPERS_M: [f64; 2] = [400.0, 500.0];

#[test]
fn an_entry_taper_longer_than_the_run_is_held_to_it_and_leaves_no_gaps() {
    // Gaps of up to 0.3 m where the lane doubled back past the body.
    for taper in OVERSHOOT_TAPERS_M {
        for saved in [CHOLLA, CHOLLA_FLAT] {
            exports_clean_from(
                saved,
                |e| {
                    e.set_pit_setting("/entry/taperM", serde_json::json!(taper), 0)
                        .unwrap();
                },
                &PIT_EXPORT_WARNINGS,
            );
        }
    }
}
