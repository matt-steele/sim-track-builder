//! Unit tests for the parent module.
use super::*;
use crate::ground::test_support::rectangle;

/// Twice the signed plan area of triangle `t` of `mesh`.
fn signed_area(mesh: &GroundMesh, t: [usize; 3]) -> f64 {
    let [a, b, c] = t.map(|i| mesh.vertices[i]);
    (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
}

/// A level height function.
fn level(_: f64, _: f64) -> f64 {
    0.0
}

/// The plan centroid of triangle `t` of `mesh`.
fn centre(mesh: &GroundMesh, t: [usize; 3]) -> PlanPoint {
    let [a, b, c] = t.map(|i| mesh.vertices[i]);
    ((a.x + b.x + c.x) / 3.0, (a.y + b.y + c.y) / 3.0)
}

#[test]
fn one_area_becomes_triangles_inside_it_with_its_edge_fixed() {
    let area = rectangle("a1", (0.0, 0.0, 20.0, 10.0), 0, SurfaceKind::Gravel, &level);
    let mesh = triangulate(std::slice::from_ref(&area), FILL_SPACING_M).unwrap();
    assert!(!mesh.triangles.is_empty());
    assert_eq!(mesh.triangles.len(), mesh.surfaces.len());
    assert!(mesh.surfaces.iter().all(|s| *s == SurfaceKind::Gravel));
    assert!(mesh.triangles.iter().all(|t| signed_area(&mesh, *t) > 0.0));
    // The total area is the rectangle's.
    let total: f64 = mesh
        .triangles
        .iter()
        .map(|t| signed_area(&mesh, *t) / 2.0)
        .sum();
    assert!((total - 200.0).abs() < 1e-6, "area {total}");
    // Every ring vertex is fixed; the 4 x 9 interior grid points are free.
    let fixed = mesh.fixed.iter().filter(|f| **f).count();
    assert_eq!(fixed, area.ring().len());
    assert_eq!(mesh.vertices.len() - fixed, 4 * 9);
}

#[test]
fn the_top_layer_wins_and_inner_edges_stay_free() {
    // An asphalt strip by the road inside a larger gravel trap.
    let gravel = rectangle("g", (0.0, 0.0, 40.0, 20.0), 0, SurfaceKind::Gravel, &level);
    let asphalt = rectangle("a", (0.0, 0.0, 40.0, 6.0), 1, SurfaceKind::Asphalt, &level);
    let mesh = triangulate(&[gravel.clone(), asphalt.clone()], FILL_SPACING_M).unwrap();
    for (t, s) in mesh.triangles.iter().zip(&mesh.surfaces) {
        let expected = if centre(&mesh, *t).1 < 6.0 {
            SurfaceKind::Asphalt
        } else {
            SurfaceKind::Gravel
        };
        assert_eq!(*s, expected);
    }
    // The strip's top edge (y = 6, inside the trap) is not fixed.
    let inner = mesh
        .vertices
        .iter()
        .zip(&mesh.fixed)
        .filter(|(v, _)| v.y == 6.0 && v.x > 0.0 && v.x < 40.0);
    assert!(inner.clone().count() > 0);
    assert!(inner.into_iter().all(|(_, f)| !f));
    // With the layers swapped, gravel covers everything.
    let (mut low, mut high) = (asphalt, gravel);
    (low.layer, high.layer) = (0, 1);
    let mesh = triangulate(&[low, high], FILL_SPACING_M).unwrap();
    assert!(mesh.surfaces.iter().all(|s| *s == SurfaceKind::Gravel));
}

#[test]
fn crossing_outlines_split_with_heights_and_separate_areas_both_build() {
    // A plus shape: where the outlines cross, new vertices take heights along the edge.
    let tilt = |x: f64, _: f64| x / 10.0;
    let wide = rectangle("w", (0.0, 4.0, 20.0, 8.0), 0, SurfaceKind::Grass, &tilt);
    let tall = rectangle("t", (8.5, 0.5, 12.5, 12.5), 0, SurfaceKind::Sand, &tilt);
    let mut far = rectangle(
        "f",
        (100.0, 0.0, 110.0, 5.0),
        0,
        SurfaceKind::Gravel,
        &level,
    );
    // A repeated vertex is skipped rather than made into an empty constraint.
    far.outer.insert(1, far.outer[1]);
    let mesh = triangulate(&[wide, tall, far], FILL_SPACING_M).unwrap();
    for (v, fixed) in mesh.vertices.iter().zip(&mesh.fixed) {
        if *fixed && v.x < 50.0 {
            assert!((v.height_m - v.x / 10.0).abs() < 1e-9, "{v:?}");
        }
    }
    assert!(mesh.vertices.iter().any(|v| v.x > 100.0));
    // The crossings at x = 8.5 on the wide area's edges are new vertices.
    assert!(
        mesh.vertices
            .iter()
            .any(|v| (v.x - 8.5).abs() < 1e-9 && (v.y - 4.0).abs() < 1e-9)
    );
}

#[test]
fn bad_coordinates_are_refused() {
    let mut area = rectangle("a", (0.0, 0.0, 4.0, 4.0), 0, SurfaceKind::Gravel, &level);
    area.outer[1].x = f64::NAN;
    let err = triangulate(&[area], FILL_SPACING_M).unwrap_err();
    assert!(err.to_string().contains("triangulated"));
}

#[test]
fn a_node_keeps_its_position_and_height() {
    let a = node((4.0, 2.0), Some(1.5));
    assert_eq!(a.position(), Point2::new(4.0, 2.0));
    assert_eq!(a.height, Some(1.5));
}

#[test]
fn the_finished_mesh_has_solved_heights() {
    // A tilted plane on the outline is carried straight across the inside.
    let plane = |x: f64, y: f64| 0.1 * x - 0.05 * y + 1.0;
    let area = rectangle("a", (0.0, 0.0, 30.0, 16.0), 0, SurfaceKind::Gravel, &plane);
    let mesh = ground_mesh(&[area]).unwrap();
    for v in &mesh.vertices {
        assert!((v.height_m - plane(v.x, v.y)).abs() < 1e-6, "{v:?}");
    }
}

#[test]
fn a_gravel_trap_round_a_hairpin_builds_level_on_a_level_road() {
    // The outside of the stadium's first hairpin, 20 to 25 m out.
    use crate::ground::{BoundaryPoint, RoadRef, RunoffArea, outline};
    use crate::layout::Station;
    use crate::pit::Side;
    use crate::pit::test_support::{ids, stadium};
    use crate::surface::FlatSurface;
    let at = |f: f64, offset_m: f64| BoundaryPoint {
        at: Station::new("e2", f),
        offset_m,
        height_offset_m: 0.0,
    };
    let area = RunoffArea {
        id: "a1".to_owned(),
        name: "Trap".to_owned(),
        surface: SurfaceKind::Gravel,
        layer: 0,
        road: RoadRef::Track,
        side: Side::Right,
        start: Station::new("e2", 0.05),
        end: Station::new("e2", 0.95),
        points: vec![at(0.25, 20.0), at(0.5, 25.0), at(0.75, 20.0)],
    };
    let shape = outline(&area, &ids(), &stadium(), &FlatSurface).unwrap();
    let mesh = ground_mesh(&[shape]).unwrap();
    assert!(
        mesh.vertices.len() > 500,
        "{} vertices",
        mesh.vertices.len()
    );
    assert!(mesh.triangles.iter().all(|t| signed_area(&mesh, *t) > 0.0));
    assert!(mesh.vertices.iter().all(|v| v.height_m.abs() < 1e-9));
}

/// A 690 m grass verge on a straight road edge (x = -25), as T-088 found it: the
/// seam is the outside of the triangulation, and its x values are a float step
/// (about 4e-15 m) either side of the line, as computing them from the road leaves
/// them. The boundary bulges 15 m out at the middle. Heights are a tilted plane.
fn long_verge_on_a_straight_edge() -> AreaOutline {
    // One float step in or out of the line, in a repeating pattern.
    const NUDGE: [i64; 5] = [0, 1, -1, 0, 1];
    let plane = |x: f64, y: f64| 0.1 * x + 0.01 * y;
    let vertex = |(x, y): PlanPoint| GroundVertex {
        x,
        y,
        height_m: plane(x, y),
    };
    let (edge_x, from, to): (f64, f64, f64) = (-25.000_000_555_175_87, -950.0, -260.0);
    let count: u32 = 691;
    let seam = (0..=count)
        .map(|k| {
            let y = from + (to - from) * f64::from(k) / f64::from(count);
            let bits = edge_x.to_bits().cast_signed() + NUDGE[k as usize % NUDGE.len()];
            let x = if k == 0 || k == count {
                edge_x
            } else {
                f64::from_bits(bits.cast_unsigned())
            };
            vertex((x, y))
        })
        .collect();
    let knots = [
        (edge_x, from),
        (edge_x + 15.0, f64::midpoint(from, to)),
        (edge_x, to),
    ];
    let (outer, _) = crate::ground::catmull_rom(&knots, crate::ground::BOUNDARY_STEP_M);
    AreaOutline {
        id: "verge".to_owned(),
        surface: SurfaceKind::Grass,
        layer: 0,
        seam,
        outer: outer.into_iter().map(vertex).collect(),
    }
}

#[test]
fn flat_slivers_on_a_straight_outside_edge_are_left_out() {
    // Regression (T-088): slivers along the seam hid it from the outside, so its
    // vertices were not fixed and the solve moved them off the road.
    let strip = long_verge_on_a_straight_edge();
    let mesh = triangulate(std::slice::from_ref(&strip), FILL_SPACING_M).unwrap();
    for t in &mesh.triangles {
        let [a, b, c] = t.map(|i| mesh.vertices[i].plan());
        assert!(!is_flat_triangle(a, b, c), "flat triangle {t:?}");
    }
    // Nothing inside was left out: the triangles cover the outline's area exactly.
    let covered: f64 = mesh
        .triangles
        .iter()
        .map(|t| signed_area(&mesh, *t) / 2.0)
        .sum();
    let ring = strip.ring();
    let enclosed = (0..ring.len())
        .map(|i| {
            let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
            a.x * b.y - b.x * a.y
        })
        .sum::<f64>()
        .abs()
        / 2.0;
    assert!(
        (covered - enclosed).abs() < 1e-6 * enclosed,
        "{covered} vs {enclosed}"
    );
    for (v, fixed) in mesh.vertices.iter().zip(&mesh.fixed) {
        if (v.x + 25.0).abs() < 1e-6 {
            assert!(fixed, "seam vertex {v:?} is not fixed");
        }
    }
    // Solved, the plane is carried across and the seam keeps the road's heights.
    let mesh = ground_mesh(&[strip]).unwrap();
    for v in &mesh.vertices {
        let expected = 0.1 * v.x + 0.01 * v.y;
        assert!((v.height_m - expected).abs() < 1e-6, "{v:?}");
    }
}

/// The three default areas outside Laguna Seca's Andretti Hairpin double apex that
/// crashed the triangulation (T-143), as outlines: asphalt, gravel, asphalt.
fn andretti_outlines() -> Vec<AreaOutline> {
    let json = include_str!("t143_andretti_areas.json");
    let areas: Vec<serde_json::Value> = serde_json::from_str(json).unwrap();
    let surface = |name: &str| match name {
        "Gravel" => SurfaceKind::Gravel,
        _ => SurfaceKind::Asphalt,
    };
    areas
        .iter()
        .enumerate()
        .map(|(k, a)| AreaOutline {
            id: format!("a{k}"),
            surface: surface(a["surface"].as_str().unwrap()),
            layer: u32::try_from(a["layer"].as_u64().unwrap()).unwrap(),
            seam: Vec::new(),
            outer: a["ring"]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| GroundVertex {
                    x: p[0].as_f64().unwrap(),
                    y: p[1].as_f64().unwrap(),
                    height_m: p[2].as_f64().unwrap(),
                })
                .collect(),
        })
        .collect()
}

#[test]
fn overlapping_areas_round_back_to_back_hairpins_build() {
    // Before T-143 this panicked inside the triangulation.
    let outlines = andretti_outlines();
    let mesh = ground_mesh(&outlines).unwrap();
    assert!(!mesh.triangles.is_empty());
    assert!(mesh.surfaces.contains(&SurfaceKind::Gravel));
    assert!(mesh.surfaces.contains(&SurfaceKind::Asphalt));
    assert!(mesh.triangles.iter().all(|t| signed_area(&mesh, *t) > 0.0));
    assert!(mesh.vertices.iter().all(|v| v.height_m.is_finite()));
}
