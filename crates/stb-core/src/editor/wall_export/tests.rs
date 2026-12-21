//! Unit tests for exporting walls from the editor.
use super::*;
use crate::editor::{Document, FileMeta};
use crate::kn5::probe::{SurfaceProbe, is_ground_mesh};
use crate::kn5::{Kn5, NodeKind, read_kn5};
use crate::math::Vec3;
use crate::pit::Side;
use crate::pit::test_support::{ids, stadium_spec};
use crate::scene::BOUNDARY_SIDES;
use crate::wall::{WALL_SINK_M, Wall, WallKind};

/// An editor holding the stadium with `walls`.
fn editor(walls: Vec<Wall>) -> Editor {
    let mut doc = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    doc.set_walls(walls).unwrap();
    let mut editor = Editor::default();
    editor.open(doc, 0).unwrap();
    editor
}

/// A `kind` wall `id` on `side` of element `element`, from `from` to `to` along it.
fn wall(id: &str, kind: WallKind, side: Side, (element, from, to): (&str, f64, f64)) -> Wall {
    use crate::layout::Station;
    Wall::new(
        id,
        kind,
        side,
        Station::new(element, from),
        Station::new(element, to),
    )
}

/// The exported `.kn5` of `editor`.
fn export(editor: &Editor) -> Kn5 {
    let mut spec = ExportSpec::new("walls");
    spec.texture_side = 16;
    let built = editor.build_export(&spec).unwrap();
    read_kn5(built.files.get("walls.kn5").unwrap()).unwrap()
}

#[test]
fn walls_export_as_wall_meshes_with_their_materials() {
    let ed = editor(vec![
        wall("w1", WallKind::Concrete, Side::Left, ("e1", 0.1, 0.6)),
        wall("w2", WallKind::CatchFence, Side::Right, ("e2", 0.0, 1.0)),
    ]);
    let kn5 = export(&ed);
    let walls: Vec<_> = kn5
        .root
        .walk()
        .into_iter()
        .filter(|n| n.name.contains("WALL"))
        .collect();
    // The two walls placed, then the four sides of the boundary wall (T-091).
    assert_eq!(walls.len(), 2 + BOUNDARY_SIDES);
    assert!(walls[0].name.starts_with("01WALL") && walls[1].name.starts_with("02WALL"));
    assert!(walls[2].name.starts_with("03WALL") && walls[5].name.starts_with("06WALL"));
    // Their materials and textures are written, after the scene's own.
    // The paint's materials (the edge line's) come after them, so leave those out.
    let names: Vec<&str> = kn5
        .materials
        .iter()
        .map(|m| m.name.as_str())
        .filter(|n| !n.starts_with("paint_"))
        .collect();
    assert!(names.ends_with(&["wall_concrete", "wall_catchfence"]));
    assert!(kn5.textures.iter().any(|t| t.name == "wall_catchfence.dds"));
    // The walls are not ground, so spawns and the ground probe ignore them.
    assert!(walls.iter().all(|n| !is_ground_mesh(&n.name)));
}

#[test]
fn walls_stand_on_the_exported_ground() {
    let ed = editor(vec![wall(
        "w1",
        WallKind::Armco,
        Side::Left,
        ("e1", 0.2, 0.4),
    )]);
    let kn5 = export(&ed);
    let ground = SurfaceProbe::from_nodes([&kn5.root], is_ground_mesh);
    let node = kn5
        .root
        .walk()
        .into_iter()
        .find(|n| n.name.contains("WALL"))
        .unwrap();
    let NodeKind::Mesh(mesh) = &node.kind else {
        panic!("a mesh");
    };
    // The lowest foot is sunk just under the lowest ground beneath any of the wall's
    // vertices (a section stands on the lower of its two faces' ground).
    let low = mesh
        .vertices
        .iter()
        .map(|v| v.position[1])
        .fold(f32::MAX, f32::min);
    let lowest_ground = mesh
        .vertices
        .iter()
        .map(|v| {
            let [x, y, z] = v.position.map(f64::from);
            ground.nearest_height(Vec3::new(x, y, z)).unwrap()
        })
        .fold(f64::MAX, f64::min);
    assert!(
        (lowest_ground - WALL_SINK_M - f64::from(low)).abs() < 1e-3,
        "{lowest_ground} {low}"
    );
}

#[test]
fn a_track_with_no_walls_still_gets_the_boundary_wall_round_its_land() {
    let kn5 = export(&editor(Vec::new()));
    let walls: Vec<_> = kn5
        .root
        .walk()
        .into_iter()
        .filter(|n| n.name.contains("WALL"))
        .collect();
    assert_eq!(walls.len(), BOUNDARY_SIDES);
    // Each side is concrete, so only the concrete material and texture were added.
    assert!(kn5.textures.iter().any(|t| t.name == "wall_concrete.dds"));
    assert!(walls.iter().all(|n| !is_ground_mesh(&n.name)));
}

