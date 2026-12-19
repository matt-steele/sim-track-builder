//! Unit tests for the parent module.
use super::*;
use stb_core::track::Frame;
use stb_core::wall::WallSection;

/// A straight wall 100 m long along +X, `offset` m from the line z = 0, at height `y`.
fn wall(kind: WallKind, y: f64) -> WallBuild {
    let sections = (0..=10)
        .map(|i| {
            let x = f64::from(i) * 10.0;
            WallSection {
                near: Vec3::new(x, y, 6.0),
                far: Vec3::new(x, y, 6.5),
                along_m: x,
            }
        })
        .collect();
    WallBuild {
        kind,
        height_m: 1.0,
        sections,
        hidden: false,
    }
}

/// The lowest and highest Y of a mesh's vertices.
fn y_range(a: &MeshArrays) -> (f32, f32) {
    a.positions
        .iter()
        .fold((f32::MAX, f32::MIN), |(lo, hi), p| {
            (lo.min(p[1]), hi.max(p[1]))
        })
}

#[test]
fn no_walls_draw_nothing() {
    // A fresh session has no walls, and clearing them draws none.
    let mut s = TerrainSession::default();
    assert!(s.wall_arrays().is_empty());
    s.set_walls(vec![wall(WallKind::Armco, 0.0)]);
    s.set_walls(Vec::new());
    assert!(s.wall_arrays().is_empty());
}

#[test]
fn a_wall_stands_on_its_own_height_before_any_ground_exists() {
    // With no ground the foot sinks under the wall's own edge height and the top is
    // the wall's height above it.
    let mut s = TerrainSession::default();
    s.set_walls(vec![wall(WallKind::Concrete, 2.0)]);
    let walls = s.wall_arrays();
    assert_eq!(walls.len(), 1);
    assert_eq!(walls[0].kind, WallKind::Concrete);
    let (lo, hi) = y_range(&walls[0].arrays);
    assert!((f64::from(lo) - (2.0 - stb_core::wall::WALL_SINK_M)).abs() < 1e-4);
    assert!((f64::from(hi) - 3.0).abs() < 1e-4);
}

