//! Unit tests for the parent module.
use super::*;
use stb_core::ground::{CurvePoint, LandBlend};
use stb_core::math::Vec3;
use stb_core::track::Frame;

/// Frames of a level road 200 m east, 10 m wide, every 10 m.
fn frames() -> Vec<Frame> {
    (0..=20)
        .map(|i| {
            let x = f64::from(i) * 10.0;
            Frame::flat(
                Vec3::new(x, 0.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                x,
                5.0,
                5.0,
            )
        })
        .collect()
}

/// A hill 6 m high and 40 m across at world (`x`, `z`).
fn hill(x: f64, z: f64) -> TerrainPoint {
    TerrainPoint {
        id: "t1".to_owned(),
        x,
        z,
        height_m: 6.0,
        radius_m: 40.0,
    }
}

#[test]
fn terrain_points_shape_the_natural_ground_away_from_the_road() {
    // A hill 120 m south of the road, on a grid node: full height at its top.
    let mut s = TerrainSession::default();
    s.set_road(&frames(), false).unwrap();
    let changed = s.set_land(&[hill(100.0, 120.0)], &[]);
    assert!(!changed.is_empty());
    let shown = s.shown.as_ref().unwrap();
    assert!((shown.sample(100.0, 120.0) - 6.0).abs() < 0.2);
    // The same points again change nothing.
    assert!(s.set_land(&[hill(100.0, 120.0)], &[]).is_empty());
    // Removing them flattens the ground again.
    assert!(!s.set_land(&[], &[]).is_empty());
    assert_eq!(s.shown.as_ref().unwrap().sample(100.0, 120.0), 0.0);
}

#[test]
fn terrain_curves_shape_the_natural_ground_too() {
    // A 6 m ridge running south from 80 m to 160 m off the road, crossing x = 100 m.
    let mut s = TerrainSession::default();
    s.set_road(&frames(), false).unwrap();
    let ridge = TerrainCurve {
        id: "c1".to_owned(),
        points: vec![
            CurvePoint {
                x: 100.0,
                z: 80.0,
                height_m: 6.0,
            },
            CurvePoint {
                x: 100.0,
                z: 160.0,
                height_m: 6.0,
            },
        ],
        top_width_m: 4.0,
        falloff_m: 30.0,
    };
    assert!(!s.set_land(&[], std::slice::from_ref(&ridge)).is_empty());
    assert!((s.shown.as_ref().unwrap().sample(100.0, 120.0) - 6.0).abs() < 0.2);
    // The same curve again changes nothing; taking it away flattens the ground.
    assert!(s.set_land(&[], std::slice::from_ref(&ridge)).is_empty());
    assert!(!s.set_land(&[], &[]).is_empty());
    assert_eq!(s.shown.as_ref().unwrap().sample(100.0, 120.0), 0.0);
}

#[test]
fn a_new_grid_starts_from_the_points() {
    // Points set before any road are applied when the grid is made.
    let mut s = TerrainSession::default();
    assert!(s.set_land(&[hill(100.0, 120.0)], &[]).is_empty());
    s.set_road(&frames(), false).unwrap();
    assert!((s.shown.as_ref().unwrap().sample(100.0, 120.0) - 6.0).abs() < 0.2);
}

#[test]
fn the_tracks_falloff_settings_refit_the_ground() {
    // Defaults change nothing; a wider falloff raises the ground beside a raised road.
    let mut s = TerrainSession::default();
    let raised: Vec<Frame> = frames()
        .into_iter()
        .map(|mut f| {
            f.position.y = 6.0;
            f
        })
        .collect();
    s.set_road(&raised, false).unwrap();
    assert!(s.set_land_blend(LandBlend::default()).is_empty());
    let at = |s: &TerrainSession| s.shown.as_ref().unwrap().sample(100.0, 24.0);
    let before = at(&s);
    let wide = LandBlend {
        width_m: 60.0,
        ..LandBlend::default()
    };
    assert!(!s.set_land_blend(wide).is_empty());
    assert!(at(&s) > before + 0.5, "{} vs {before}", at(&s));
    // The same settings again change nothing.
    assert!(s.set_land_blend(wide).is_empty());
}

#[test]
fn relief_rolls_the_natural_ground_and_can_be_turned_off() {
    // Relief changes the ground far from the road to the relief's own height there;
    // the same relief again changes nothing; turning it off flattens it again.
    let mut s = TerrainSession::default();
    s.set_road(&frames(), false).unwrap();
    let relief = stb_core::ground::Relief {
        height_m: 20.0,
        ..stb_core::ground::Relief::default()
    };
    assert!(!s.set_relief(Some(relief)).is_empty());
    // The grid node nearest 160 m south of the road, well past the falloff. Heights
    // are stored as f32, so they match to about a millimetre.
    let grid = s.natural.as_ref().unwrap();
    let (col, row) = grid.nearest_node(100.0, 160.0);
    let node = grid.node_position(col, row);
    let natural = grid.height(col, row);
    assert!((natural - relief.height_at((node.x, -node.z))).abs() < 1e-3);
    let shown = s.shown.as_ref().unwrap().height(col, row);
    assert!((shown - natural).abs() < 1e-6);
    assert!(s.set_relief(Some(relief)).is_empty());
    assert!(!s.set_relief(None).is_empty());
    assert_eq!(s.natural.as_ref().unwrap().height(col, row), 0.0);
}

#[test]
fn the_preview_fit_is_the_cores_with_a_deeper_sink() {
    // Only the sink differs from the core's defaults, and a new session starts with it.
    let spec = preview_conform();
    assert_eq!(spec.sink_m, PREVIEW_SINK_M);
    assert_eq!(spec.blend_m, ConformSpec::default().blend_m);
    assert_eq!(TerrainSession::default().conform, spec);
}

#[test]
fn imported_ground_lifts_the_natural_ground_and_can_be_removed() {
    // Real ground 7 m above the datum everywhere, away from the road; the same ground
    // again changes nothing; removing it flattens the ground again.
    use std::sync::Arc;
    let ground = stb_core::ground::ImportedGround {
        source: "level.tif".to_owned(),
        datum_m: 100.0,
        shift: (0.0, 0.0),
        grid: Arc::new(stb_core::ground::HeightGrid::from_heights(
            (-500.0, -500.0),
            50.0,
            (21, 21),
            &[107.0; 441],
        )),
    };
    let mut s = TerrainSession::default();
    s.set_road(&frames(), false).unwrap();
    assert!(!s.set_imported(Some(&ground)).is_empty());
    let grid = s.natural.as_ref().unwrap();
    let (col, row) = grid.nearest_node(100.0, 160.0);
    assert!((grid.height(col, row) - 7.0).abs() < 1e-3);
    assert!(s.set_imported(Some(&ground.clone())).is_empty());
    assert!(!s.set_imported(None).is_empty());
    assert_eq!(s.natural.as_ref().unwrap().height(col, row), 0.0);
}
