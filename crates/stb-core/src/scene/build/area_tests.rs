//! Unit tests for scenes with drivable off-track areas.

use super::*;
use crate::ground::test_support::rectangle;
use crate::ground::{Clearance, SurfaceKind, ground_mesh};
use crate::kn5::{Mesh, NodeKind, Texture};
use crate::scene::material::{
    AreaTextures, GRASS_MATERIAL_INDEX, GRAVEL_MATERIAL_INDEX, ROAD_MATERIAL_INDEX,
    RUNOFF_MATERIAL_INDEX, SAND_MATERIAL_INDEX, kerb_material_index, material_of,
};
use crate::scene::{MIN_GRASS_BAND_M, Surface};
use crate::track::{CentrelineSource, OvalSpec};

/// A stand-in texture called `name`.
fn tex(name: &str) -> Texture {
    Texture {
        kind: 1,
        name: name.into(),
        data: vec![0; 8],
    }
}

/// Textures for every surface.
fn assets() -> SceneAssets {
    SceneAssets {
        road: tex("road.dds"),
        grass: tex("grass.dds"),
        areas: Some(AreaTextures {
            runoff: tex("runoff.dds"),
            gravel: tex("gravel.dds"),
            sand: tex("sand.dds"),
        }),
        kerb: Some(tex("kerb.dds")),
        layers: crate::scene::LayerTextures::sample(),
    }
}

/// The oval's spec with a gravel area, and the areas reaching `covered_m` past the left edge.
fn spec(line: &Centreline, covered_m: f64) -> SceneSpec {
    let mesh = ground_mesh(&[rectangle(
        "a",
        (0.0, 0.0, 30.0, 10.0),
        0,
        SurfaceKind::Gravel,
        &|_, _| 0.0,
    )])
    .unwrap();
    let mut clearance = Clearance::none(line.length());
    clearance.left.fill(covered_m);
    let mut spec = SceneSpec::new("oval");
    spec.ground = Some(GroundScene { mesh, clearance });
    spec
}

/// The mesh of node `name` in `kn5`.
fn mesh<'a>(kn5: &'a Kn5, name: &str) -> &'a Mesh {
    let node = kn5.root.children.iter().find(|n| n.name == name).unwrap();
    let NodeKind::Mesh(mesh) = &node.kind else {
        panic!("{name} is not a mesh")
    };
    mesh
}

#[test]
fn areas_add_their_meshes_materials_and_textures() {
    let line = OvalSpec::default().centreline().unwrap();
    let kn5 = build_scene(&line, &spec(&line, 0.0), assets()).unwrap();
    assert_eq!(kn5.materials.len(), 6);
    // Road, grass and their six layers; the three areas and their four.
    assert_eq!(kn5.textures.len(), 15);
    assert_eq!(kn5.materials[GRAVEL_MATERIAL_INDEX as usize].name, "gravel");
    let gravel = kn5
        .root
        .children
        .iter()
        .find(|n| n.name.contains("GRAVEL"))
        .unwrap();
    assert!(gravel.name.starts_with("01GRAVEL"));
    assert_eq!(mesh(&kn5, &gravel.name).material, GRAVEL_MATERIAL_INDEX);
    // Without areas in the spec, the area textures are left out.
    let plain = build_scene(&line, &SceneSpec::new("oval"), assets()).unwrap();
    assert_eq!((plain.materials.len(), plain.textures.len()), (3, 8));
}

#[test]
fn grass_bands_give_way_to_the_areas() {
    // With the areas 10 m past the left edge, the left band starts 10 m out.
    let line = OvalSpec::default().centreline().unwrap();
    let kn5 = build_scene(&line, &spec(&line, 10.0), assets()).unwrap();
    let frame = line.frames()[0];
    let band = kn5
        .root
        .children
        .iter()
        .find(|n| n.name.contains("GRASS"))
        .unwrap();
    let first = mesh(&kn5, &band.name).vertices[0].position;
    let centre = frame.position;
    let out = (f64::from(first[0]) - centre.x).hypot(f64::from(first[2]) - centre.z);
    assert!((out - (frame.half_width_left + 10.0)).abs() < 1e-3, "{out}");
    // Past the band's width, the band keeps a sliver at its outer edge.
    let wide = spec(&line, 100.0);
    assert!((wide.grass_start(true, 0.0) - (DEFAULT_GRASS_M - MIN_GRASS_BAND_M)).abs() < 1e-12);
    assert_eq!(wide.grass_start(false, 0.0), 0.0);
    assert_eq!(SceneSpec::new("x").grass_start(true, 0.0), 0.0);
}

#[test]
fn areas_need_their_own_textures() {
    let line = OvalSpec::default().centreline().unwrap();
    let none = SceneAssets {
        areas: None,
        ..assets()
    };
    assert_eq!(
        build_scene(&line, &spec(&line, 0.0), none),
        Err(SceneError::BadName("area textures"))
    );
    let mut clash = assets();
    if let Some(areas) = &mut clash.areas {
        areas.sand.name = "grass.dds".into();
    }
    assert_eq!(
        build_scene(&line, &spec(&line, 0.0), clash),
        Err(SceneError::BadName("area texture names"))
    );
}

#[test]
fn every_surface_has_a_material() {
    assert_eq!(material_of(Surface::Pit), ROAD_MATERIAL_INDEX);
    assert_eq!(material_of(Surface::Grass), GRASS_MATERIAL_INDEX);
    assert_eq!(material_of(Surface::Runoff), RUNOFF_MATERIAL_INDEX);
    assert_eq!(material_of(Surface::Sand), SAND_MATERIAL_INDEX);
    // Kerbs: last, after the areas' materials when there are any.
    assert_eq!(material_of(Surface::Kerb), kerb_material_index(true));
    assert_eq!(kerb_material_index(false), 3);
    assert_eq!(kerb_material_index(true), 6);
}
