//! Tests for the land's hold and falloff beside a surface fitted to the terrain (T-228).
use super::tests::{small, square_hole};
use super::*;
use crate::terrain::SeamShape;

/// The land's vertices on the west side of the square hole (x from `lo` to `hi`, beside
/// its middle), apart from those on its seam.
fn west(mesh: &GroundMesh, lo: f64, hi: f64) -> Vec<GroundVertex> {
    let ring = |v: &&GroundVertex| (v.x > lo && v.x < hi) && (8.0..32.0).contains(&v.y);
    mesh.vertices.iter().filter(ring).copied().collect()
}

/// A hill 6 m high round the square hole, with the road 2 m up inside it.
fn hill() -> Landform<'static> {
    static POINTS: std::sync::OnceLock<Vec<crate::ground::TerrainPoint>> =
        std::sync::OnceLock::new();
    let points = POINTS.get_or_init(|| {
        vec![crate::ground::TerrainPoint {
            id: "t1".to_owned(),
            x: 20.0,
            z: -20.0,
            height_m: 6.0,
            radius_m: 120.0,
        }]
    });
    Landform::new(points)
}

#[test]
fn the_land_holds_the_edge_height_then_slopes_to_the_ground() {
    let shape = SeamShape {
        hold_m: 8.0,
        falloff_m: 12.0,
    };
    let lookup = |_: PlanPoint| Some((shape, 0.0));
    let wide = LandSpec {
        margin_m: 40.0,
        ..small()
    };
    let mesh = build_land_shaped(&square_hole(2.0), &hill(), &wide, Some(&lookup)).unwrap();
    // Inside the hold: the edge's own height.
    let held = west(&mesh, -7.9, -0.1);
    assert!(!held.is_empty());
    assert!(held.iter().all(|v| (v.height_m - 2.0).abs() < 1e-6));
    // Past the falloff: the natural ground.
    let far = west(&mesh, -39.0, -20.1);
    assert!(!far.is_empty());
    assert!(
        far.iter()
            .all(|v| (v.height_m - hill().height_at(v.plan())).abs() < 1e-6)
    );
    // Between, the land lies between the two and never overhangs the road: it is at least
    // the edge's height and no higher than the natural ground (the hill is above the road).
    let slope = west(&mesh, -20.0, -8.1);
    assert!(slope.iter().all(|v| {
        let natural = hill().height_at(v.plan());
        v.height_m >= 2.0 - 1e-9 && v.height_m <= natural + 1e-9
    }));
}

#[test]
fn a_zero_hold_and_falloff_make_a_cliff_at_the_edge() {
    let lookup = |_: PlanPoint| {
        Some((
            SeamShape {
                hold_m: 0.0,
                falloff_m: 0.0,
            },
            0.0,
        ))
    };
    let mesh = build_land_shaped(&square_hole(2.0), &hill(), &small(), Some(&lookup)).unwrap();
    // Every grid point beside the road is already the natural ground.
    let beside = west(&mesh, -12.0, -0.1);
    assert!(!beside.is_empty());
    assert!(
        beside
            .iter()
            .filter(|v| v.x < -0.1)
            .all(|v| (v.height_m - hill().height_at(v.plan())).abs() < 1e-6)
    );
}

#[test]
fn a_wider_hold_keeps_more_land_at_the_edge_height() {
    let height_at_12 = |hold_m| {
        let lookup = move |_: PlanPoint| {
            Some((
                SeamShape {
                    hold_m,
                    falloff_m: 4.0,
                },
                0.0,
            ))
        };
        let mesh = build_land_shaped(&square_hole(2.0), &hill(), &small(), Some(&lookup)).unwrap();
        let ring = west(&mesh, -12.5, -11.5);
        ring.iter().map(|v| v.height_m).sum::<f64>() / ring.len() as f64
    };
    assert!(height_at_12(16.0) < height_at_12(4.0));
}

#[test]
fn without_a_lookup_build_land_shaped_is_build_land() {
    let plain = build_land(&square_hole(2.0), &hill(), &small()).unwrap();
    let shaped = build_land_shaped(&square_hole(2.0), &hill(), &small(), None).unwrap();
    assert_eq!(plain, shaped);
}
