//! Unit tests for the parent module.
use super::*;
use crate::terrain_fields::{OverlayKind, SolarSpec};

#[test]
fn natural_ground_covers_the_road_and_its_margin() {
    let editor = Editor::default();
    let ground = editor
        .document()
        .natural_ground(editor.layout(), FIELD_SPACING_M)
        .unwrap();
    let spec = ground.spec();
    assert_eq!(spec.spacing_m, FIELD_SPACING_M);
    // Every road sample (plan y is world -z) sits at least a margin inside the grid.
    for s in &editor.layout().samples {
        let (gc, gr) = spec.to_grid(s.pose.x, -s.pose.y);
        assert!(gc * spec.spacing_m >= FIELD_MARGIN_M - 1e-6);
        assert!(gr * spec.spacing_m >= FIELD_MARGIN_M - 1e-6);
        assert!(gc <= (spec.cols - 1) as f64 && gr <= (spec.rows - 1) as f64);
    }
}

#[test]
fn natural_ground_follows_a_terrain_point() {
    let mut editor = Editor::default();
    let start = editor.layout().samples[0].pose;
    // A 20 m hill beside the road start.
    editor
        .add_terrain_point((start.x + 30.0, start.y), 20.0, 40.0, 0)
        .unwrap();
    let ground = editor
        .document()
        .natural_ground(editor.layout(), FIELD_SPACING_M)
        .unwrap();
    assert!(ground.height_range().1 > 15.0);
}

#[test]
fn terrain_fields_hold_the_hill() {
    let mut editor = Editor::default();
    let start = editor.layout().samples[0].pose;
    editor
        .add_terrain_point((start.x + 30.0, start.y), 20.0, 40.0, 0)
        .unwrap();
    let fields = editor.terrain_fields(&SolarSpec::DEFAULT).unwrap();
    // A hill has slopes steeper than flat ground.
    assert!(fields.slope.range().unwrap().1 > 5.0);
    assert_eq!(fields.slope.spec(), fields.twi.spec());
}

#[test]
fn the_overlay_leaves_out_the_road_and_keeps_the_rest() {
    let editor = Editor::default();
    let sun = SolarSpec::DEFAULT;
    let mesh = editor
        .terrain_field_overlay(OverlayKind::Wetness, &sun)
        .unwrap();
    let ground = editor
        .document()
        .natural_ground(editor.layout(), FIELD_SPACING_M)
        .unwrap();
    let cells = (ground.spec().cols - 1) * (ground.spec().rows - 1);
    // Some cells are dropped by the road's corridor, but most of the margin is kept.
    assert!(!mesh.indices.is_empty());
    assert!(mesh.indices.len() < cells * 6);
    assert_eq!(mesh.positions.len(), mesh.colours.len());
}

#[test]
fn the_sun_overlay_colours_differ_from_the_wetness_overlay() {
    let editor = Editor::default();
    let sun = SolarSpec::DEFAULT;
    let wet = editor
        .terrain_field_overlay(OverlayKind::Wetness, &sun)
        .unwrap();
    let lit = editor
        .terrain_field_overlay(OverlayKind::Sun, &sun)
        .unwrap();
    assert_ne!(wet.colours, lit.colours);
}
