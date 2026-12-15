//! Unit tests for the parent module.
use super::*;
use crate::kn5::{Mesh, Vertex};

/// A flat 20 m square at `height`, two triangles plus one with an index out of range
/// (which is skipped), as a mesh node named `name`.
fn square(name: &str, height: f32) -> Node {
    let vertices = [(0.0, 0.0), (20.0, 0.0), (20.0, 20.0), (0.0, 20.0)]
        .into_iter()
        .map(|(x, z)| Vertex {
            position: [x, height, z],
            ..Vertex::default()
        })
        .collect();
    let mesh = Mesh {
        cast_shadows: false,
        visible: true,
        transparent: false,
        vertices,
        indices: vec![0, 1, 2, 0, 2, 3, 0, 1, 9],
        material: 0,
        layer: 0,
        lod_in: 0.0,
        lod_out: 0.0,
        bounds_center: [0.0; 3],
        bounds_radius: 0.0,
        renderable: true,
    };
    Node::mesh(name, mesh)
}

/// The identity matrix moved up by `y` metres.
fn lifted(y: f32) -> [f32; 16] {
    let mut m = IDENTITY;
    m[13] = y;
    m
}

#[test]
fn road_mesh_names_are_digits_then_road() {
    // AC's pattern: a physics number, then the key.
    assert!(is_road_mesh("1ROAD") && is_road_mesh("01ROAD3"));
    assert!(!is_road_mesh("ROAD") && !is_road_mesh("1GRASS") && !is_road_mesh("12"));
}

#[test]
fn ground_meshes_are_any_physics_number_then_a_key() {
    // Road, grass and sand all count; visual meshes (no number or 0) and bare numbers do not.
    assert!(is_ground_mesh("1ROAD") && is_ground_mesh("01GRASS3") && is_ground_mesh("2SAND"));
    assert!(!is_ground_mesh("GRASS") && !is_ground_mesh("0GRASS") && !is_ground_mesh("12"));
    // Walls are not ground, wherever the key is (T-022).
    assert!(!is_ground_mesh("01WALL3") && !is_ground_mesh("1ROADWALL"));
}

#[test]
fn multiply_composes_row_major_transforms() {
    // Identity changes nothing; two lifts add up.
    let m = lifted(2.0);
    assert_eq!(multiply(&IDENTITY, &m), m);
    assert_eq!(multiply(&lifted(1.0), &lifted(2.0)), lifted(3.0));
}

#[test]
fn probes_find_every_road_layer_through_transforms() {
    // A road at 0 m, a bridge at 6 m under a dummy lifting it 1 m more, and grass that doesn't count.
    let mut kn5 = Kn5::default();
    let mut bridge = Node::dummy("bridge", lifted(1.0));
    bridge.children.push(square("2ROAD", 6.0));
    kn5.root.children = vec![square("1ROAD", 0.0), bridge, square("1GRASS", 3.0)];
    let road = SurfaceProbe::road_from_kn5s([&kn5]);
    assert!(!road.is_empty());
    assert_eq!(road.heights_at(5.0, 5.0), vec![0.0, 7.0]);
    // Off the squares, nothing; a far-away cell has no bucket at all.
    assert!(road.heights_at(25.0, 5.0).is_empty());
    assert!(road.heights_at(500.0, 500.0).is_empty());
    assert!(SurfaceProbe::default().is_empty());
}

#[test]
fn meshes_under_a_road_dummy_count_as_road() {
    // Children of a node named like a road mesh are road too.
    let mut kn5 = Kn5::default();
    let mut group = Node::dummy("1ROAD_group", IDENTITY);
    group.children.push(square("asphalt", 2.0));
    kn5.root.children.push(group);
    assert_eq!(
        SurfaceProbe::road_from_kn5s([&kn5]).heights_at(10.0, 10.0),
        vec![2.0]
    );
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
    let ground = SurfaceProbe::ground_from_kn5s([&kn5]);
    assert_eq!(ground.heights_at(5.0, 5.0), vec![0.0, 3.0]);
    assert_eq!(ground.triangles().len(), 4);
    assert_eq!(SurfaceProbe::road_from_kn5s([&kn5]).triangles().len(), 2);
}

#[test]
fn from_nodes_reads_loose_nodes_with_any_filter() {
    // Nodes not yet in a kn5 (as the exporter has them), picked by a custom filter.
    let nodes = [square("1ROAD", 1.0), square("1GRASS", 4.0)];
    let grass_only: MeshFilter = |name| name.ends_with("GRASS");
    let probe = SurfaceProbe::from_nodes(&nodes, grass_only);
    assert_eq!(probe.heights_at(5.0, 5.0), vec![4.0]);
}

#[test]
fn nearest_height_picks_the_closest_layer() {
    // Road at 0 m and a bridge at 7 m: a point at 1 m is on the road, one at 6 m on the bridge.
    let nodes = [square("1ROAD", 0.0), square("2ROAD", 7.0)];
    let probe = SurfaceProbe::from_nodes(&nodes, is_road_mesh);
    assert_eq!(probe.nearest_height(Vec3::new(5.0, 1.0, 5.0)), Some(0.0));
    assert_eq!(probe.nearest_height(Vec3::new(5.0, 6.0, 5.0)), Some(7.0));
    assert_eq!(probe.nearest_height(Vec3::new(50.0, 0.0, 5.0)), None);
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