#[test]
fn a_wall_that_no_longer_fits_stops_the_export() {
    let mut folded = wall("w7", WallKind::Concrete, Side::Left, ("e2", 0.1, 0.9));
    folded.offset_m = crate::wall::MAX_OFFSET_M;
    let ed = editor(vec![folded]);
    let error = ed.build_export(&ExportSpec::new("walls")).unwrap_err();
    assert!(error.to_string().starts_with("wall w7"), "{error}");
}

#[test]
fn wall_builds_match_the_exports_walls_and_skip_those_that_do_not_fit() {
    // Two walls that fit give two builds, kind and height as saved, in order.
    let ed = editor(vec![
        wall("w1", WallKind::Concrete, Side::Left, ("e1", 0.1, 0.6)),
        wall("w2", WallKind::CatchFence, Side::Right, ("e2", 0.0, 1.0)),
    ]);
    let builds = ed.wall_builds().unwrap();
    assert_eq!(builds.len(), 2);
    assert_eq!(builds[0].kind, WallKind::Concrete);
    assert_eq!(builds[1].kind, WallKind::CatchFence);
    assert!(builds.iter().all(|b| b.sections.len() >= 2));
    // On an open track a wall that runs backwards does not fit, so it is left out.
    let mut spec = stadium_spec();
    spec.closed = false;
    let mut doc = Document::from_track(spec, ids(), FileMeta::default());
    doc.set_walls(vec![wall(
        "w3",
        WallKind::Armco,
        Side::Left,
        ("e1", 0.6, 0.1),
    )])
    .unwrap();
    let mut open = Editor::default();
    open.open(doc, 0).unwrap();
    assert!(open.wall_builds().unwrap().is_empty());
    // No walls, no builds.
    assert!(editor(Vec::new()).wall_builds().unwrap().is_empty());
}

/// A surface whose height is how far from the centreline it is asked, so a test sees
/// which lateral place a wall measured its road edge at.
struct LateralSurface;

impl RoadSurface for LateralSurface {
    /// Never used: `height` is overridden.
    fn section(&self, _s: f64) -> crate::surface::Section {
        crate::surface::Section::default()
    }

    /// Never used.
    fn section_slope(&self, _s: f64) -> crate::surface::Section {
        crate::surface::Section::default()
    }

    /// The distance from the centreline.
    fn height(&self, _s: f64, lateral: f64, _left: f64, _right: f64) -> f64 {
        lateral.abs()
    }

    /// Never used.
    fn dirty_range(&self, _edit: crate::surface::SurfaceEdit) -> crate::surface::LapRange {
        crate::surface::LapRange::Empty
    }
}

#[test]
fn a_wall_stands_at_the_height_of_the_trimmed_road_edge() {
    // A left edge trimmed out by 1.5 m (T-279) moves the edge the wall's base is read at.
    let mut ed = editor(Vec::new());
    ed.add_edge_trim(Side::Left, (20.0, 1.5), 0).unwrap();
    let w = wall("w1", WallKind::Concrete, Side::Left, ("e1", 0.0, 1.0));
    let build = ed.wall_build(&w, &LateralSurface).unwrap();
    let half = ed.layout().track_at(20.0).half_width;
    let top = build
        .sections
        .iter()
        .map(|s| s.near.y)
        .fold(f64::MIN, f64::max);
    assert!(
        top > half + 1.0,
        "{top} should reach the trimmed edge, past {half}"
    );
}

#[test]
fn walls_drawn_by_map_points_export_and_preview_after_the_road_walls() {
    use crate::wall::MapPoint;
    let mut ed = editor(vec![wall(
        "w1",
        WallKind::Concrete,
        Side::Left,
        ("e1", 0.1, 0.6),
    )]);
    let line = vec![MapPoint::new(500.0, 500.0), MapPoint::new(540.0, 500.0)];
    ed.add_free_wall(WallKind::Armco, line, 1).unwrap();
    // The preview lists the road wall, then the free one, which has sections to stand.
    let builds = ed.wall_builds().unwrap();
    assert_eq!(builds.len(), 2);
    assert_eq!(builds[1].kind, WallKind::Armco);
    assert!(builds[1].sections.len() > 2);
    // The export holds both, as numbered wall meshes before the boundary wall.
    let kn5 = export(&ed);
    let walls: Vec<_> = kn5
        .root
        .walk()
        .into_iter()
        .filter(|n| n.name.contains("WALL") && !n.name.starts_with(crate::scene::DETAIL_KEY))
        .collect();
    assert_eq!(walls.len(), 2 + BOUNDARY_SIDES);
    assert!(walls[1].name.starts_with("02WALL"));
}
