//! Unit tests for the parent module.
use super::*;
use crate::kn5::{NodeKind, Vertex};
use crate::mesh::ground_mesh;
use crate::scenery::StructureKind;

/// Height of the flat test ground, metres.
const GROUND_Y: f32 = 3.0;
/// Height of the road deck over it in the deck tests, metres.
const DECK_Y: f32 = 9.0;

/// A collision square from -100 to 100 m named `name`, `y` metres up.
fn square(name: &str, y: f32) -> Node {
    let corner = |x: f32, z: f32| Vertex {
        position: [x, y, z],
        normal: [0.0, 1.0, 0.0],
        ..Vertex::default()
    };
    let vertices = vec![
        corner(-100.0, -100.0),
        corner(100.0, -100.0),
        corner(-100.0, 100.0),
        corner(100.0, 100.0),
    ];
    Node::mesh(name, ground_mesh(vertices, vec![0, 2, 1, 1, 2, 3], 0))
}

/// A probe over `squares` as the children of one root.
fn probe_of(squares: Vec<Node>) -> SurfaceProbe {
    let root = Node {
        children: squares,
        ..Node::default()
    };
    SurfaceProbe::from_nodes([&root], crate::kn5::probe::is_ground_mesh)
}

/// A probe over one flat collision square, 3 m up.
fn ground() -> SurfaceProbe {
    probe_of(vec![square("1GRASS", GROUND_Y)])
}

/// The lowest vertex height of the first mesh of `kn5`'s root, metres.
fn lowest_of_first(kn5: &Kn5) -> f64 {
    let NodeKind::Mesh(mesh) = &kn5.root.children[0].kind else {
        panic!("a mesh");
    };
    mesh.vertices
        .iter()
        .map(|v| f64::from(v.position[1]))
        .fold(f64::MAX, f64::min)
}

/// The mesh nodes of `kn5`'s root, by name.
fn mesh_names(kn5: &Kn5) -> Vec<&str> {
    kn5.root
        .children
        .iter()
        .filter(|n| matches!(n.kind, NodeKind::Mesh(_)))
        .map(|n| n.name.as_str())
        .collect()
}

#[test]
fn each_box_becomes_a_visual_mesh_named_for_its_kind_and_id() {
    let mut kn5 = Kn5::default();
    let list = [
        Structure::new("s1", StructureKind::Grandstand, 0.0, 0.0),
        Structure::new("s2", StructureKind::Building, 50.0, 0.0),
    ];
    add_placed(&mut kn5, &list, &ground(), 65_000);
    let mut tagged = mesh_names(&kn5);
    tagged.retain(|n| n.starts_with("STRUCT_"));
    assert_eq!(
        tagged,
        [
            "STRUCT_grandstand_s1_1",
            "STRUCT_grandstand_s1_2",
            "STRUCT_grandstand_s1_3",
            "STRUCT_building_s2_1"
        ]
    );
    // One shared concrete material, with its texture.
    assert_eq!(kn5.materials.len(), 1);
    assert_eq!(kn5.textures.len(), 1);
}

#[test]
fn a_structure_stands_on_the_ground_less_the_sink() {
    let mut kn5 = Kn5::default();
    add_placed(
        &mut kn5,
        &[Structure::new("s1", StructureKind::Building, 0.0, 0.0)],
        &ground(),
        65_000,
    );
    let NodeKind::Mesh(mesh) = &kn5.root.children[0].kind else {
        panic!("a mesh");
    };
    let lowest = mesh
        .vertices
        .iter()
        .map(|v| f64::from(v.position[1]))
        .fold(f64::MAX, f64::min);
    assert!((lowest - (3.0 - crate::scenery::STRUCTURE_SINK_M)).abs() < 1e-4);
}

#[test]
fn a_structure_off_the_ground_adds_nothing() {
    let mut kn5 = Kn5::default();
    let far = Structure::new("s1", StructureKind::Wall, 5_000.0, 5_000.0);
    add_placed(&mut kn5, &[far], &ground(), 65_000);
    assert!(kn5.root.children.is_empty());
    assert!(kn5.materials.is_empty());
    add_placed(&mut kn5, &[], &ground(), 65_000);
    assert!(kn5.root.children.is_empty());
}

#[test]
fn a_solid_structure_gets_hidden_wall_copies_and_a_ghost_does_not() {
    let mut kn5 = Kn5::default();
    let solid = Structure::new("s1", StructureKind::Grandstand, 0.0, 0.0);
    let mut ghost = Structure::new("s2", StructureKind::Building, 50.0, 0.0);
    ghost.collides = false;
    add_placed(&mut kn5, &[solid, ghost], &ground(), 65_000);
    let walls: Vec<&Node> = kn5
        .root
        .children
        .iter()
        .filter(|n| n.name.contains(WALL_KEY))
        .collect();
    // One hidden copy per box of the grandstand, numbered from one; none for the ghost.
    let names: Vec<&str> = walls.iter().map(|n| n.name.as_str()).collect();
    assert_eq!(names, ["01WALL1", "02WALL2", "03WALL3"]);
    for node in walls {
        let NodeKind::Mesh(mesh) = &node.kind else {
            panic!("a mesh");
        };
        assert!(!mesh.visible && !mesh.cast_shadows);
    }
    // The drawn boxes stay visible and untouched.
    assert!(
        kn5.root
            .children
            .iter()
            .filter(|n| n.name.starts_with("STRUCT_"))
            .all(|n| matches!(&n.kind, NodeKind::Mesh(m) if m.visible))
    );
}

#[test]
fn a_structure_on_the_road_stands_on_the_deck_over_the_ground() {
    // A deck above the ground: two layers, ground 3 m and deck 9 m.
    let both = probe_of(vec![square("1GRASS", GROUND_Y), square("1ROAD", DECK_Y)]);
    let mut on_deck = Structure::new("s1", StructureKind::Building, 0.0, 0.0);
    on_deck.on_road = true;
    let mut on_ground = on_deck.clone();
    on_ground.on_road = false;
    let sink = crate::scenery::STRUCTURE_SINK_M;
    for (structure, want) in [(on_deck, DECK_Y), (on_ground, GROUND_Y)] {
        let mut kn5 = Kn5::default();
        add_placed(&mut kn5, &[structure], &both, 65_000);
        assert!((lowest_of_first(&kn5) - (f64::from(want) - sink)).abs() < 1e-4);
    }
}
