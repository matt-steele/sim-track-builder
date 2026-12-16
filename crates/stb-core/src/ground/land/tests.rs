//! Unit tests for the parent module.
use super::*;
use crate::ground::TerrainPoint;
use spade::InsertionError;

/// A ground vertex at plan (`x`, `y`) with `height_m`.
pub(super) fn v(x: f64, y: f64, height_m: f64) -> GroundVertex {
    GroundVertex { x, y, height_m }
}

/// A square ring of seam vertices `step` metres apart round (`lo`..`hi`) squared, at `height_m`.
fn square(lo: f64, hi: f64, step: f64, height_m: f64) -> Vec<GroundVertex> {
    let n = ((hi - lo) / step) as usize;
    let side = |k: usize| lo + k as f64 * step;
    let mut ring: Vec<GroundVertex> = (0..n).map(|k| v(side(k), lo, height_m)).collect();
    ring.extend((0..n).map(|k| v(hi, side(k), height_m)));
    ring.extend((0..n).map(|k| v(hi - k as f64 * step, hi, height_m)));
    ring.extend((0..n).map(|k| v(lo, hi - k as f64 * step, height_m)));
    ring
}

/// Sources for a square "road" hole from 0 to 40 m at `height_m`, its edge a closed seam.
pub(super) fn square_hole(height_m: f64) -> LandSources {
    let ring = square(0.0, 40.0, 2.0, height_m);
    let mut seam = ring.clone();
    seam.push(ring[0]);
    LandSources {
        seams: vec![seam],
        holes: vec![vec![ring.iter().map(GroundVertex::plan).collect()]],
        decks: vec![],
    }
}

/// A small spec: 20 m margin, 4 m grid, 2 m shoulder, 8 m blend.
pub(super) fn small() -> LandSpec {
    LandSpec {
        margin_m: 20.0,
        spacing_m: 4.0,
        shoulder_m: 2.0,
        blend_m: 8.0,
        // Not wider than the blend, so the small land never widens it.
        max_blend_m: 8.0,
        max_slope: LAND_MAX_SLOPE,
        // Off, so the small rings' land keeps each seam's own blend.
        gap_fill_m: 0.0,
        // No skirt, so the small land's heights are only the seams' and the natural ground.
        skirt_m: 0.0,
        skirt_drop_m: 0.0,
    }
}

#[test]
fn errors_name_their_problem() {
    let texts = [
        LandError::BadSpec,
        LandError::NoSeams,
        LandError::TooLarge,
        LandError::Triangulation(InsertionError::NAN),
    ]
    .map(|e| e.to_string());
    assert!(texts[0].contains("spacing"));
    assert!(texts[1].contains("road"));
    assert!(texts[2].contains("4000000"));
    assert!(texts[3].contains("NAN"));
}

#[test]
fn spec_check_wants_positive_sizes() {
    assert_eq!(LandSpec::default().check(), Ok(()));
    assert_eq!(LandSpec::default().margin_m, LAND_MARGIN_M);
    for bad in [
        LandSpec {
            spacing_m: 0.0,
            ..small()
        },
        LandSpec {
            margin_m: f64::NAN,
            ..small()
        },
        LandSpec {
            blend_m: -1.0,
            ..small()
        },
        LandSpec {
            shoulder_m: -1.0,
            ..small()
        },
        LandSpec {
            max_slope: f64::NAN,
            ..small()
        },
        LandSpec {
            max_blend_m: f64::INFINITY,
            ..small()
        },
    ] {
        assert_eq!(bad.check(), Err(LandError::BadSpec));
    }
    assert_eq!(
        LandSpec {
            shoulder_m: 0.0,
            ..small()
        }
        .check(),
        Ok(())
    );
}

#[test]
fn seam_nodes_share_positions_and_the_later_height_wins() {
    // Two chains meeting at (10, 0): one vertex, with the second chain's height.
    let seams = vec![
        vec![v(0.0, 0.0, 1.0), v(10.0, 0.0, 1.0)],
        vec![v(10.0, 0.0, 5.0), v(10.0, 10.0, 5.0), v(10.0, 10.0, 5.0)],
    ];
    let (nodes, segments) = seam_nodes(&seams);
    assert_eq!(nodes.len(), 3);
    assert_eq!(nodes[1].height_m, 5.0);
    assert!(nodes.iter().all(|n| n.seam));
    // The repeated last vertex makes no zero-length segment.
    assert_eq!(segments, vec![[0, 1], [1, 2]]);
    assert_eq!(
        segments_of(&LandSources {
            seams,
            holes: vec![],
            decks: vec![],
        })
        .len(),
        3
    );
}

