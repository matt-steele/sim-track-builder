//! Unit tests for the parent module.
use super::*;
use crate::kn5::NodeKind;
use crate::mesh::ground_mesh;
use crate::texture::decode_dds;

/// A straight wall of `kind` 10 m long along +x at road height `y`.
fn build(kind: WallKind, y: f64) -> WallBuild {
    WallBuild {
        kind,
        height_m: kind.default_height_m(),
        sections: (0..=10)
            .map(|i| WallSection {
                near: Vec3::new(f64::from(i), y, 1.0),
                far: Vec3::new(f64::from(i), y, 1.5),
                along_m: f64::from(i),
            })
            .collect(),
        layers: 0,
        ad: false,
        hidden: false,
    }
}

/// A probe of level ground at `height` under the square from -50 to 50 m.
fn level(height: f64) -> SurfaceProbe {
    let v = |x: f32, z: f32| crate::kn5::Vertex {
        position: [x, height as f32, z],
        ..Default::default()
    };
    let mesh = ground_mesh(
        vec![
            v(-50.0, -50.0),
            v(50.0, -50.0),
            v(-50.0, 50.0),
            v(50.0, 50.0),
        ],
        vec![0, 2, 1, 2, 3, 1],
        0,
    );
    SurfaceProbe::from_nodes(
        [&Node::mesh("1GRASS1", mesh)],
        crate::kn5::probe::is_ground_mesh,
    )
}

#[test]
fn names_images_and_cut_outs_per_kind() {
    assert_eq!(wall_texture_name(WallKind::TyreWall), "wall_tyrewall.dds");
    for kind in WallKind::ALL {
        let image = wall_image(kind, 32);
        assert_eq!(image.width(), 32);
        // Only the see-through kinds have clear pixels, and only they are cut out.
        let clear = image.rgba().chunks(4).any(|p| p[3] == 0);
        assert_eq!(clear, is_cut_out(kind), "{kind:?}");
    }
}

#[test]
fn materials_sample_their_texture_and_cut_out_steel() {
    let concrete = wall_material(WallKind::Concrete);
    assert_eq!(concrete.name, "wall_concrete");
    assert_eq!(concrete.samplers[0].texture, "wall_concrete.dds");
    assert!(!concrete.alpha_tested);
    let fence = wall_material(WallKind::CatchFence);
    assert!(fence.alpha_tested);
    let refs: Vec<f32> = fence
        .properties
        .iter()
        .filter(|p| p.name == ALPHA_REF_PROPERTY)
        .map(|p| p.value)
        .collect();
    assert_eq!(refs, vec![ALPHA_CUTOFF]);
}

#[test]
fn parts_hold_one_material_per_kind_and_named_meshes() {
    let walls = [
        build(WallKind::Armco, 0.0),
        build(WallKind::Concrete, 0.0),
        build(WallKind::Armco, 0.0),
    ];
    let parts = wall_parts(&walls, &level(2.0), 6, 60_000);
    // Concrete then Armco, in the kinds' order, numbered from 6.
    let names: Vec<&str> = parts.materials.iter().map(|m| m.name.as_str()).collect();
    assert_eq!(names, vec!["wall_concrete", "wall_armco"]);
    assert_eq!(parts.textures.len(), 2);
    assert_eq!(parts.textures[1].name, "wall_armco.dds");
    let meshes: Vec<(&str, i32, f32)> = parts
        .nodes
        .iter()
        .filter(|n| !n.name.starts_with(DETAIL_KEY))
        .map(|n| match &n.kind {
            NodeKind::Mesh(m) => {
                let low = m
                    .vertices
                    .iter()
                    .map(|v| v.position[1])
                    .fold(f32::MAX, f32::min);
                (n.name.as_str(), m.material, low)
            }
            NodeKind::Dummy { .. } => panic!("walls are meshes"),
        })
        .collect();
    assert_eq!(meshes.len(), 3);
    assert_eq!((meshes[0].0, meshes[0].1), ("01WALL1", 7));
    assert_eq!((meshes[1].0, meshes[1].1), ("02WALL2", 6));
    assert_eq!(meshes[2].0, "03WALL3");
    // They stand on the probed ground (2 m), sunk below it.
    assert!((f64::from(meshes[0].2) - (2.0 - crate::wall::WALL_SINK_M)).abs() < 1e-5);
}

#[test]
fn walls_with_no_ground_stand_at_the_road_height_and_none_make_nothing() {
    let parts = wall_parts(
        &[build(WallKind::TyreWall, 5.0)],
        &SurfaceProbe::default(),
        0,
        60_000,
    );
    let NodeKind::Mesh(m) = &parts.nodes[0].kind else {
        panic!("a mesh");
    };
    let low = m
        .vertices
        .iter()
        .map(|v| v.position[1])
        .fold(f32::MAX, f32::min);
    assert!((f64::from(low) - (5.0 - crate::wall::WALL_SINK_M)).abs() < 1e-5);
    let none = wall_parts(&[], &SurfaceProbe::default(), 0, 60_000);
    assert!(none.materials.is_empty() && none.nodes.is_empty() && none.textures.is_empty());
}

