//! Golden test for single grid slots and pit boxes moved by hand (T-090): the fixture
//! exports and validates. Kept apart from `golden.rs`, which is at the file-size limit.

use stb_core::editor::{Editor, open_file};
use stb_core::export::{ExportSpec, write_files};
use stb_validate::{TrackFolder, Validator};

/// Small textures keep the export fast.
const TEXTURE_SIDE: u32 = 16;

#[test]
fn single_slots_and_boxes_moved_by_hand_export_and_validate() {
    // T-090: the designed grid with two slots and two boxes moved: every spawn still
    // stands on the land, and the moved ones are where the design put them.
    let fixture = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/grid-nudge-circuit.stbtrack"
    );
    let doc = open_file(&std::fs::read_to_string(fixture).unwrap()).unwrap();
    assert!((doc.grid().shape.slot_nudges[0].along_m - 3.0).abs() < 1e-9);
    let mut editor = Editor::default();
    editor.open(doc, 0).unwrap();
    let mut spec = ExportSpec::new("grid_nudge_circuit");
    spec.texture_side = TEXTURE_SIDE;
    let built = editor.build_export(&spec).unwrap();
    assert_eq!((built.markers.grid_slots, built.markers.pit_boxes), (9, 6));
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
