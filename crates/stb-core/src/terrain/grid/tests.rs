//! Unit tests for the parent module.
use super::*;
use crate::math::UP;

/// Tolerance for interpolated heights (they pass through `f32`).
const EPS: f64 = 1e-5;

/// A 5 x 4 node grid at 2 m spacing, origin (10, 20).
fn spec() -> GridSpec {
    GridSpec {
        origin_x: 10.0,
        origin_z: 20.0,
        spacing_m: 2.0,
        cols: 5,
        rows: 4,
    }
}

/// A grid whose height is `x + 2z` minus a constant, so samples are easy to predict.
fn ramp() -> Heightfield {
    let mut hf = Heightfield::flat(spec(), 0.0).unwrap();
    for row in 0..4 {
        for col in 0..5 {
            let p = hf.node_position(col, row);
            hf.set_height(col, row, p.x + 2.0 * p.z - 50.0);
        }
    }
    hf
}

#[test]
fn around_covers_the_box_with_margin() {
    // A 100 x 50 box with 10 m margin at 4 m: 120 / 4 = 30 cells, 70 / 4 -> 18 cells.
    let g = GridSpec::around([0.0, 0.0], [100.0, 50.0], 10.0, 4.0).unwrap();
    assert_eq!((g.origin_x, g.origin_z), (-10.0, -10.0));
    assert_eq!((g.cols, g.rows), (31, 19));
    // The far corner is inside the grid.
    assert!(g.origin_x + (g.cols - 1) as f64 * g.spacing_m >= 110.0);
    assert!(g.origin_z + (g.rows - 1) as f64 * g.spacing_m >= 60.0);
    // A point box still gets one cell.
    let p = GridSpec::around([5.0, 5.0], [5.0, 5.0], 0.0, 1.0).unwrap();
    assert_eq!((p.cols, p.rows), (2, 2));
}

#[test]
fn around_refuses_bad_input() {
    // Bad spacing, non-finite corners, and a grid too large.
    assert_eq!(
        GridSpec::around([0.0; 2], [1.0; 2], 0.0, 0.0),
        Err(TerrainError::BadSpacing)
    );
    assert_eq!(
        GridSpec::around([f64::NAN, 0.0], [1.0; 2], 0.0, 1.0),
        Err(TerrainError::BadOrigin)
    );
    assert_eq!(
        GridSpec::around([0.0; 2], [1e6, 1.0], 0.0, 1.0),
        Err(TerrainError::BadSize)
    );
}

#[test]
fn validate_checks_each_field() {
    // Each bad field is reported.
    assert_eq!(spec().validate(), Ok(()));
    let bad = |f: &dyn Fn(&mut GridSpec)| {
        let mut s = spec();
        f(&mut s);
        s.validate()
    };
    assert_eq!(bad(&|s| s.spacing_m = -1.0), Err(TerrainError::BadSpacing));
    assert_eq!(
        bad(&|s| s.origin_z = f64::INFINITY),
        Err(TerrainError::BadOrigin)
    );
    assert_eq!(bad(&|s| s.cols = 1), Err(TerrainError::BadSize));
    assert_eq!(
        bad(&|s| s.rows = MAX_NODES_PER_SIDE + 1),
        Err(TerrainError::BadSize)
    );
}

#[test]
fn to_grid_maps_world_to_fractional_nodes() {
    // (13, 25) is 1.5 columns and 2.5 rows from the origin.
    assert_eq!(spec().to_grid(13.0, 25.0), (1.5, 2.5));
}

#[test]
fn flat_fills_and_refuses_bad_input() {
    // Every node starts at the given height.
    let hf = Heightfield::flat(spec(), 3.5).unwrap();
    assert_eq!(hf.spec(), &spec());
    assert_eq!(hf.heights().len(), 20);
    assert!(hf.heights().iter().all(|h| *h == 3.5));
    assert_eq!(hf.height_range(), (3.5, 3.5));
    // A bad spec or height is refused.
    let mut s = spec();
    s.cols = 0;
    assert_eq!(Heightfield::flat(s, 0.0), Err(TerrainError::BadSize));
    assert_eq!(
        Heightfield::flat(spec(), f64::NAN),
        Err(TerrainError::BadValue)
    );
}

#[test]
fn set_height_ignores_outside_nodes_and_bad_values() {
    // Inside: stored. Outside or NaN: ignored. Reads past the edge clamp.
    let mut hf = Heightfield::flat(spec(), 0.0).unwrap();
    hf.set_height(4, 3, 7.0);
    hf.set_height(5, 0, 9.0);
    hf.set_height(0, 4, 9.0);
    hf.set_height(0, 0, f64::NAN);
    assert_eq!(hf.height(4, 3), 7.0);
    assert_eq!(hf.height(99, 99), 7.0);
    assert_eq!(hf.height(0, 0), 0.0);
    assert_eq!(hf.height_range(), (0.0, 7.0));
}

#[test]
fn node_position_and_nearest_node_agree() {
    // Node (2, 1) is at (14, h, 22); points near it round to it; far points clamp.
    let hf = ramp();
    let p = hf.node_position(2, 1);
    assert_eq!((p.x, p.z), (14.0, 22.0));
    assert!((p.y - (14.0 + 44.0 - 50.0)).abs() < EPS);
    assert_eq!(hf.nearest_node(14.9, 21.2), (2, 1));
    assert_eq!(hf.nearest_node(-100.0, 500.0), (0, 3));
}

#[test]
fn sample_interpolates_a_plane_exactly_and_clamps_outside() {
    // Bilinear interpolation reproduces a plane anywhere inside the grid.
    let hf = ramp();
    for (x, z) in [(11.0, 21.0), (13.3, 24.7), (17.9, 25.9), (10.0, 20.0)] {
        assert!(
            (hf.sample(x, z) - (x + 2.0 * z - 50.0)).abs() < EPS,
            "at {x},{z}"
        );
    }
    // Off the grid the nearest edge point's height is used.
    assert!((hf.sample(0.0, 21.0) - hf.sample(10.0, 21.0)).abs() < EPS);
    assert!((hf.sample(30.0, 99.0) - hf.height(4, 3)).abs() < EPS);
}

#[test]
fn normal_and_tangent_follow_the_slope() {
    // Flat ground: straight up, tangent along +X.
    let flat = Heightfield::flat(spec(), 1.0).unwrap();
    assert_eq!(flat.normal(2, 2), UP);
    assert_eq!(flat.tangent(0, 0), Vec3::new(1.0, 0.0, 0.0));
    // The ramp rises 1 per metre in X and 2 in Z, at edges and in the middle.
    let hf = ramp();
    let want = Vec3::new(-1.0, 1.0, -2.0).normalized();
    for (c, r) in [(0, 0), (2, 1), (4, 3)] {
        let n = hf.normal(c, r);
        assert!((n - want).length() < EPS, "at {c},{r}: {n:?}");
        let t = hf.tangent(c, r);
        assert!(t.dot(n).abs() < EPS, "tangent lies in the surface");
    }
}
