//! Unit tests for the boundary wall in the land export (T-091).

use super::tests::{editor, spec};
use crate::editor::Editor;
use crate::kn5::read_kn5;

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
    assert_eq!(ed.boundary_builds().len(), crate::scene::BOUNDARY_SIDES);
    ed.set_detail(crate::details::BOUNDARY_WALL_KEY, "off", 0)
        .unwrap();
    assert_eq!(wall_mesh_count(&ed), 0);
    assert!(ed.boundary_builds().is_empty());
}

#[test]
fn the_previews_boundary_lies_a_land_margin_beyond_the_road() {
    let ed = editor(Vec::new());
    let builds = ed.boundary_builds();
    // Plan x of the west side's face: the road's west edge minus the margin plus the pull-in.
    let west = builds[3].sections[0].near.x;
    let road_west = ed
        .layout()
        .samples
        .iter()
        .map(|s| s.pose.x)
        .fold(f64::INFINITY, f64::min);
    let gap = road_west - west;
    assert!(gap > 0.0 && gap < crate::ground::LAND_MARGIN_M, "{gap}");
}
