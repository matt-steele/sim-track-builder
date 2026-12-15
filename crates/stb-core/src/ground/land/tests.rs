//! Unit tests for the parent module.
use super::*;
use crate::ground::TerrainPoint;

/// A ground vertex at plan (`x`, `y`) with `height_m`.
fn v(x: f64, y: f64, height_m: f64) -> GroundVertex {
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
fn square_hole(height_m: f64) -> LandSources {
    let ring = square(0.0, 40.0, 2.0, height_m);
    let mut seam = ring.clone();
    seam.push(ring[0]);
    LandSources {
        seams: vec![seam],
        holes: vec![vec![ring.iter().map(GroundVertex::plan).collect()]],
    }
}

/// A small spec: 20 m margin, 4 m grid, 2 m shoulder, 8 m blend.
fn small() -> LandSpec {
    LandSpec {
        margin_m: 20.0,
        spacing_m: 4.0,
        shoulder_m: 2.0,
        blend_m: 8.0,
        // Not wider than the blend, so the small land never widens it.
        max_blend_m: 8.0,
        max_slope: LAND_MAX_SLOPE,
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
            holes: vec![]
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

/// The land's height at plan `(x, y)`, which must be a vertex of `mesh`.
fn height_at(mesh: &GroundMesh, x: f64, y: f64) -> f64 {
    mesh.vertices
        .iter()
        .find(|m| m.plan() == (x, y))
        .unwrap_or_else(|| panic!("no vertex at {x},{y}"))
        .height_m
}

#[test]
fn land_beside_a_high_road_falls_away_gently() {
    // A road square 30 m up over flat ground: the steepest step between neighbouring
    // grid points stays near the limit, where the narrow blend would be a cliff.
    let wide = LandSpec {
        max_blend_m: 60.0,
        ..small()
    };
    let steepest = |spec: &LandSpec| {
        let mesh = build_land(&square_hole(30.0), &Landform::new(&[]), spec).unwrap();
        mesh.triangles
            .iter()
            .flat_map(|t| [[t[0], t[1]], [t[1], t[2]], [t[2], t[0]]])
            .filter(|[a, b]| !(mesh.fixed[*a] && mesh.fixed[*b]))
            .map(|[a, b]| {
                let (p, q) = (mesh.vertices[a], mesh.vertices[b]);
                (p.height_m - q.height_m).abs() / (p.x - q.x).hypot(p.y - q.y)
            })
            .fold(0.0_f64, f64::max)
    };
    let narrow = steepest(&small());
    let gentle = steepest(&wide);
    assert!(narrow > 1.0, "narrow {narrow}");
    assert!(gentle < 0.9, "gentle {gentle}");
}

#[test]
fn land_between_two_roads_at_different_heights_has_no_step() {
    // Two straight roads 60 m apart, 4 m and 20 m up: along the line between them the
    // grid's heights rise steadily (no jump where the nearest road changes).
    let sources = LandSources {
        seams: vec![
            (0..=40).map(|k| v(f64::from(k) * 5.0, 0.0, 4.0)).collect(),
            (0..=40)
                .map(|k| v(f64::from(k) * 5.0, 60.0, 20.0))
                .collect(),
        ],
        holes: vec![],
    };
    let spec = LandSpec {
        max_blend_m: 60.0,
        ..small()
    };
    let mesh = build_land(&sources, &Landform::new(&[]), &spec).unwrap();
    let mut column: Vec<(f64, f64)> = mesh
        .vertices
        .iter()
        .filter(|m| (m.x - 100.0).abs() <= 2.1)
        .map(|m| (m.y, m.height_m))
        .filter(|(y, _)| (0.0..=60.0).contains(y))
        .collect();
    column.sort_by(|a, b| a.0.total_cmp(&b.0));
    column.dedup_by(|a, b| a.0 == b.0);
    assert!(column.len() > 10);
    for pair in column.windows(2) {
        // No jump: the grade between neighbours stays near the embankment limit.
        let grade = (pair[1].1 - pair[0].1).abs() / (pair[1].0 - pair[0].0);
        assert!(grade < 0.8, "step at {pair:?}");
    }
    assert!(height_at(&mesh, 100.0, 0.0) == 4.0 && height_at(&mesh, 100.0, 60.0) == 20.0);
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
