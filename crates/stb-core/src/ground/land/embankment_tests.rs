//! Tests for the land beside roads far above the natural ground (T-127).
use super::tests::{small, square_hole, v};
use super::*;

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
        decks: vec![],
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
fn the_land_spec_converts_to_its_blend() {
    let spec = LandSpec::default();
    assert_eq!(
        spec.blend(),
        BlendSpec {
            shoulder_m: LAND_SHOULDER_M,
            blend_m: LAND_BLEND_M,
            max_blend_m: LAND_MAX_BLEND_M,
            max_slope: LAND_MAX_SLOPE,
            gap_fill_m: LAND_GAP_FILL_M,
        }
    );
}

#[test]
fn a_blend_wider_than_the_limit_is_refused() {
    let huge = LandSpec {
        max_blend_m: 1e6,
        ..LandSpec::default()
    };
    assert_eq!(huge.check(), Err(LandError::BadSpec));
}