#[test]
fn a_wall_stands_on_the_shown_ground_and_keeps_its_kind() {
    // On the level test road (ground at 0 m) the wall's own height is ignored.
    let mut s = TerrainSession::default();
    let frames: Vec<_> = (0..=20)
        .map(|i| {
            let x = f64::from(i) * 10.0;
            stb_core::track::Frame::flat(
                Vec3::new(x, 0.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                x,
                5.0,
                5.0,
            )
        })
        .collect();
    s.set_road(&frames, false).unwrap();
    s.set_walls(vec![
        wall(WallKind::Armco, 5.0),
        wall(WallKind::TyreWall, 5.0),
    ]);
    let walls = s.wall_arrays();
    assert_eq!(walls.len(), 2);
    assert_eq!(walls[1].kind, WallKind::TyreWall);
    let (_, hi) = y_range(&walls[0].arrays);
    assert!(
        hi < 1.5,
        "stood on the ground, not on the edge height: {hi}"
    );
    // Godot's winding: every triangle's indices are in range.
    assert!(
        walls[0]
            .arrays
            .indices
            .iter()
            .all(|&i| (i as usize) < walls[0].arrays.positions.len())
    );
}

#[test]
fn walls_placed_in_the_editor_are_drawn_standing_on_the_ground() {
    // A wall placed with two clicks beside the stadium's first straight gives meshes.
    let mut session = crate::session::tests::stadium();
    let point = |s: f64| {
        let pose = session.editor().layout().track_at(s).pose;
        let (x, y) = stb_core::layout::offset_point(&pose, -1.0);
        [x, -y]
    };
    let (from, to) = (point(40.0), point(90.0));
    session.add_wall_between("armco", from, to, true).unwrap();
    let (frames, closed) = session.road_3d().unwrap();
    let mut terrain = TerrainSession::default();
    terrain.set_road(&frames, closed).unwrap();
    assert!(terrain.wall_arrays().is_empty());
    terrain.set_walls(session.editor().wall_builds().unwrap());
    let walls = terrain.wall_arrays();
    assert!(!walls.is_empty());
    assert!(
        walls
            .iter()
            .all(|w| w.kind == stb_core::wall::WallKind::Armco)
    );
}

#[test]
fn a_pit_bridge_is_drawn_as_concrete_beside_the_walls() {
    use stb_core::pit::{Beam, Part};
    let section = |x: f64| {
        [
            Vec3::new(x, 6.0, 1.0),
            Vec3::new(x, 6.0, -1.0),
            Vec3::new(x, 5.0, -1.0),
            Vec3::new(x, 5.0, 1.0),
        ]
    };
    let mut s = TerrainSession::default();
    s.set_walls(vec![wall(WallKind::Armco, 0.0)]);
    let mut lane = stb_core::scene::PitScene {
        lane: stb_core::track::Centreline::new(
            (0..3)
                .map(|i| {
                    let x = f64::from(i) * 10.0;
                    stb_core::track::Frame::flat(
                        Vec3::new(x, 0.0, 0.0),
                        Vec3::new(1.0, 0.0, 0.0),
                        x,
                        3.0,
                        3.0,
                    )
                })
                .collect(),
            25.0,
        )
        .unwrap(),
        boxes: Vec::new(),
        paint: stb_core::pit::PitPaint::default(),
        decks: Vec::new(),
        structure: vec![Beam {
            part: Part::Parapet,
            sections: vec![section(0.0), section(4.0)],
        }],
        limiter: None,
    };
    s.set_pit(Some(lane.clone()));
    let arrays = s.wall_arrays();
    // The user's wall first, then the bridge in concrete, at its own height.
    assert_eq!(arrays[0].kind, WallKind::Armco);
    assert_eq!(arrays[1].kind, WallKind::Concrete);
    assert_eq!(y_range(&arrays[1].arrays), (5.0, 6.0));
    // No bridge, no extra mesh.
    lane.structure.clear();
    s.set_pit(Some(lane));
    assert_eq!(s.wall_arrays().len(), 1);
}

/// A road along X at 0 m, a detour, then back over it along Z at 8 m, every 2 m.
fn crossing_frames() -> Vec<Frame> {
    let frame = |x: f64, y: f64, z: f64, forward: Vec3| {
        Frame::flat(Vec3::new(x, y, z), forward, 0.0, 5.0, 5.0)
    };
    let (east, south) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));
    let mut frames: Vec<Frame> = (-40..=40)
        .map(|i| frame(f64::from(i) * 2.0, 0.0, 0.0, east))
        .collect();
    frames.push(frame(300.0, 8.0, 300.0, south));
    frames.extend((-40..=40).map(|i| frame(0.0, 8.0, -f64::from(i) * 2.0, south)));
    frames
}

#[test]
fn a_road_over_itself_draws_its_bridge_as_concrete_walls() {
    let mut s = TerrainSession {
        frames: crossing_frames(),
        ..TerrainSession::default()
    };
    // With no parts the bridge draws nothing; the defaults draw slab, parapets and abutments.
    s.set_road_structure((
        Bridge {
            deck_thickness_m: 0.0,
            parapet_height_m: 0.0,
            abutment_m: 0.0,
            ..Bridge::default()
        },
        Tunnel::default(),
    ));
    assert!(s.wall_arrays().is_empty());
    s.set_road_structure((Bridge::default(), Tunnel::default()));
    let drawn = s.wall_arrays();
    assert!(!drawn.is_empty());
    assert!(drawn.iter().all(|w| w.kind == WallKind::Concrete));
}

#[test]
fn a_tunnel_under_the_bridge_adds_concrete_walls_and_a_roof() {
    let mut s = TerrainSession {
        frames: crossing_frames(),
        ..TerrainSession::default()
    };
    let open = s.wall_arrays().len();
    let tunnel = Tunnel {
        wall_thickness_m: 0.6,
        ..Tunnel::default()
    };
    s.set_road_structure((Bridge::default(), tunnel));
    let closed = s.wall_arrays();
    assert!(closed.len() > open);
    assert!(closed.iter().all(|w| w.kind == WallKind::Concrete));
    s.set_road_structure((Bridge::default(), Tunnel::default()));
    assert_eq!(s.wall_arrays().len(), open);
}