#[test]
fn the_land_rings_the_hole_and_keeps_its_seam_vertices() {
    let sources = square_hole(3.0);
    let mesh = build_land(&sources, &Landform::new(&[]), &small()).unwrap();
    // Every seam vertex is in the mesh at its own height, marked fixed.
    for s in &sources.seams[0] {
        let i = mesh
            .vertices
            .iter()
            .position(|m| m.plan() == s.plan())
            .unwrap();
        assert_eq!(mesh.vertices[i].height_m, 3.0);
        assert!(mesh.fixed[i]);
    }
    // No triangle lies in the hole, and every one is grass.
    let holes = HoleIndex::new(&sources.holes, 4.0);
    for t in &mesh.triangles {
        let c = t.iter().fold((0.0, 0.0), |a, &i| {
            (
                a.0 + mesh.vertices[i].x / 3.0,
                a.1 + mesh.vertices[i].y / 3.0,
            )
        });
        assert!(!holes.contains(c), "{c:?}");
    }
    assert!(mesh.surfaces.iter().all(|&s| s == SurfaceKind::Grass));
    // The land reaches the margin (odd rows half a spacing further east) and is
    // level beyond the blend.
    let xs = mesh.vertices.iter().map(|m| m.x);
    assert_eq!(xs.clone().fold(f64::MAX, f64::min), -20.0);
    assert_eq!(xs.fold(f64::MIN, f64::max), 62.0);
    let corner = mesh
        .vertices
        .iter()
        .find(|m| m.plan() == (-20.0, -16.0))
        .unwrap();
    assert_eq!(corner.height_m, 0.0);
    // Just off the seam the land holds its height (the shoulder).
    let near = mesh
        .vertices
        .iter()
        .find(|m| m.plan() == (-4.0, 16.0))
        .unwrap();
    assert!(
        near.height_m > 0.0 && near.height_m < 3.0,
        "{}",
        near.height_m
    );
}

#[test]
fn terrain_points_raise_the_land_away_from_the_seams() {
    // A hill 40 m west of the hole's edge stands at full height at its top (on an
    // even, unshifted grid row).
    let hill = [TerrainPoint {
        id: "t1".to_owned(),
        x: -40.0,
        z: -24.0,
        height_m: 6.0,
        radius_m: 20.0,
    }];
    let spec = LandSpec {
        margin_m: 60.0,
        ..small()
    };
    let mesh = build_land(&square_hole(0.0), &Landform::new(&hill), &spec).unwrap();
    let top = mesh
        .vertices
        .iter()
        .find(|m| m.plan() == (-40.0, 24.0))
        .unwrap();
    assert_eq!(top.height_m, 6.0);
}

#[test]
fn where_seams_cross_the_later_one_sets_the_height() {
    // A level seam at 1 m crossed by a later one rising 0 to 10 m: the crossing
    // takes the later seam's height there (5 m).
    let sources = LandSources {
        seams: vec![
            vec![v(0.0, 10.0, 1.0), v(20.0, 10.0, 1.0)],
            vec![v(10.0, 0.0, 0.0), v(10.0, 20.0, 10.0)],
        ],
        holes: vec![],
        decks: vec![],
    };
    let spec = LandSpec {
        spacing_m: 3.0,
        ..small()
    };
    let mesh = build_land(&sources, &Landform::new(&[]), &spec).unwrap();
    let crossing = mesh
        .vertices
        .iter()
        .find(|m| m.plan() == (10.0, 10.0))
        .unwrap();
    assert!((crossing.height_m - 5.0).abs() < 1e-9);
    assert_eq!(
        height_along(
            Node {
                position: Point2::new(0.0, 0.0),
                height_m: 0.0,
                seam: true
            },
            Node {
                position: Point2::new(4.0, 0.0),
                height_m: 4.0,
                seam: true
            },
            Point2::new(9.0, 3.0),
        ),
        4.0
    );
}

#[test]
fn bad_inputs_are_refused() {
    let land = Landform::new(&[]);
    let bad = LandSpec {
        spacing_m: 0.0,
        ..small()
    };
    assert_eq!(
        build_land(&square_hole(0.0), &land, &bad),
        Err(LandError::BadSpec)
    );
    assert_eq!(
        build_land(&LandSources::default(), &land, &small()),
        Err(LandError::NoSeams)
    );
    let tiny = LandSpec {
        spacing_m: 0.01,
        ..small()
    };
    assert_eq!(
        build_land(&square_hole(0.0), &land, &tiny),
        Err(LandError::TooLarge)
    );
    let mut far = square_hole(0.0);
    far.seams[0][3].x = f64::NAN;
    assert!(matches!(
        build_land(&far, &land, &small()),
        Err(LandError::TooLarge | LandError::Triangulation(_))
    ));
    assert_eq!(grid_range(0.0, 10.0, &small()), (-5, 8));
}
