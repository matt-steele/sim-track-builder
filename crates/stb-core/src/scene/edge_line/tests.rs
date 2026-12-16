//! Unit tests for the white edge line.

use super::*;
use crate::track::Centreline;

/// A straight 40 m road of 10 m width in rows 10 m apart, along +x.
fn straight(rows: usize) -> Centreline {
    let frames = (0..rows)
        .map(|i| {
            Frame::flat(
                Vec3::new(10.0 * i as f64, 0.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                10.0 * i as f64,
                5.0,
                5.0,
            )
        })
        .collect();
    Centreline::new(frames, 10.0 * rows as f64).unwrap()
}

/// The smallest and largest z of `quad`'s corners.
fn z_range(quad: &PaintQuad) -> (f64, f64) {
    let zs = quad.map(|c| c.z);
    (
        zs.iter().copied().fold(f64::INFINITY, f64::min),
        zs.iter().copied().fold(f64::NEG_INFINITY, f64::max),
    )
}

#[test]
fn each_pair_of_rows_gets_a_quad_on_both_edges() {
    let quads = edge_line_quads(&straight(4));
    // A closed lap joins the last row to the first: four pairs, two sides.
    assert_eq!(quads.len(), 8);
}

#[test]
fn an_edge_line_is_five_inches_wide_and_inside_the_road_edge() {
    for quad in edge_line_quads(&straight(4)) {
        let (low, high) = z_range(&quad);
        assert!((high - low - EDGE_LINE_WIDTH_M).abs() < 1e-9);
        // The road is 10 m wide, so its edge is 5 m from the centre.
        assert!(high.abs() <= 5.0 + 1e-9 && low.abs() <= 5.0 + 1e-9);
        assert!(high.abs().max(low.abs()) > 5.0 - 1e-9);
        // It lies just above the surface.
        assert!(quad.iter().all(|c| (c.y - PAINT_LIFT_M).abs() < 1e-9));
    }
}

#[test]
fn the_edge_line_is_on_the_spec_only_when_asked() {
    let line = straight(4);
    let mut spec = SceneSpec::new("t");
    assert!(scene_paint(&line, &spec).is_empty());
    spec.edge_lines = true;
    assert_eq!(scene_paint(&line, &spec).white.len(), 8);
    assert!(scene_paint(&line, &spec).yellow.is_empty());
}

#[test]
fn frames_give_the_same_quads_as_the_lap_and_an_open_road_is_not_joined() {
    let line = straight(4);
    assert_eq!(
        edge_line_quads_along(line.frames(), false),
        edge_line_quads(&line)
    );
    // Open: three gaps between four rows, two sides, and no quad back to the start.
    assert_eq!(edge_line_quads_along(line.frames(), true).len(), 6);
    assert!(edge_line_quads_along(&[], true).is_empty());
    assert!(edge_line_quads_along(&[], false).is_empty());
}
