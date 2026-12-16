//! Unit tests for the parent module: the overlapping areas that once crashed the
//! triangulation (T-143).
use super::tests::signed_area;
use super::*;
use crate::ground::ground_mesh;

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
