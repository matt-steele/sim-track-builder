//! Unit tests for the parent module.
use super::*;

/// A corner at (x, y, z).
fn at(x: f64, y: f64, z: f64) -> Corner {
    Corner {
        at: Vec3::new(x, y, z),
        uv: (x, y),
    }
}

/// The first triangle's geometric normal.
fn first_normal(piece: &Piece) -> Vec3 {
    let p = |i: u16| {
        let [x, y, z] = piece.vertices[i as usize].position.map(f64::from);
        Vec3::new(x, y, z)
    };
    let i = &piece.indices;
    (p(i[1]) - p(i[0])).cross(p(i[2]) - p(i[0]))
}

#[test]
fn a_quad_adds_four_vertices_and_two_triangles_wound_by_the_normal() {
    let up = Vec3::new(0.0, 1.0, 0.0);
    for flip in [1.0, -1.0] {
        let mut piece = Piece::default();
        piece.quad(
            [
                at(0.0, 0.0, 0.0),
                at(1.0, 0.0, 0.0),
                at(0.0, 0.0, 1.0),
                at(1.0, 0.0, 1.0),
            ],
            up * flip,
            up,
        );
        assert_eq!((piece.vertices.len(), piece.indices.len()), (4, 6));
        // AC's front face: the cross product points the way the normal does.
        assert!(first_normal(&piece).dot(up * flip) > 0.0);
    }
}

#[test]
fn a_triangle_is_wound_by_the_normal() {
    let up = Vec3::new(0.0, 1.0, 0.0);
    for flip in [1.0, -1.0] {
        let mut piece = Piece::default();
        piece.triangle(
            [at(0.0, 0.0, 0.0), at(1.0, 0.0, 0.0), at(0.0, 0.0, 1.0)],
            up * flip,
            up,
        );
        assert_eq!((piece.vertices.len(), piece.indices.len()), (3, 3));
        assert!(first_normal(&piece).dot(up * flip) > 0.0);
    }
}

#[test]
fn vertex_returns_its_index() {
    let mut piece = Piece::default();
    let up = Vec3::new(0.0, 1.0, 0.0);
    assert_eq!(piece.vertex(at(0.0, 0.0, 0.0), up, up), 0);
    assert_eq!(piece.vertex(at(1.0, 0.0, 0.0), up, up), 1);
}

#[test]
fn pack_splits_under_the_limit_and_offsets_indices() {
    let up = Vec3::new(0.0, 1.0, 0.0);
    let mut quad = Piece::default();
    quad.quad(
        [
            at(0.0, 0.0, 0.0),
            at(1.0, 0.0, 0.0),
            at(0.0, 0.0, 1.0),
            at(1.0, 0.0, 1.0),
        ],
        up,
        up,
    );
    let one = pack(vec![quad.clone(), quad.clone()], 3, 8);
    assert_eq!(one.len(), 1);
    assert_eq!(one[0].vertices.len(), 8);
    assert_eq!(one[0].indices.iter().max(), Some(&7));
    let two = pack(vec![quad.clone(), quad.clone()], 3, 7);
    assert_eq!(two.len(), 2);
    assert_eq!(two[0].material, 3);
    assert!(two[0].cast_shadows);
    assert!(pack(Vec::new(), 0, 10).is_empty());
}
