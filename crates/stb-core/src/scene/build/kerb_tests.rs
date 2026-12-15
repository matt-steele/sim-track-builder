//! Unit tests for scenes with kerbs (T-020).

use super::*;
use crate::kerb::{KerbProfile, KerbSpan};
use crate::kn5::{NodeKind, Texture};
use crate::scene::material::{AreaTextures, KERB_MATERIAL_AFTER_AREAS, KERB_MATERIAL_NO_AREAS};
use crate::track::{CentrelineSource, OvalSpec};

/// A stand-in texture called `name`.
fn tex(name: &str) -> Texture {
    Texture {
        kind: 1,
        name: name.into(),
        data: vec![0; 8],
    }
}

/// Road, grass and kerb textures, no area ones.
fn assets() -> SceneAssets {
    SceneAssets {
        road: tex("road.dds"),
        grass: tex("grass.dds"),
        areas: None,
        kerb: Some(tex("kerb.dds")),
    }
}

/// The oval with one 40 m kerb on its left edge.
fn kerbed(line: &Centreline) -> SceneSpec {
    let mut spec = SceneSpec::new("oval");
    spec.kerbs = KerbBands {
        spans: vec![KerbSpan {
            side: crate::pit::Side::Left,
            start_s: 60.0,
            length_m: 40.0,
            width_m: 1.0,
            height_m: 0.05,
            profile: KerbProfile::Rounded,
        }],
        lap_m: line.length(),
        closed: true,
    };
    spec
}

/// The names and materials of the scene's kerb meshes.
fn kerb_meshes(kn5: &Kn5) -> Vec<(String, i32)> {
    kn5.root
        .children
        .iter()
        .filter_map(|n| match &n.kind {
            NodeKind::Mesh(m) if n.name.contains("KERB") => Some((n.name.clone(), m.material)),
            _ => None,
        })
        .collect()
}

#[test]
fn kerbs_export_after_the_ground_with_their_own_material() {
    let line = OvalSpec::default().centreline().unwrap();
    let kn5 = build_scene(&line, &kerbed(&line), assets()).unwrap();
    let kerbs = kerb_meshes(&kn5);
    assert_eq!(kerbs.len(), 1);
    assert!(kerbs[0].0.starts_with("01KERB"));
    assert_eq!(kerbs[0].1, KERB_MATERIAL_NO_AREAS);
    let material = &kn5.materials[KERB_MATERIAL_NO_AREAS as usize];
    assert_eq!(material.name, "kerb");
    assert!(kn5.textures.iter().any(|t| t.name == "kerb.dds"));
}

#[test]
fn a_track_without_kerbs_has_no_kerb_material() {
    let line = OvalSpec::default().centreline().unwrap();
    let kn5 = build_scene(&line, &SceneSpec::new("oval"), assets()).unwrap();
    assert!(kerb_meshes(&kn5).is_empty());
    assert!(kn5.materials.iter().all(|m| m.name != "kerb"));
    assert_eq!(kn5.textures.len(), 2);
}

#[test]
fn with_areas_the_kerb_material_comes_after_theirs() {
    let assets = SceneAssets {
        areas: Some(AreaTextures {
            runoff: tex("runoff.dds"),
            gravel: tex("gravel.dds"),
            sand: tex("sand.dds"),
        }),
        ..assets()
    };
    let (materials, textures) = scene_materials(assets, true, true);
    assert_eq!(materials[KERB_MATERIAL_AFTER_AREAS as usize].name, "kerb");
    assert_eq!(textures.len(), 6);
}

#[test]
fn kerbs_need_their_own_texture() {
    let line = OvalSpec::default().centreline().unwrap();
    let spec = kerbed(&line);
    let none = SceneAssets {
        kerb: None,
        ..assets()
    };
    assert_eq!(
        build_scene(&line, &spec, none),
        Err(SceneError::BadName("kerb texture"))
    );
    let clash = SceneAssets {
        kerb: Some(tex("road.dds")),
        ..assets()
    };
    assert_eq!(
        build_scene(&line, &spec, clash),
        Err(SceneError::BadName("kerb texture name"))
    );
    let odd = SceneAssets {
        kerb: Some(tex("kerb dds")),
        ..assets()
    };
    assert_eq!(
        build_scene(&line, &spec, odd),
        Err(SceneError::BadName("kerb texture name"))
    );
}
