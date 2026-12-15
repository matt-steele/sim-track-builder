//! Unit tests for the parent module.
use super::*;
use crate::kn5::{IDENTITY, Mesh, Vertex};

/// A flat 20 m square (x and z 0 to 20) at `height`, as a mesh node named `name`.
fn square(name: &str, height: f32) -> Node {
    let vertices = [(0.0, 0.0), (20.0, 0.0), (20.0, 20.0), (0.0, 20.0)]
        .into_iter()
        .map(|(x, z)| Vertex {
            position: [x, height, z],
            ..Vertex::default()
        })
        .collect();
    Node::mesh(
        name,
        Mesh {
            cast_shadows: false,
            visible: true,
            transparent: false,
            vertices,
            indices: vec![0, 1, 2, 0, 2, 3],
            material: 0,
            layer: 0,
            lod_in: 0.0,
            lod_out: 0.0,
            bounds_center: [0.0; 3],
            bounds_radius: 0.0,
            renderable: true,
        },
    )
}

/// A dummy named `name` at (`x`, `y`, `z`).
fn dummy(name: &str, x: f32, y: f32, z: f32) -> Node {
    let mut m = IDENTITY;
    m[12..15].copy_from_slice(&[x, y, z]);
    Node::dummy(name, m)
}

/// The height of a dummy node.
fn y_of(node: &Node) -> f32 {
    match &node.kind {
        NodeKind::Dummy { matrix } => matrix[13],
        NodeKind::Mesh(_) => panic!("{} is a mesh", node.name),
    }
}

#[test]
fn spawn_markers_are_grid_pit_and_hotlap_dummies() {
    // Timing gates are not spawns.
    assert!(is_spawn_marker("AC_START_0") && is_spawn_marker("AC_PIT_11"));
    assert!(is_spawn_marker("AC_HOTLAP_START_0"));
    assert!(!is_spawn_marker("AC_TIME_0_L") && !is_spawn_marker("1ROAD"));
}

#[test]
fn spawns_stand_the_clearance_above_the_ground_under_them() {
    // Grass at 2 m (a visual mesh above it does not count); a buried box, a high slot,
    // a gate that stays put, a box off the ground and a mesh node that is skipped.
    let ground = ground_probe(&[square("1GRASS", 2.0), square("tree", 9.0)]);
    let mut markers = vec![
        dummy("AC_PIT_0", 5.0, 1.7, 5.0),
        dummy("AC_START_0", 5.0, 2.5, 5.0),
        dummy("AC_TIME_0_L", 5.0, 1.0, 5.0),
        dummy("AC_PIT_1", 50.0, 1.0, 5.0),
        square("AC_START_mesh", 0.0),
    ];
    stand_spawns(&mut markers, &ground, SPAWN_CLEARANCE_M);
    let lifted = (2.0 + SPAWN_CLEARANCE_M) as f32;
    assert_eq!(y_of(&markers[0]), lifted);
    assert_eq!(y_of(&markers[1]), lifted);
    assert_eq!(y_of(&markers[2]), 1.0);
    assert_eq!(y_of(&markers[3]), (1.0 + SPAWN_CLEARANCE_M) as f32);
}

#[test]
fn a_spawn_under_a_bridge_stands_on_the_nearer_layer() {
    // Road at 0 m and a deck at 7 m: a slot placed at 0.1 m stays on the road.
    let ground = ground_probe(&[square("1ROAD", 0.0), square("2ROAD", 7.0)]);
    let mut markers = vec![dummy("AC_START_0", 5.0, 0.1, 5.0)];
    stand_spawns(&mut markers, &ground, 0.5);
    assert_eq!(y_of(&markers[0]), 0.5);
}
