//! Unit tests for the parent module.
use stb_core::kn5::{Kn5, Node, Vertex};

use super::*;
use crate::testing::mesh;

/// A flat 20 m square of road at `height`, two triangles, named `name`.
fn square(name: &str, height: f32) -> Node {
    let mut m = mesh(4);
    for (v, (x, z)) in
        m.vertices
            .iter_mut()
            .zip([(0.0, 0.0), (20.0, 0.0), (20.0, 20.0), (0.0, 20.0)])
    {
        *v = Vertex {
            position: [x, height, z],
            ..Vertex::default()
        };
    }
    m.indices = vec![0, 1, 2, 0, 2, 3, 0, 1, 9];
    Node::mesh(name, m)
}

#[test]
fn road_mesh_names_are_digits_then_road() {
    // AC's pattern: a physics number, then the key.
    assert!(is_road_mesh("1ROAD") && is_road_mesh("01ROAD3"));
    assert!(!is_road_mesh("ROAD") && !is_road_mesh("1GRASS") && !is_road_mesh("12"));
}

#[test]
fn probes_find_every_road_layer_through_transforms() {
    // A road at 0 m, a bridge at 6 m under a dummy lifting it 1 m more, and grass that doesn't count.
    let mut kn5 = Kn5::default();
    let mut lift = IDENTITY;
    lift[13] = 1.0;
    let mut bridge = Node::dummy("bridge", lift);
    bridge.children.push(square("2ROAD", 6.0));
    kn5.root.children = vec![square("1ROAD", 0.0), bridge, square("1GRASS", 3.0)];
    let road = RoadSurface::from_kn5s([&kn5]);
    assert!(!road.is_empty());
    let mut heights = road.heights_at(5.0, 5.0);
    heights.sort_by(f64::total_cmp);
    assert_eq!(heights, vec![0.0, 7.0]);
    // Off the squares, nothing; a far-away cell has no bucket at all.
    assert!(road.heights_at(25.0, 5.0).is_empty());
    assert!(road.heights_at(500.0, 500.0).is_empty());
    assert!(RoadSurface::default().is_empty());
}

#[test]
fn meshes_under_a_road_dummy_count_as_road() {
    // Children of a node named like a road mesh are road too.
    let mut kn5 = Kn5::default();
    let mut group = Node::dummy("1ROAD_group", IDENTITY);
    group.children.push(square("asphalt", 2.0));
    kn5.root.children.push(group);
    assert_eq!(
        RoadSurface::from_kn5s([&kn5]).heights_at(10.0, 10.0),
        vec![2.0]
    );
}

#[test]
fn triangle_helpers() {
    // A sloping triangle, a vertical one, and the grid maths.
    let t = [
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(10.0, 10.0, 0.0),
        Vec3::new(0.0, 0.0, 10.0),
    ];
    assert!((height_in(&t, 5.0, 2.0).unwrap() - 5.0).abs() < 1e-9);
    assert_eq!(height_in(&t, 9.0, 9.0), None);
    let wall = [
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 5.0, 0.0),
        Vec3::new(10.0, 0.0, 0.0),
    ];
    assert_eq!(height_in(&wall, 1.0, 0.0), None);
    assert_eq!((min_xz(&t), max_xz(&t)), ((0.0, 0.0), (10.0, 10.0)));
    assert_eq!(cell_of((-0.5, 25.0)), (-1, 2));
    let mut m = IDENTITY;
    m[12] = 3.0;
    assert_eq!(transform([1.0, 2.0, 3.0], &m), Vec3::new(4.0, 2.0, 3.0));
}

#[test]
fn ground_meshes_are_any_physics_number_then_a_key() {
    // Road, grass and sand all count; visual meshes (no number or 0) and bare numbers do not.
    assert!(is_ground_mesh("1ROAD") && is_ground_mesh("01GRASS3") && is_ground_mesh("2SAND"));
    assert!(!is_ground_mesh("GRASS") && !is_ground_mesh("0GRASS") && !is_ground_mesh("12"));
}

#[test]
fn the_ground_surface_holds_every_collision_mesh() {
    // Grass counts as ground, not as road; a visual mesh counts as neither.
    let mut kn5 = Kn5::default();
    kn5.root.children = vec![
        square("1ROAD", 0.0),
        square("1GRASS", 3.0),
        square("tree", 9.0),
    ];
    let ground = RoadSurface::ground_from_kn5s([&kn5]);
    assert_eq!(ground.heights_at(5.0, 5.0), vec![0.0, 3.0]);
    assert_eq!(ground.triangles().len(), 4);
    assert_eq!(RoadSurface::from_kn5s([&kn5]).triangles().len(), 2);
}
