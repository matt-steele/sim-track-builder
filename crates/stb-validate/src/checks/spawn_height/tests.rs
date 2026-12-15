//! Unit tests for the parent module.
use stb_core::kn5::{Kn5, Node, NodeKind, Vertex};

use stb_core::scene::SPAWN_CLEARANCE_M;

use super::*;
use crate::testing::{Fixture, mentions, mesh, node_mut, remove_node};

/// The oval with the dummy `name` moved up by `rise` metres (negative is down).
fn raise(fx: &Fixture, name: &str, rise: f32) {
    fx.edit_kn5("oval.kn5", |kn5| {
        let NodeKind::Dummy { matrix } = &mut node_mut(&mut kn5.root, name).unwrap().kind else {
            panic!("{name} is not a dummy");
        };
        matrix[13] += rise;
    });
}

/// Ground of flat 20 m squares (x and z 0 to 20) at each of `heights`.
fn layers(heights: &[f32]) -> RoadSurface {
    let mut kn5 = Kn5::default();
    for (i, h) in heights.iter().enumerate() {
        let mut m = mesh(4);
        for (v, (x, z)) in
            m.vertices
                .iter_mut()
                .zip([(0.0, 0.0), (20.0, 0.0), (20.0, 20.0), (0.0, 20.0)])
        {
            *v = Vertex {
                position: [x, *h, z],
                ..Vertex::default()
            };
        }
        m.indices = vec![0, 1, 2, 0, 2, 3];
        kn5.root
            .children
            .push(Node::mesh(&format!("{}ROAD", i + 1), m));
    }
    RoadSurface::ground_from_kn5s([&kn5])
}

#[test]
fn spawns_are_grid_slots_pit_boxes_and_the_hotlap_start() {
    // Timing gates and padded numbers are not spawns.
    assert!(is_spawn("AC_START_0") && is_spawn("AC_PIT_23") && is_spawn(HOTLAP));
    assert!(!is_spawn("AC_TIME_0_L") && !is_spawn("AC_PIT_01") && !is_spawn("AC_START_x"));
}

#[test]
fn a_spawn_stands_above_on_or_inside_the_ground() {
    // Road at 0 m and a bridge at 6 m over it.
    let ground = layers(&[0.0, 6.0]);
    let at = |y: f64| stand(&ground, Vec3::new(5.0, y, 5.0));
    assert_eq!(at(0.6), Stand::Above(0.6));
    // Within the tolerance below the surface still stands on it.
    assert_eq!(at(-0.03), Stand::Above(0.0));
    assert_eq!(at(-0.3), Stand::Buried(0.3));
    // Under the bridge deck by 0.5 m is inside it; 5 m under it is on the road below.
    assert_eq!(at(5.5), Stand::Buried(0.5));
    assert_eq!(at(1.0), Stand::Above(1.0));
    // Far under the road (more than the reach) has nothing below it.
    assert_eq!(at(-5.0), Stand::NoGround);
    assert_eq!(stand(&ground, Vec3::new(50.0, 0.0, 5.0)), Stand::NoGround);
}

#[test]
fn the_exported_oval_passes() {
    // Every spawn of a fresh export stands on its ground.
    assert_eq!(
        Fixture::oval("oval").run(&SpawnHeight),
        Vec::<String>::new()
    );
}

#[test]
fn buried_floating_and_high_spawns_are_reported_once_each() {
    // Two pit boxes in the ground (each spawn starts 0.6 m up), the pole off the map,
    // the hotlap start 3 m up and slot 1 2.5 m up.
    let fx = Fixture::oval("oval");
    let up = SPAWN_CLEARANCE_M as f32;
    raise(&fx, "AC_PIT_0", -0.4 - up);
    raise(&fx, "AC_PIT_1", -0.2 - up);
    raise(&fx, HOTLAP, 3.0 - up);
    raise(&fx, "AC_START_1", 2.5 - up);
    fx.edit_kn5("oval.kn5", |kn5| {
        let NodeKind::Dummy { matrix } = &mut node_mut(&mut kn5.root, "AC_START_0").unwrap().kind
        else {
            panic!("AC_START_0 is not a dummy");
        };
        matrix[12] += 5000.0;
    });
    let found = fx.run(&SpawnHeight);
    assert_eq!(found.len(), 3, "{found:?}");
    assert!(mentions(
        &found,
        "error: oval.kn5: 2 spawns are inside the ground, deepest AC_PIT_0 at 0.40 m under it: AC_PIT_0, AC_PIT_1"
    ));
    assert!(mentions(
        &found,
        "1 spawn is over no collision ground: AC_START_0"
    ));
    assert!(mentions(
        &found,
        "warning: oval.kn5: 2 spawns are more than 2 m above the ground, highest AC_HOTLAP_START_0 at 3.0 m: AC_HOTLAP_START_0, AC_START_1"
    ));
}

#[test]
fn a_track_with_no_collision_ground_is_left_to_other_checks() {
    // Strip every collision mesh: the surfaces check reports that, not this one.
    let fx = Fixture::oval("oval");
    fx.edit_kn5("oval.kn5", |kn5| {
        let names: Vec<String> = kn5
            .root
            .children
            .iter()
            .map(|n| n.name.clone())
            .filter(|n| crate::road_surface::is_ground_mesh(n))
            .collect();
        for name in names {
            remove_node(&mut kn5.root, &name);
        }
    });
    assert_eq!(fx.run(&SpawnHeight), Vec::<String>::new());
}

#[test]
fn wording_helpers() {
    // Counts read naturally; the worst entry is the largest; names keep their order.
    assert_eq!(count(1), "1 spawn is");
    assert_eq!(count(3), "3 spawns are");
    let list = vec![("a".to_owned(), 0.1), ("b".to_owned(), 0.5)];
    assert_eq!(worst(&list).map(|w| w.0.as_str()), Some("b"));
    assert_eq!(worst(&[]), None);
    assert_eq!(names(&list), "a, b");
}
