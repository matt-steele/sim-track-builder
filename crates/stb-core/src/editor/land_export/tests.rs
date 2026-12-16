//! Unit tests for exporting the land from the editor.

use std::collections::HashMap;

use super::*;
use crate::editor::open_file;
use crate::ground::{BoundaryPoint, LandBlend, RoadRef, RunoffArea, SurfaceKind, TerrainPoint};
use crate::kn5::{Mesh, NodeKind, read_kn5};
use crate::layout::Station;
use crate::pit::Side;

/// A closed stadium circuit: two 300 m straights joined by two left 180° corners.
const STADIUM: &str = r#"{"format": "stb-track", "version": 2, "track": {"closed": true, "elements": [
    {"kind": "straight", "widthM": 10, "lengthM": 300, "id": "e0"},
    {"kind": "corner", "widthM": 10, "direction": "left", "tightness": 0.5, "turnDeg": 180,
      "radiusChange": 0, "widthChange": 0, "apexType": "single", "id": "e1"},
    {"kind": "straight", "widthM": 10, "lengthM": 300, "id": "e2"},
    {"kind": "corner", "widthM": 10, "direction": "left", "tightness": 0.5, "turnDeg": 180,
      "radiusChange": 0, "widthChange": 0, "apexType": "single", "id": "e3"}]}}"#;

/// A hill `height_m` high, 60 m across, at world (`x`, `z`).
fn hill(id: &str, x: f64, z: f64, height_m: f64) -> TerrainPoint {
    TerrainPoint {
        id: id.to_owned(),
        x,
        z,
        height_m,
        radius_m: 60.0,
    }
}

/// An editor holding the stadium with `points`.
fn editor(points: Vec<TerrainPoint>) -> Editor {
    let mut doc = open_file(STADIUM).unwrap();
    doc.set_terrain_points(points).unwrap();
    let mut editor = Editor::default();
    editor.open(doc, 0).unwrap();
    editor
}

/// A small export spec, so the tests stay quick.
fn spec() -> ExportSpec {
    let mut spec = ExportSpec::new("land");
    spec.texture_side = 16;
    spec
}

/// The exported model's meshes whose names carry `key` (`GRASS`, `ROAD`, ...).
fn meshes(editor: &Editor, key: &str) -> Vec<Mesh> {
    let built = editor.build_export(&spec()).unwrap();
    let kn5 = read_kn5(built.files.get("land.kn5").unwrap()).unwrap();
    kn5.root
        .walk()
        .into_iter()
        .filter(|n| n.name.contains(key) && !n.name.starts_with("AC_"))
        .filter_map(|n| match &n.kind {
            NodeKind::Mesh(m) => Some((**m).clone()),
            NodeKind::Dummy { .. } => None,
        })
        .collect()
}

/// An edge's two ends, world metres.
type Edge = [[f32; 3]; 2];
/// An edge's ends as exact bit patterns, smaller first, for welding by position.
type EdgeKey = ([u32; 3], [u32; 3]);

/// The edges used by exactly one triangle across `meshes`, vertices welded by position.
fn open_edges(meshes: &[Mesh]) -> Vec<Edge> {
    let key = |p: [f32; 3]| p.map(f32::to_bits);
    let mut uses: HashMap<EdgeKey, (Edge, u32)> = HashMap::new();
    for m in meshes {
        for t in m.indices.chunks(3) {
            for k in 0..3 {
                let a = m.vertices[usize::from(t[k])].position;
                let b = m.vertices[usize::from(t[(k + 1) % 3])].position;
                let id = if key(a) < key(b) {
                    (key(a), key(b))
                } else {
                    (key(b), key(a))
                };
                uses.entry(id).or_insert(([a, b], 0)).1 += 1;
            }
        }
    }
    uses.into_values()
        .filter(|(_, n)| *n == 1)
        .map(|(e, _)| e)
        .collect()
}

#[test]
fn the_land_meets_the_road_with_no_gap() {
    // Road and land together are open only on the land's outer border.
    let ed = editor(vec![hill("t1", 150.0, -100.0, 8.0)]);
    let mut ground = meshes(&ed, "ROAD");
    ground.extend(meshes(&ed, "GRASS"));
    let all: Vec<[f32; 3]> = ground
        .iter()
        .flat_map(|m| m.vertices.iter().map(|v| v.position))
        .collect();
    let lo = all
        .iter()
        .fold([f32::MAX; 2], |a, p| [a[0].min(p[0]), a[1].min(p[2])]);
    let hi = all
        .iter()
        .fold([f32::MIN; 2], |a, p| [a[0].max(p[0]), a[1].max(p[2])]);
    let on_border = |p: [f32; 3]| p[0] == lo[0] || p[0] == hi[0] || p[2] == lo[1] || p[2] == hi[1];
    let gaps: Vec<_> = open_edges(&ground)
        .into_iter()
        .filter(|[a, b]| !(on_border(*a) && on_border(*b)))
        .collect();
    assert!(
        gaps.is_empty(),
        "{} open edges, first {:?}",
        gaps.len(),
        gaps.first()
    );
}

