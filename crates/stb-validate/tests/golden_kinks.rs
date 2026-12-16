//! Golden test for a grid laid over a kinked start straight (T-156): Laguna Seca's front
//! straight is three straights joined by 8 and 10 degree kinks, and its save asks for 24
//! slots. Before T-156 only 7 fitted on the one straight element chosen.

use stb_core::editor::{Editor, open_file};
use stb_core::export::{ExportSpec, write_files};
use stb_validate::{TrackFolder, Validator};

/// Small textures keep the export fast.
const TEXTURE_SIDE: u32 = 16;
/// The grid slots the Laguna save asks for.
const LAGUNA_SLOTS: usize = 24;

#[test]
fn the_full_grid_fits_over_lagunas_kinked_front_straight_and_validates() {
    let fixture = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/laguna-seca-circuit.stbtrack"
    );
    let doc = open_file(&std::fs::read_to_string(fixture).unwrap()).unwrap();
    assert_eq!(doc.wanted_markers().grid_slots, LAGUNA_SLOTS);
    let mut editor = Editor::default();
    editor.open(doc, 0).unwrap();
    // The chosen straight's run takes in the kinks on either side of it.
    assert!(editor.document().start_run().unwrap().count > 1);
    let mut spec = ExportSpec::new("laguna_kinks");
    spec.texture_side = TEXTURE_SIDE;
    let built = editor.build_export(&spec).unwrap();
    assert_eq!(built.markers.grid_slots, LAGUNA_SLOTS);
    let dir = tempfile::tempdir().unwrap();
    let folder = write_files(dir.path(), &built.files).unwrap();
    let text = Validator::builtin()
        .run(&TrackFolder::open(&folder).unwrap())
        .to_text();
    for check in ["spawn-height", "markers", "ground-gaps"] {
        assert!(text.contains(&format!("[PASS] {check}")), "{text}");
    }
    assert!(!text.contains("error:"), "{text}");
}
