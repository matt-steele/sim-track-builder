//! Unit tests for the export's adaptive road spacing (T-025), kept apart from `tests.rs` for its size limit.

use super::tests::stadium_editor;
use crate::export::ExportSpec;
use crate::kn5::{NodeKind, read_kn5};
use crate::layout::EXPORT_STEP_M;
use crate::scene::ROAD_STRIPS;
use crate::track::DEFAULT_MAX_STEP_M;

/// The plan position of the centre of every road cross-section in the export, in
/// mesh order (the road meshes run along the lap, one row of vertices per frame).
fn road_centres() -> (Vec<[f32; 2]>, f64) {
    let built = stadium_editor()
        .build_export(&ExportSpec::new("stb_test"))
        .unwrap();
    let kn5 = read_kn5(built.files.get("stb_test.kn5").unwrap()).unwrap();
    let row = ROAD_STRIPS + 1;
    let mut centres: Vec<[f32; 2]> = Vec::new();
    for node in kn5.root.walk() {
        if let NodeKind::Mesh(mesh) = &node.kind
            && node.name.contains("ROAD")
        {
            let rows = mesh
                .vertices
                .chunks(row)
                .map(|r| r[ROAD_STRIPS / 2].position);
            // A new chunk repeats the last row of the one before; keep it once.
            for p in rows.map(|p| [p[0], p[2]]) {
                if centres.last() != Some(&p) {
                    centres.push(p);
                }
            }
        }
    }
    (centres, built.length_m)
}

/// Plan distance between two points, metres.
fn gap(a: [f32; 2], b: [f32; 2]) -> f64 {
    f64::from((a[0] - b[0]).hypot(a[1] - b[1]))
}

#[test]
fn the_exported_road_spaces_its_rows_by_shape() {
    // Rows are between the fine spacing and 2 m apart; the straights open right up,
    // and there are far fewer rows than a fixed fine spacing would give.
    let (centres, length) = road_centres();
    let gaps: Vec<f64> = centres.windows(2).map(|w| gap(w[0], w[1])).collect();
    let slack = 1e-3;
    assert!(
        gaps.iter()
            .all(|g| *g > EXPORT_STEP_M * 0.9 && *g <= DEFAULT_MAX_STEP_M + slack)
    );
    assert!(
        gaps.iter()
            .filter(|g| **g > DEFAULT_MAX_STEP_M - 0.1)
            .count()
            > 100
    );
    assert!(
        (centres.len() as f64) < length / EXPORT_STEP_M * 0.6,
        "{}",
        centres.len()
    );
}

#[test]
fn the_road_closes_across_the_start_line() {
    // The road's last row is its first again, so the lap closes on shared positions,
    // and the span into it is no longer than any other.
    let (centres, _) = road_centres();
    let last = centres.len() - 1;
    assert!(gap(centres[last], centres[0]) < 1e-4);
    assert!(gap(centres[last - 1], centres[last]) <= DEFAULT_MAX_STEP_M + 1e-3);
}
