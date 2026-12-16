//! Unit tests for the land's hold and falloff in an export (T-228).

use super::tests::{editor, hill, meshes};
use crate::editor::Editor;
use crate::surface::{LapRange, RoadSurface, Section, SurfaceEdit};
use crate::terrain::SeamShape;

use super::outward_slope;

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

/// A road whose left edge is 1 m above its right, so its banking is 2 m over its width.
struct Banked;

impl RoadSurface for Banked {
    /// Left edge 1 m up, right edge 1 m down.
    fn section(&self, _s: f64) -> Section {
        Section {
            left_m: 1.0,
            right_m: -1.0,
        }
    }

    /// Never changes along the lap.
    fn section_slope(&self, _s: f64) -> Section {
        Section::default()
    }

    /// Nothing to rebuild.
    fn dirty_range(&self, _edit: SurfaceEdit) -> LapRange {
        LapRange::Empty
    }
}

#[test]
fn the_export_slope_rises_outward_on_both_sides_of_a_banked_road() {
    let ed = editor(vec![]);
    let layout = ed.layout();
    let start = layout.samples[0];
    let (sin, cos) = start.pose.heading.sin_cos();
    // A point 2 m beyond the left edge, then one 2 m beyond the right.
    let reach = start.half_width + 2.0;
    let left = (start.pose.x - reach * sin, start.pose.y + reach * cos);
    let right = (start.pose.x + reach * sin, start.pose.y - reach * cos);
    let expected = 2.0 / (2.0 * start.half_width);
    // Banked up to the left: the land rises going out on the left, falls on the right.
    assert!((outward_slope(&Banked, layout, left) - expected).abs() < 1e-6);
    assert!((outward_slope(&Banked, layout, right) + expected).abs() < 1e-6);
    // A level road has no slope to carry.
    assert_eq!(
        outward_slope(&crate::surface::FlatSurface, layout, left),
        0.0
    );
}
