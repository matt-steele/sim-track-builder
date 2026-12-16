//! Unit tests for the boundary wall in the land export (T-091).

use super::tests::{editor, spec};
use crate::editor::Editor;
use crate::kn5::{Mesh, Node, NodeKind, read_kn5};

/// The mesh a node holds, if it is one.
fn mesh_of(node: &Node) -> Option<&Mesh> {
    match &node.kind {
        NodeKind::Mesh(m) => Some(m),
        NodeKind::Dummy { .. } => None,
    }
}

/// How many wall meshes the editor's export holds.
fn wall_mesh_count(editor: &Editor) -> usize {
    let built = editor.build_export(&spec()).unwrap();
    let kn5 = read_kn5(built.files.get("land.kn5").unwrap()).unwrap();
    kn5.root
        .walk()
        .iter()
        .filter(|n| n.name.contains("WALL"))
        .count()
}

#[test]
fn the_boundary_wall_can_be_switched_off() {
    let mut ed = editor(Vec::new());
    assert_eq!(wall_mesh_count(&ed), crate::scene::BOUNDARY_SIDES);
    ed.set_detail(crate::details::BOUNDARY_WALL_KEY, "off", 0)
        .unwrap();
    assert_eq!(wall_mesh_count(&ed), 0);
}

#[test]
fn the_boundary_wall_is_not_drawn_and_the_land_falls_past_it() {
    let built = editor(Vec::new()).build_export(&spec()).unwrap();
    let kn5 = read_kn5(built.files.get("land.kn5").unwrap()).unwrap();
    // Every boundary mesh is collision only.
    let walls: Vec<_> = kn5
        .root
        .walk()
        .into_iter()
        .filter(|n| n.name.contains("WALL"))
        .collect();
    assert_eq!(walls.len(), crate::scene::BOUNDARY_SIDES);
    assert!(walls.iter().all(|n| mesh_of(n).is_some_and(|m| !m.visible)));
    // The land's lowest point is at least a wall's height under its highest rim.
    let heights: Vec<f32> = kn5
        .root
        .walk()
        .into_iter()
        .filter(|n| n.name.contains("GRASS") || n.name.contains("LAND"))
        .filter_map(mesh_of)
        .flat_map(|m| m.vertices.iter().map(|v| v.position[1]))
        .collect();
    let (lo, hi) = heights
        .iter()
        .fold((f32::MAX, f32::MIN), |(lo, hi), &y| (lo.min(y), hi.max(y)));
    assert!(
        f64::from(hi - lo) >= crate::scene::BOUNDARY_HEIGHT_M,
        "land spans {lo}..{hi}"
    );
}
