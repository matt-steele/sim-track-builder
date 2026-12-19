//! Unit tests for the parent module.
use super::*;
use crate::scenery::StructureKind;
use crate::scenery::custom::mesh::tests::triangle;

/// A custom item at (10, 20) of the triangle's own size.
fn item(mesh: &CustomMesh) -> Structure {
    let mut s = Structure::new("s1", StructureKind::Custom, 10.0, 20.0);
    let size = natural_size(mesh);
    (s.width_m, s.depth_m, s.height_m) = (size.width_m, size.depth_m, size.height_m);
    s.asset = Some("a1".into());
    s
}

#[test]
fn a_new_item_has_the_meshs_own_size_within_limits() {
    let size = natural_size(&triangle());
    assert_eq!((size.width_m, size.height_m, size.depth_m), (2.0, 3.0, 1.0));
    // A flat mesh still gets the least size, and nothing is left without one.
    let mut flat = triangle();
    flat.positions = vec![[0.0; 3], [1000.0, 0.0, 0.0], [0.0, 500.0, 0.0]];
    let size = natural_size(&flat);
    assert_eq!(size.depth_m, MIN_STRUCTURE_SIZE_M);
    assert_eq!(size.width_m, MAX_STRUCTURE_FOOTPRINT_M);
    assert_eq!(size.height_m, MAX_STRUCTURE_HEIGHT_M);
    assert_eq!(natural_size(&CustomMesh::default()).width_m, 1.0);
}

#[test]
fn the_base_rests_on_the_base_height_and_the_footprint_centres_on_the_item() {
    let mesh = triangle();
    let parts = place(&mesh, &item(&mesh), 5.0);
    let lowest = parts[0]
        .positions
        .iter()
        .map(|p| p[1])
        .fold(f32::MAX, f32::min);
    assert!((lowest - 5.0).abs() < 1e-5);
    // The triangle spans x 0..2 and z 0..1, so its middle is the item's position.
    let xs: Vec<f32> = parts[0].positions.iter().map(|p| p[0]).collect();
    assert!((xs.iter().sum::<f32>() / 3.0 - 10.0).abs() < 1.0);
    assert!(xs.iter().copied().fold(f32::MIN, f32::max) - 10.0 - 1.0 < 1e-5);
}

#[test]
fn resizing_stretches_the_mesh_and_turning_turns_it() {
    let mesh = triangle();
    let mut s = item(&mesh);
    s.width_m = 4.0;
    s.height_m = 6.0;
    let wide = place(&mesh, &s, 0.0);
    let top = wide[0]
        .positions
        .iter()
        .map(|p| p[1])
        .fold(f32::MIN, f32::max);
    assert!((top - 6.0).abs() < 1e-5);
    // A quarter turn puts the width along z.
    s.rotation_deg = 90.0;
    let turned = place(&mesh, &s, 0.0);
    let zs: Vec<f32> = turned[0].positions.iter().map(|p| p[2]).collect();
    let span =
        zs.iter().copied().fold(f32::MIN, f32::max) - zs.iter().copied().fold(f32::MAX, f32::min);
    assert!((span - 4.0).abs() < 1e-4, "{span}");
}

#[test]
fn normals_stay_unit_length_after_a_stretch() {
    let mesh = triangle();
    let mut s = item(&mesh);
    s.depth_m = 7.0;
    s.rotation_deg = 33.0;
    for n in &place(&mesh, &s, 0.0)[0].normals {
        let length = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        assert!((length - 1.0).abs() < 1e-5);
    }
}

#[test]
fn a_part_keeps_only_the_vertices_it_uses_and_an_empty_mesh_places_nothing() {
    let mut mesh = triangle();
    mesh.positions.push([5.0, 5.0, 5.0]);
    mesh.normals.push([0.0, 1.0, 0.0]);
    mesh.uvs.push([0.0, 0.0]);
    let parts = place(&mesh, &item(&mesh), 0.0);
    assert_eq!(parts[0].positions.len(), 3);
    assert_eq!(parts[0].indices, [0, 1, 2]);
    assert!(place(&CustomMesh::default(), &item(&mesh), 0.0).is_empty());
}

#[test]
fn an_items_meshes_are_named_for_its_kind_and_id() {
    let mesh = triangle();
    assert_eq!(custom_mesh_prefix(&item(&mesh)), "STRUCT_custom_s1_");
}
