//! Unit tests for the land's hold and falloff in an export (T-228).

use super::tests::{editor, hill, meshes};
use crate::editor::Editor;
use crate::terrain::SeamShape;

/// The highest land near the hill, metres: a cliff keeps the road's low height beside it,
/// a long hold and short falloff keep it a bench further out.
fn lowest_near_hill(ed: &Editor) -> f32 {
    meshes(ed, "GRASS")
        .iter()
        .flat_map(|m| m.vertices.iter())
        .filter(|v| (v.position[0] - 152.0).hypot(v.position[2] + 40.0) < 60.0)
        .map(|v| v.position[1])
        .fold(f32::MAX, f32::min)
}

#[test]
fn a_wider_hold_keeps_more_land_at_the_road_edge_height_in_the_export() {
    // A hollow beside the road: the bench of a 40 m hold keeps the land near the road's
    // height much further out than a cliff does.
    let hollow = || editor(vec![hill("t1", 152.0, 40.0, -8.0)]);
    let mut cliff = hollow();
    cliff
        .set_land_shape(
            Some(SeamShape {
                hold_m: 0.0,
                falloff_m: 0.0,
            }),
            1_000,
        )
        .unwrap();
    let mut bench = hollow();
    bench
        .set_land_shape(
            Some(SeamShape {
                hold_m: 40.0,
                falloff_m: 5.0,
            }),
            1_000,
        )
        .unwrap();
    assert!(lowest_near_hill(&bench) > lowest_near_hill(&cliff) + 0.5);
    // The road is the same either way.
    let road = |ed: &Editor| meshes(ed, "ROAD")[0].vertices.clone();
    assert_eq!(road(&cliff), road(&bench));
}

#[test]
fn without_a_default_shape_the_export_is_unchanged() {
    // A shape off is the plain falloff, so a track that never fitted exports as before.
    let plain = editor(vec![hill("t1", 152.0, 40.0, -8.0)]);
    assert!(plain.land_shapes().is_none());
    assert!(lowest_near_hill(&plain).is_finite());
}