#[test]
fn added_walls_follow_the_scenes_own_materials_and_nodes() {
    let mut kn5 = Kn5::default();
    kn5.materials.push(wall_material(WallKind::Concrete));
    kn5.root
        .children
        .push(Node::dummy("AC_START_0", crate::kn5::IDENTITY));
    add_walls(
        &mut kn5,
        &[build(WallKind::Armco, 0.0)],
        &level(0.0),
        60_000,
    );
    // The Armco material is the second, and its mesh points at it.
    assert_eq!(kn5.materials[1].name, "wall_armco");
    assert_eq!(kn5.textures.len(), 1);
    let NodeKind::Mesh(m) = &kn5.root.children[1].kind else {
        panic!("a mesh after the dummy");
    };
    assert_eq!(m.material, 1);
}

#[test]
fn a_hidden_wall_keeps_its_collision_name_but_is_not_drawn() {
    let ground = level(0.0);
    let mut hidden = build(WallKind::Concrete, 0.0);
    hidden.hidden = true;
    let parts = wall_parts(&[build(WallKind::Concrete, 0.0), hidden], &ground, 0, 1000);
    let drawn: Vec<(&str, bool)> = parts
        .nodes
        .iter()
        .filter_map(|n| match &n.kind {
            NodeKind::Mesh(m) => Some((n.name.as_str(), m.visible)),
            NodeKind::Dummy { .. } => None,
        })
        .collect();
    assert_eq!(drawn, vec![("01WALL1", true), ("02WALL2", false)]);
}

#[test]
fn a_layered_barrier_is_drawn_as_rails_crash_blocks_and_standoffs() {
    let mut wall = build(WallKind::Armco, 0.0);
    wall.layers = 2;
    wall.ad = true;
    // Its sections are as thick as the barrier and its layers.
    let thick = wall.thickness_m();
    for s in &mut wall.sections {
        s.far = Vec3::new(s.far.x, s.far.y, s.near.z + thick);
    }
    assert!((wall.thickness_m() - (0.3 + 2.0 * LAYER_DEPTH_M)).abs() < 1e-9);
    let parts = wall_parts(&[wall], &level(0.0), 3, 60_000);
    let names: Vec<&str> = parts.materials.iter().map(|m| m.name.as_str()).collect();
    assert_eq!(
        names,
        ["wall_armco", "wall_standoff", "wall_crash", "wall_crashad"]
    );
    // Rails, then crash and standoffs of two layers: five collision parts, and the
    // rails, the crash slab and the two standoff parts drawn as detail.
    let detail = parts
        .nodes
        .iter()
        .filter(|n| n.name.starts_with(DETAIL_KEY))
        .count();
    assert_eq!((parts.nodes.len(), detail), (9, 4));
    assert!(parts.materials[1].alpha_tested && !parts.materials[2].alpha_tested);
    assert_eq!(parts.textures.len(), 4);
}

#[test]
fn diffusion_looks_have_names_images_and_cut_outs() {
    assert_eq!(wall_texture_name(WallLook::Standoff), "wall_standoff.dds");
    assert!(is_cut_out(WallLook::Standoff));
    assert!(!is_cut_out(WallLook::Crash));
    for look in [WallLook::Standoff, WallLook::Crash, WallLook::CrashAd] {
        assert_eq!(wall_image(look, 16).width(), 16);
    }
}

#[test]
fn cut_out_wall_textures_are_bc3_with_mips_and_the_others_are_plain() {
    // BC3 files are smaller than the uncompressed one, and carry a mip chain.
    let plain = wall_dds(WallKind::Concrete);
    let fence = wall_dds(WallKind::CatchFence);
    let armco = wall_dds(WallKind::Armco);
    assert!(fence.len() < plain.len() && armco.len() < plain.len());
    assert!(decode_dds(&armco).is_ok() && decode_dds(&plain).is_ok());
    // The standoffs have gaps too, so they are BC3; the crash blocks are plain.
    assert!(wall_dds(WallLook::Standoff).len() < plain.len());
    assert_eq!(wall_dds(WallLook::Crash).len(), plain.len());
}

#[test]
fn detailed_parts_collide_as_hidden_boxes_and_draw_as_detail() {
    let parts = wall_parts(&[build(WallKind::TyreWall, 0.0)], &level(0.0), 0, 60_000);
    let kinds: Vec<(bool, bool)> = parts
        .nodes
        .iter()
        .map(|n| match &n.kind {
            NodeKind::Mesh(m) => (n.name.starts_with(DETAIL_KEY), m.visible),
            NodeKind::Dummy { .. } => panic!("walls are meshes"),
        })
        .collect();
    // The collision box is first and hidden; the detail is drawn.
    assert_eq!(kinds[0], (false, false));
    assert!(kinds[1..].iter().all(|k| *k == (true, true)));
    assert_eq!(parts.nodes[1].name, "WALLDETAIL01_1");
}

#[test]
fn a_hidden_detailed_wall_is_only_its_collision_box() {
    let mut wall = build(WallKind::Armco, 0.0);
    wall.hidden = true;
    let parts = wall_parts(&[wall], &level(0.0), 0, 60_000);
    assert_eq!(parts.nodes.len(), 1);
}
