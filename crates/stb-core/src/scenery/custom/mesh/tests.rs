//! Unit tests for the parent module.
use super::*;

/// One triangle with one material.
pub(in crate::scenery::custom) fn triangle() -> CustomMesh {
    CustomMesh {
        name: "t".into(),
        positions: vec![[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 3.0, 1.0]],
        normals: vec![[0.0, 0.0, 1.0]; 3],
        uvs: vec![[0.0, 0.0]; 3],
        parts: vec![MeshPart {
            material: 0,
            indices: vec![0, 1, 2],
        }],
        materials: vec![CustomMaterial {
            name: "m".into(),
            colour: [1.0; 3],
            image: None,
        }],
        images: Vec::new(),
    }
}

#[test]
fn a_good_mesh_checks_and_measures() {
    let mesh = triangle();
    assert_eq!(mesh.check(), Ok(()));
    assert_eq!(mesh.triangle_count(), 1);
    let bounds = mesh.bounds().unwrap();
    assert_eq!(bounds.size(), [2.0, 3.0, 1.0]);
    assert!((bounds.longest() - 3.0).abs() < f32::EPSILON);
    assert_eq!(CustomMesh::default().bounds(), None);
}

#[test]
fn nothing_to_draw_is_empty() {
    assert_eq!(CustomMesh::default().check(), Err(LoadError::Empty));
    let mut mesh = triangle();
    mesh.parts[0].indices.clear();
    assert_eq!(mesh.check(), Err(LoadError::Empty));
}

#[test]
fn mismatched_arrays_and_bad_numbers_are_refused() {
    let mut mesh = triangle();
    mesh.normals.pop();
    assert!(matches!(mesh.check(), Err(LoadError::Invalid(_))));
    let mut mesh = triangle();
    mesh.positions[1][0] = f32::NAN;
    assert!(matches!(mesh.check(), Err(LoadError::Invalid(why)) if why.contains("finite")));
}

#[test]
fn bad_references_are_refused() {
    let mut mesh = triangle();
    mesh.parts[0].indices[2] = 9;
    assert!(matches!(mesh.check(), Err(LoadError::Invalid(_))));
    let mut mesh = triangle();
    mesh.parts[0].material = 3;
    assert!(mesh.check().is_err());
    let mut mesh = triangle();
    mesh.parts[0].indices.push(0);
    assert!(mesh.check().is_err());
    let mut mesh = triangle();
    mesh.materials[0].image = Some(0);
    assert!(matches!(mesh.check(), Err(LoadError::Invalid(why)) if why.contains("image")));
}

#[test]
fn too_many_triangles_or_images_are_refused() {
    let mut mesh = triangle();
    mesh.parts[0].indices = [0, 1, 2].repeat(MAX_MESH_TRIANGLES + 1);
    assert!(matches!(mesh.check(), Err(LoadError::Invalid(why)) if why.contains("triangles")));
    let mut mesh = triangle();
    mesh.images = vec![
        CustomImage {
            name: "i".into(),
            png: Vec::new()
        };
        MAX_IMAGE_COUNT + 1
    ];
    assert!(matches!(mesh.check(), Err(LoadError::Invalid(why)) if why.contains("images")));
}