#[test]
fn hills_rise_off_the_road_and_leave_it_alone() {
    // A hill well away from the road reaches its height; the road is unchanged.
    let flat = editor(vec![]);
    // 72 m south of the first straight, on a land grid point.
    let hilly = editor(vec![hill("t1", 152.0, 72.0, 8.0)]);
    let top = |ed: &Editor| {
        meshes(ed, "GRASS")
            .iter()
            .flat_map(|m| m.vertices.iter().map(|v| v.position[1]))
            .fold(f32::MIN, f32::max)
    };
    assert_eq!(top(&flat), 0.0);
    assert_eq!(top(&hilly), 8.0);
    let road = |ed: &Editor| meshes(ed, "ROAD")[0].vertices.clone();
    assert_eq!(road(&flat), road(&hilly));
    // No grass band is left: every grass mesh is land, named from sector 1 on.
    assert_eq!(meshes(&hilly, "01GRASS").len(), 1);
}

#[test]
fn the_tracks_falloff_settings_shape_the_land() {
    // A hollow beside the road: a wider falloff holds the land near road height further out.
    let hollow = || editor(vec![hill("t1", 152.0, 40.0, -8.0)]);
    let sharp = hollow();
    let mut wide = hollow();
    let blend = LandBlend {
        width_m: 60.0,
        ..LandBlend::default()
    };
    wide.set_land_blend(blend, 1_000).unwrap();
    let lowest = |ed: &Editor| {
        meshes(ed, "GRASS")
            .iter()
            .flat_map(|m| m.vertices.iter().map(|v| v.position[1]))
            .fold(f32::MAX, f32::min)
    };
    assert!(lowest(&wide) > lowest(&sharp) + 0.5);
    let road = |ed: &Editor| meshes(ed, "ROAD")[0].vertices.clone();
    assert_eq!(road(&sharp), road(&wide));
}

#[test]
fn the_land_leaves_out_the_pit_lane_and_the_areas() {
    // With a pit lane and a gravel trap, no land triangle sits on either.
    let mut ed = editor(vec![]);
    ed.add_pit_lane(0, 0).unwrap();
    let mut doc = ed.document().clone();
    doc.set_runoff_areas(vec![RunoffArea {
        id: "a1".to_owned(),
        name: "Trap".to_owned(),
        surface: SurfaceKind::Gravel,
        layer: 0,
        road: RoadRef::Track,
        side: Side::Right,
        start: Station::new("e1", 0.1),
        end: Station::new("e1", 0.9),
        points: [0.3, 0.5, 0.7]
            .map(|f| BoundaryPoint {
                at: Station::new("e1", f),
                offset_m: 30.0,
                height_offset_m: 0.0,
            })
            .to_vec(),
    }])
    .unwrap();
    ed.open(doc, 10_000).unwrap();
    // No centre of a pit lane, road or gravel triangle lies inside a land triangle.
    let land = Triangles::new(&meshes(&ed, "GRASS"));
    let mut others = Vec::new();
    for key in ["PIT", "GRAVEL", "ROAD"] {
        let found = meshes(&ed, key);
        assert!(!found.is_empty(), "no {key} mesh");
        others.extend(found);
    }
    for m in &others {
        for t in m.indices.chunks(3) {
            let c = t.iter().fold((0.0, 0.0), |a, &i| {
                let p = m.vertices[usize::from(i)].position;
                (a.0 + p[0] / 3.0, a.1 + p[2] / 3.0)
            });
            assert!(!land.covers(c), "land over {c:?}");
        }
    }
}

/// Plan triangles bucketed into square cells, for point tests.
struct Triangles {
    /// Each triangle's corners in plan (x, z).
    corners: Vec<[(f32, f32); 3]>,
    /// Per cell, the triangles whose box touches it.
    cells: HashMap<(i32, i32), Vec<usize>>,
}

/// Cell size for [`Triangles`], metres.
const CELL_M: f32 = 10.0;

impl Triangles {
    /// The triangles of `meshes`.
    fn new(meshes: &[Mesh]) -> Self {
        let mut out = Self {
            corners: Vec::new(),
            cells: HashMap::new(),
        };
        for m in meshes {
            for t in m.indices.chunks(3) {
                let c = [0, 1, 2].map(|k| {
                    let p = m.vertices[usize::from(t[k])].position;
                    (p[0], p[2])
                });
                let cell = |v: f32| (v / CELL_M).floor() as i32;
                let (x0, x1) = (
                    c.iter().map(|p| p.0).fold(f32::MAX, f32::min),
                    c.iter().map(|p| p.0).fold(f32::MIN, f32::max),
                );
                let (z0, z1) = (
                    c.iter().map(|p| p.1).fold(f32::MAX, f32::min),
                    c.iter().map(|p| p.1).fold(f32::MIN, f32::max),
                );
                for i in cell(x0)..=cell(x1) {
                    for j in cell(z0)..=cell(z1) {
                        out.cells.entry((i, j)).or_default().push(out.corners.len());
                    }
                }
                out.corners.push(c);
            }
        }
        out
    }

    /// Whether `p` lies strictly inside any triangle (by more than a millimetre).
    fn covers(&self, p: (f32, f32)) -> bool {
        let key = ((p.0 / CELL_M).floor() as i32, (p.1 / CELL_M).floor() as i32);
        self.cells.get(&key).is_some_and(|list| {
            list.iter().any(|&i| {
                // Signed distance from each edge: all one sign means inside.
                let corners = self.corners[i];
                let side = |from: (f32, f32), to: (f32, f32)| {
                    ((to.0 - from.0) * (p.1 - from.1) - (to.1 - from.1) * (p.0 - from.0))
                        / (to.0 - from.0).hypot(to.1 - from.1)
                };
                let sides = [0, 1, 2].map(|k| side(corners[k], corners[(k + 1) % 3]));
                sides.iter().all(|&d| d > 1e-3) || sides.iter().all(|&d| d < -1e-3)
            })
        })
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
