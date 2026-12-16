//! The white edge line in the built scene (T-231).

use super::tests::assets;
use super::*;
use crate::scene::PAINT_MESH_PREFIX;
use crate::track::{CentrelineSource, OvalSpec};

/// The names of the scene's visual-only paint meshes.
fn paint_names(kn5: &Kn5) -> Vec<String> {
    kn5.root
        .children
        .iter()
        .filter(|n| n.name.starts_with(PAINT_MESH_PREFIX))
        .map(|n| n.name.clone())
        .collect()
}

#[test]
fn the_edge_line_is_visual_only_paint_when_the_spec_asks_for_it() {
    let line = OvalSpec::default().centreline().unwrap();
    // Off: the oval has no paint at all.
    let mut spec = SceneSpec::new("oval");
    assert!(paint_names(&build_scene(&line, &spec, assets()).unwrap()).is_empty());
    // On: white paint meshes, with their material and texture.
    spec.edge_lines = true;
    let kn5 = build_scene(&line, &spec, assets()).unwrap();
    assert!(!paint_names(&kn5).is_empty());
    assert!(kn5.materials.iter().any(|m| m.name == "paint_white"));
    assert!(kn5.textures.iter().any(|t| t.name == "paint_white.dds"));
    assert!(!kn5.materials.iter().any(|m| m.name == "paint_yellow"));
}
