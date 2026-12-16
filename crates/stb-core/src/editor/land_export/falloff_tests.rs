//! Unit tests for the land's falloff settings in an export.

use super::tests::{editor, hill, meshes};
use crate::editor::Editor;
use crate::ground::LandBlend;

#[test]
fn the_tracks_falloff_settings_shape_the_land() {
    // A hollow beside the road: a wider falloff holds the land near road height further out.
    let hollow = || editor(vec![hill("t1", 152.0, 40.0, -8.0)]);
    let sharp = hollow();
    let mut wide = hollow();
    let blend = LandBlend {
        width_m: 60.0,
        ..LandBlend::default()
    };
    wide.set_land_blend(blend, 1_000).unwrap();
    // Only the ground near the hollow counts, not the falling edge (T-217).
    let lowest = |ed: &Editor| {
        meshes(ed, "GRASS")
            .iter()
            .flat_map(|m| m.vertices.iter())
            .filter(|v| (v.position[0] - 152.0).hypot(v.position[2] + 40.0) < 100.0)
            .map(|v| v.position[1])
            .fold(f32::MAX, f32::min)
    };
    assert!(lowest(&wide) > lowest(&sharp) + 0.5);
    let road = |ed: &Editor| meshes(ed, "ROAD")[0].vertices.clone();
    assert_eq!(road(&sharp), road(&wide));
}
