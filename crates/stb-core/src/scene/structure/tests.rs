//! Unit tests for exporting a pit road's bridges and the road's own bridges and tunnels.

use super::*;
use crate::kn5::{Kn5, MAX_MESH_VERTICES, NodeKind};
use crate::math::Vec3;
use crate::pit::{Beam, Part, PitStructure};
use crate::scene::PitScene;
use crate::track::{Centreline, Frame};

/// A beam of `part` two sections long.
fn beam(part: Part) -> Beam {
    let section = |x: f64| {
        [
            Vec3::new(x, 1.0, 1.0),
            Vec3::new(x, 1.0, -1.0),
            Vec3::new(x, 0.0, -1.0),
            Vec3::new(x, 0.0, 1.0),
        ]
    };
    Beam {
        part,
        sections: vec![section(0.0), section(3.0)],
    }
}

/// A pit lane carrying `structure`.
fn pit(structure: PitStructure) -> PitScene {
    let frame = |x: f64| {
        Frame::flat(
            Vec3::new(x, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            x,
            3.0,
            3.0,
        )
    };
    PitScene {
        lane: Centreline::new(vec![frame(0.0), frame(5.0)], 10.0).unwrap(),
        boxes: Vec::new(),
        paint: crate::pit::PitPaint::default(),
        decks: Vec::new(),
        structure,
        limiter: None,
    }
}

/// A scene spec with the pit lane's bridges `pit` and the road's own `road`.
fn spec(pit: Option<PitScene>, road: PitStructure) -> SceneSpec {
    let mut spec = SceneSpec::new("t");
    spec.pit = pit;
    spec.road_structure = road;
    spec
}

/// The root's mesh names.
fn names(kn5: &Kn5) -> Vec<String> {
    kn5.root.children.iter().map(|n| n.name.clone()).collect()
}

#[test]
fn no_bridge_adds_nothing() {
    let mut kn5 = Kn5::default();
    add_structure(&mut kn5, &spec(None, Vec::new()), MAX_MESH_VERTICES);
    assert!(kn5.root.children.is_empty() && kn5.materials.is_empty() && kn5.textures.is_empty());
}

#[test]
fn parts_a_car_hits_are_walls_and_the_slab_is_only_drawn() {
    let mut kn5 = Kn5::default();
    let structure = vec![beam(Part::Slab), beam(Part::Parapet), beam(Part::Pier)];
    add_structure(
        &mut kn5,
        &spec(Some(pit(structure)), Vec::new()),
        MAX_MESH_VERTICES,
    );
    assert_eq!(names(&kn5), ["BRIDGE1", "01WALL1", "02WALL2"]);
    // One concrete material and texture serve them all.
    assert_eq!(kn5.materials.len(), 1);
    assert_eq!(kn5.materials[0].name, "wall_concrete");
    assert_eq!(kn5.textures.len(), 1);
    assert!(
        kn5.root
            .children
            .iter()
            .all(|n| matches!(&n.kind, NodeKind::Mesh(m) if m.material == 0))
    );
}

#[test]
fn bridge_walls_take_physics_ids_after_the_scene_walls_and_reuse_their_material() {
    let mut kn5 = Kn5::default();
    add_structure(
        &mut kn5,
        &spec(Some(pit(vec![beam(Part::Parapet)])), Vec::new()),
        MAX_MESH_VERTICES,
    );
    let mut again = Kn5 {
        materials: kn5.materials.clone(),
        textures: kn5.textures.clone(),
        ..Kn5::default()
    };
    again.root.children.extend(kn5.root.children.clone());
    add_structure(
        &mut again,
        &spec(Some(pit(vec![beam(Part::Abutment)])), Vec::new()),
        MAX_MESH_VERTICES,
    );
    assert_eq!(names(&again), ["01WALL1", "02WALL2"]);
    assert_eq!(again.materials.len(), 1);
    assert_eq!(again.textures.len(), 1);
}

#[test]
fn the_roads_own_bridge_is_added_with_or_without_a_pit_lane() {
    let mut kn5 = Kn5::default();
    let road = vec![beam(Part::Slab), beam(Part::Abutment)];
    add_structure(&mut kn5, &spec(None, road.clone()), MAX_MESH_VERTICES);
    assert_eq!(names(&kn5), ["BRIDGE1", "01WALL1"]);
    // With a pit bridge too, the pit's parts come first and every wall has its own id.
    let mut both = Kn5::default();
    add_structure(
        &mut both,
        &spec(Some(pit(vec![beam(Part::Parapet)])), road),
        MAX_MESH_VERTICES,
    );
    assert_eq!(names(&both), ["01WALL1", "BRIDGE1", "02WALL2"]);
    assert_eq!(both.materials.len(), 1);
}

#[test]
fn a_tunnels_walls_are_collision_walls_and_its_roof_is_only_drawn() {
    let mut kn5 = Kn5::default();
    let tunnel = vec![
        beam(Part::Roof),
        beam(Part::TunnelWall),
        beam(Part::TunnelWall),
    ];
    add_structure(&mut kn5, &spec(None, tunnel), MAX_MESH_VERTICES);
    assert_eq!(names(&kn5), ["BRIDGE1", "01WALL1", "02WALL2"]);
}