/// A session whose ground is the level test road, with `structures` placed.
fn session_with(structures: Vec<Structure>) -> TerrainSession {
    let mut s = TerrainSession::default();
    let frames: Vec<_> = (0..=20)
        .map(|i| {
            let x = f64::from(i) * 10.0;
            stb_core::track::Frame::flat(
                Vec3::new(x, 0.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                x,
                5.0,
                5.0,
            )
        })
        .collect();
    s.set_road(&frames, false).unwrap();
    s.set_structures(structures);
    s
}

#[test]
fn placed_structures_draw_as_concrete_boxes_on_the_ground() {
    use stb_core::scenery::{GRANDSTAND_TIERS, StructureKind};
    let s = session_with(vec![
        Structure::new("s1", StructureKind::Grandstand, 100.0, 30.0),
        Structure::new("s2", StructureKind::Building, 50.0, 30.0),
    ]);
    let walls = s.wall_arrays();
    // Three tiers and one box, all concrete, none of them real walls.
    assert_eq!(walls.len(), GRANDSTAND_TIERS + 1);
    assert!(walls.iter().all(|w| w.kind == WallKind::Concrete));
    // The building stands 8 m tall on ground at 0 m, sunk a little.
    let (lo, hi) = y_range(&walls[GRANDSTAND_TIERS].arrays);
    assert!((f64::from(lo) + stb_core::scenery::STRUCTURE_SINK_M).abs() < 0.05);
    assert!((f64::from(hi) - (8.0 - stb_core::scenery::STRUCTURE_SINK_M)).abs() < 0.05);
}

#[test]
fn structures_with_no_ground_are_not_drawn_and_can_be_cleared() {
    use stb_core::scenery::StructureKind;
    let list = vec![Structure::new("s1", StructureKind::Wall, 0.0, 0.0)];
    // No ground shown yet.
    let mut bare = TerrainSession::default();
    bare.set_structures(list);
    assert!(bare.wall_arrays().is_empty());
    // Cleared again.
    let mut s = session_with(vec![Structure::new("s1", StructureKind::Wall, 100.0, 30.0)]);
    assert_eq!(s.wall_arrays().len(), 1);
    s.set_structures(Vec::new());
    assert!(s.wall_arrays().is_empty());
}

/// A one-triangle mesh, 2 m across and 3 m high, as a custom asset.
fn wedge_asset() -> stb_core::scenery::custom::CustomAsset {
    use stb_core::scenery::custom::{CustomAsset, CustomMaterial, CustomMesh, MeshPart};
    let mesh = CustomMesh {
        name: "wedge".into(),
        positions: vec![[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 3.0, 1.0]],
        normals: vec![[0.0, 0.0, 1.0]; 3],
        uvs: vec![[0.0, 0.0]; 3],
        parts: vec![MeshPart {
            material: 0,
            indices: vec![0, 1, 2],
        }],
        materials: vec![CustomMaterial {
            name: "m".into(),
            colour: [1.0; 3],
            image: None,
        }],
        images: vec![],
    };
    CustomAsset {
        id: "a1".into(),
        mesh: std::sync::Arc::new(mesh),
    }
}

#[test]
fn a_custom_item_draws_its_own_triangles_and_nothing_without_its_mesh() {
    use stb_core::scenery::StructureKind;
    let mut item = Structure::new("s1", StructureKind::Custom, 100.0, 30.0);
    item.asset = Some("a1".into());
    let mut s = session_with(vec![item]);
    // Its mesh is not in the track yet: nothing to draw.
    assert!(s.wall_arrays().is_empty());
    s.set_assets(vec![wedge_asset()]);
    let walls = s.wall_arrays();
    assert_eq!(walls.len(), 1);
    assert_eq!(walls[0].kind, WallKind::Concrete);
    assert_eq!(walls[0].arrays.indices.len(), 3);
}
