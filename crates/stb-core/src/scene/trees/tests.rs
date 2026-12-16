//! Unit tests for the parent module.
use super::*;
use crate::kn5::{Node, NodeKind, Vertex};
use crate::mesh::ground_mesh;
use crate::scenery::TreeSpecies;
use crate::texture::decode_dds;

/// A tree at plan point `at`.
fn tree(at: (f64, f64)) -> Tree {
    Tree {
        id: 1,
        species: TreeSpecies::Pine,
        at,
        base_m: 0.0,
        height_m: 15.0,
        width_m: 7.0,
        yaw_rad: 0.0,
    }
}

/// A probe over one flat collision square from -100 to 100 m, 3 m up.
fn ground() -> SurfaceProbe {
    let corner = |x: f32, z: f32| Vertex {
        position: [x, 3.0, z],
        normal: [0.0, 1.0, 0.0],
        ..Vertex::default()
    };
    let vertices = vec![
        corner(-100.0, -100.0),
        corner(100.0, -100.0),
        corner(-100.0, 100.0),
        corner(100.0, 100.0),
    ];
    let mesh = ground_mesh(vertices, vec![0, 2, 1, 1, 2, 3], 0);
    let root = Node {
        children: vec![Node::mesh("1GRASS", mesh)],
        ..Node::default()
    };
    SurfaceProbe::from_nodes([&root], crate::kn5::probe::is_ground_mesh)
}

#[test]
fn the_material_is_an_alpha_tested_ks_tree_on_the_atlas() {
    let m = tree_material();
    assert_eq!(m.shader, TREE_SHADER);
    assert!(m.alpha_tested);
    let alpha_ref: Vec<_> = m
        .properties
        .iter()
        .filter(|p| p.name == ALPHA_REF_PROPERTY)
        .collect();
    assert_eq!(alpha_ref.len(), 1);
    assert_eq!(alpha_ref[0].value, TREE_ALPHA_REF);
    assert_eq!(m.samplers[0].texture, TREE_TEXTURE);
}

#[test]
fn the_atlas_is_made_once_and_embeds_as_a_dds() {
    let image = tree_atlas_image();
    assert_eq!(image.width(), TREE_ATLAS_SIDE);
    assert!(std::ptr::eq(image, tree_atlas_image()));
    let (decoded, _) = decode_dds(tree_atlas_dds()).unwrap();
    assert_eq!(decoded.width(), TREE_ATLAS_SIDE);
}

#[test]
fn trees_stand_on_the_ground_as_visual_meshes_with_one_material() {
    let mut kn5 = Kn5::default();
    let trees = [tree((0.0, 0.0)), tree((50.0, 20.0)), tree((500.0, 0.0))];
    add_trees(&mut kn5, &trees, &ground(), 60_000);
    assert_eq!(kn5.materials.len(), 1);
    assert_eq!(kn5.textures.len(), 1);
    assert_eq!(kn5.textures[0].name, TREE_TEXTURE);
    // The tree at 500 m has no ground under it and is left out.
    let meshes: Vec<_> = kn5
        .root
        .children
        .iter()
        .filter_map(|n| match &n.kind {
            NodeKind::Mesh(m) => Some((n.name.clone(), m)),
            NodeKind::Dummy { .. } => None,
        })
        .collect();
    assert_eq!(meshes.len(), 1);
    assert_eq!(meshes[0].0, format!("{TREE_MESH_PREFIX}1"));
    assert!(!crate::kn5::probe::is_ground_mesh(&meshes[0].0));
    let lowest = meshes[0]
        .1
        .vertices
        .iter()
        .map(|v| v.position[1])
        .fold(f32::MAX, f32::min);
    assert!((f64::from(lowest) - (3.0 - crate::scenery::TREE_SINK_M)).abs() < 1e-4);
}

#[test]
fn no_trees_add_nothing() {
    let mut kn5 = Kn5::default();
    add_trees(&mut kn5, &[], &ground(), 60_000);
    assert!(kn5.materials.is_empty() && kn5.textures.is_empty() && kn5.root.children.is_empty());
}
