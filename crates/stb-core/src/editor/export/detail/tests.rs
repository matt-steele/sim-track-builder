//! Tests for [`super::ExportDetail`].

use super::super::tests::stadium_editor;
use crate::export::ExportSpec;

#[test]
fn a_detailed_export_returns_the_road_it_was_built_from() {
    // Step 1: build the stadium with its detail.
    let editor = stadium_editor();
    let (built, detail) = editor
        .build_export_detailed(&ExportSpec::new("detail_check"))
        .expect("builds");
    // Step 2: the detail's road is the exported lap, and its scene is the built one.
    assert!((detail.road.length() - built.length_m).abs() < 1e-9);
    assert_eq!(detail.spec.scene.grid_slots, built.markers.grid_slots);
}

#[test]
fn the_plain_export_matches_the_detailed_one() {
    // Both entry points run the same sequence, so their folders are identical.
    let editor = stadium_editor();
    let spec = ExportSpec::new("same_files");
    let plain = editor.build_export(&spec).expect("builds");
    let (detailed, _) = editor.build_export_detailed(&spec).expect("builds");
    assert_eq!(plain.files, detailed.files);
}

#[test]
fn a_detailed_export_returns_the_racing_line_it_was_built_with() {
    // The AI line is the same lap as the road, within the line's own offsets.
    let editor = stadium_editor();
    let (built, detail) = editor
        .build_export_detailed(&ExportSpec::new("line_check"))
        .expect("builds");
    assert!(detail.ai_line.length() > 0.9 * built.length_m);
}
