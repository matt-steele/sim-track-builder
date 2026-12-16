//! Unit tests for scenes with land round the track (L 2/4).

use super::*;
use crate::ground::test_support::rectangle;
use crate::ground::{Clearance, SurfaceKind, ground_mesh};
use crate::kn5::Texture;
use crate::scene::material::AreaTextures;
use crate::track::{CentrelineSource, OvalSpec};

/// A stand-in texture called `name`.
fn tex(name: &str) -> Texture {
    Texture {
        kind: 1,
        name: name.into(),
        data: vec![0; 8],
    }
}

/// A level patch of `surface` from (`x0`, 0) to (`x0` + 30, 10).
fn patch(x0: f64, surface: SurfaceKind) -> GroundMesh {
    ground_mesh(&[rectangle(
        "a",
        (x0, 0.0, x0 + 30.0, 10.0),
        0,
        surface,
        &|_, _| 0.0,
    )])
    .unwrap()
}

#[test]
fn land_replaces_the_grass_bands_and_follows_the_areas() {
    // The oval with a gravel area and a patch of land: road, area, then land.
    let line = OvalSpec::default().centreline().unwrap();
    let mut spec = SceneSpec::new("oval");
    spec.ground = Some(GroundScene {
        mesh: patch(0.0, SurfaceKind::Gravel),
        clearance: Clearance::none(line.length()),
    });
    spec.land = Some(patch(100.0, SurfaceKind::Grass));
    let assets = SceneAssets {
        road: tex("road.dds"),
        grass: tex("grass.dds"),
        areas: Some(AreaTextures {
            runoff: tex("runoff.dds"),
            gravel: tex("gravel.dds"),
            sand: tex("sand.dds"),
        }),
        kerb: None,
        layers: crate::scene::LayerTextures::sample(),
    };
    let kn5 = build_scene(&line, &spec, assets).unwrap();
    let ground: Vec<&str> = kn5
        .root
        .children
        .iter()
        .map(|n| n.name.as_str())
        .filter(|n| !n.starts_with("AC_"))
        .collect();
    // The road (one mesh per atlas piece), then the gravel, then the land; no bands.
    let roads = ground.iter().take_while(|n| n.contains("ROAD")).count();
    assert!(roads >= 1);
    assert_eq!(
        ground[roads..],
        [
            format!("01GRAVEL{}", roads + 1),
            format!("01GRASS{}", roads + 2)
        ]
    );
}
