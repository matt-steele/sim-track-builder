//! Unit tests for mesh validation.

use super::*;
use crate::kn5::Vertex;

/// A valid one-triangle mesh using material 0.
fn mesh() -> Mesh {
    Mesh {
        cast_shadows: false,
        visible: true,
        transparent: false,
        vertices: vec![Vertex::default(); 3],
        indices: vec![0, 1, 2],
        material: 0,
        layer: 0,
        lod_in: 0.0,
        lod_out: 0.0,
        bounds_center: [0.0; 3],
        bounds_radius: 0.0,
        renderable: true,
    }
}

#[test]
fn a_good_mesh_passes() {
    // One material exists, so material 0 is fine.
    assert_eq!(validate_mesh("m", &mesh(), 1), Ok(()));
}

#[test]
fn each_problem_gets_its_own_error() {
    // Too many vertices, partial triangle, missing material (too high or negative), bad index.
    let name = || "m".to_owned();
    let too_big = Mesh {
        vertices: vec![Vertex::default(); MAX_MESH_VERTICES + 1],
        ..mesh()
    };
    assert_eq!(
        validate_mesh("m", &too_big, 1),
        Err(Kn5Error::TooManyVertices(name()))
    );
    let partial = Mesh {
        indices: vec![0, 1],
        ..mesh()
    };
    assert_eq!(
        validate_mesh("m", &partial, 1),
        Err(Kn5Error::NotTriangles(name()))
    );
    assert_eq!(
        validate_mesh("m", &mesh(), 0),
        Err(Kn5Error::BadMaterial(name()))
    );
    let negative = Mesh {
        material: -1,
        ..mesh()
    };
    assert_eq!(
        validate_mesh("m", &negative, 1),
        Err(Kn5Error::BadMaterial(name()))
    );
    let stray = Mesh {
        indices: vec![0, 1, 3],
        ..mesh()
    };
    assert_eq!(
        validate_mesh("m", &stray, 1),
        Err(Kn5Error::IndexOutOfRange(name()))
    );
}
