//! Unit tests for scene assembly.

use super::*;
use crate::kn5::{NodeKind, Texture, read_kn5, write_kn5};
use crate::mesh::RibbonError;
use crate::scene::layout::TextureLayout;
use crate::track::{CentrelineSource, OvalSpec};

/// Two tiny stand-in textures.
pub(super) fn assets() -> SceneAssets {
    let tex = |name: &str| Texture {
        kind: 1,
        name: name.into(),
        data: vec![0; 8],
    };
    SceneAssets {
        road: tex("road.dds"),
        grass: tex("grass.dds"),
        areas: None,
        kerb: Some(tex("kerb.dds")),
        layers: crate::scene::LayerTextures::sample(),
    }
}

/// The default oval and a default scene spec.
fn built() -> Kn5 {
    let line = OvalSpec::default().centreline().unwrap();
    build_scene(&line, &SceneSpec::new("oval"), assets()).unwrap()
}

#[test]
fn builds_named_ground_meshes_and_markers() {
    // Road meshes (one per atlas piece, T-165), two grass bands, and the marker dummies.
    let kn5 = built();
    let names: Vec<_> = kn5.root.children.iter().map(|n| n.name.as_str()).collect();
    assert_eq!(kn5.root.name, "FBX: oval.fbx");
    let roads = names.iter().take_while(|n| n.contains("ROAD")).count();
    assert_eq!(names[0], "01ROAD1");
    assert!(roads >= 1);
    assert_eq!(names[roads], format!("01GRASS{}", roads + 1));
    assert_eq!(names[roads + 1], format!("01GRASS{}", roads + 2));
    for want in [
        "AC_START_0",
        "AC_START_11",
        "AC_PIT_0",
        "AC_PIT_11",
        "AC_HOTLAP_START_0",
        "AC_TIME_0_L",
        "AC_TIME_0_R",
    ] {
        assert!(names.contains(&want), "missing {want}");
    }
}

#[test]
fn materials_point_at_the_textures() {
    // Road and grass sample their own textures as the multilayer detail, and their six
    // layers; markers sample none.
    let kn5 = built();
    assert_eq!(kn5.textures.len(), 8);
    let detail = |m: usize| {
        kn5.materials[m]
            .samplers
            .iter()
            .find(|s| s.name == "txDetailR")
            .map(|s| s.texture.as_str())
    };
    assert_eq!(detail(0), Some("road.dds"));
    assert_eq!(detail(1), Some("grass.dds"));
    assert!(kn5.materials[2].samplers.is_empty());
    for m in &kn5.materials[..2] {
        assert!(
            m.samplers
                .iter()
                .all(|s| kn5.textures.iter().any(|t| t.name == s.texture))
        );
    }
    let first = &kn5.root.children[0];
    let NodeKind::Mesh(mesh) = &first.kind else {
        panic!("not a mesh")
    };
    assert_eq!(mesh.material, 0);
}

#[test]
fn the_scene_survives_a_kn5_round_trip() {
    // Written to bytes and read back, the tree is identical.
    let kn5 = built();
    assert_eq!(read_kn5(&write_kn5(&kn5).unwrap()).unwrap(), kn5);
}

#[test]
fn big_tracks_are_split_under_the_vertex_limit() {
    // A 1 m spacing oval has ~3,300 samples: still one chunk. A 0.05 m one needs several.
    let dense = OvalSpec {
        spacing_m: 0.02,
        straight_m: 600.0,
        ..OvalSpec::default()
    };
    let line = dense.centreline().unwrap();
    let kn5 = build_scene(&line, &SceneSpec::new("big"), assets()).unwrap();
    let roads: Vec<_> = kn5
        .root
        .children
        .iter()
        .filter(|n| n.name.contains("ROAD"))
        .collect();
    assert!(roads.len() > 1);
    assert_eq!(roads[1].name, "02ROAD2");
    assert!(write_kn5(&kn5).is_ok());
}

#[test]
fn rejects_bad_specs() {
    // Slot counts outside 1..=24 and non-positive sizes are errors that name the field.
    let line = OvalSpec::default().centreline().unwrap();
    let try_with = |f: &dyn Fn(&mut SceneSpec)| {
        let mut spec = SceneSpec::new("x");
        f(&mut spec);
        build_scene(&line, &spec, assets())
    };
    assert_eq!(
        try_with(&|s| s.grid_slots = 0),
        Err(SceneError::BadSlots("grid slots"))
    );
    assert_eq!(
        try_with(&|s| s.pit_boxes = 25),
        Err(SceneError::BadSlots("pit boxes"))
    );
    assert_eq!(
        try_with(&|s| s.grass_width_m = 0.0),
        Err(SceneError::BadSize("grass width"))
    );
    assert!(matches!(
        try_with(&|s| s.grass_tile_m = f64::NAN),
        Err(SceneError::BadSize(_))
    ));
}

#[test]
fn errors_describe_themselves() {
    // Each message names the problem.
    assert!(
        SceneError::BadSlots("grid slots")
            .to_string()
            .contains("1 and 24")
    );
    assert!(
        SceneError::BadSize("grass width")
            .to_string()
            .contains("grass width")
    );
    assert!(
        SceneError::Mesh(RibbonError::TooFewSamples)
            .to_string()
            .contains("samples")
    );
}

#[test]
fn road_and_grass_uvs_follow_the_texture_layout() {
    // The road lies in the atlas (metres over its side, same scale both ways) and the
    // grass under the land's square, whatever the detail tiles (T-165).
    let line = OvalSpec::default().centreline().unwrap();
    let mut spec = SceneSpec::new("oval");
    spec.grass_tile_m = 2.0;
    let kn5 = build_scene(&line, &spec, assets()).unwrap();
    let layout = TextureLayout::new(line.frames(), line.length(), &[]).unwrap();
    let NodeKind::Mesh(road) = &kn5.root.children[0].kind else {
        panic!("not a mesh")
    };
    // Four strips across: vertices 0 and 4 are the road's two edges, 14 m apart.
    let across = f64::from(road.vertices[0].uv[0] - road.vertices[4].uv[0]).abs();
    assert!((across * layout.atlas.size_m - line.frames()[0].width()).abs() < 1e-2);
    let grass = kn5
        .root
        .children
        .iter()
        .find(|n| n.name.contains("GRASS"))
        .unwrap();
    let NodeKind::Mesh(grass) = &grass.kind else {
        panic!("not a mesh")
    };
    let v = grass.vertices[1];
    assert_eq!(v.uv, layout.plan.uv_at(v.position));
}

#[test]
fn rejects_bad_names_and_bendy_start_lines() {
    // Duplicate or odd names, and a straight too short for the grid and pits, are refused.
    let line = OvalSpec::default().centreline().unwrap();
    let dup = SceneAssets {
        grass: Texture {
            name: "road.dds".into(),
            ..assets().grass
        },
        ..assets()
    };
    assert_eq!(
        build_scene(&line, &SceneSpec::new("x"), dup),
        Err(SceneError::BadName("texture names"))
    );
    // The track name follows AC's id rule, and the error says what to use (T-069).
    let err = crate::naming::TRACK_ID.check("../x").unwrap_err();
    assert_eq!(
        build_scene(&line, &SceneSpec::new("../x"), assets()),
        Err(SceneError::BadTrackId(err.clone()))
    );
    assert_eq!(
        SceneError::BadTrackId(err).to_string(),
        "track id \"../x\" has '.'; use only a-z, 0-9 and _; try \"x\""
    );
    assert!(build_scene(&line, &SceneSpec::new("Upper"), assets()).is_err());
    let empty = SceneAssets {
        road: Texture {
            name: String::new(),
            ..assets().road
        },
        ..assets()
    };
    assert_eq!(
        build_scene(&line, &SceneSpec::new("x"), empty),
        Err(SceneError::BadName("road texture name"))
    );
    let short = OvalSpec {
        straight_m: 60.0,
        ..OvalSpec::default()
    }
    .centreline()
    .unwrap();
    assert_eq!(
        build_scene(&short, &SceneSpec::new("x"), assets()),
        Err(SceneError::NotStraight(172.0))
    );
    // The message says how long a straight is needed.
    assert!(SceneError::NotStraight(172.0).to_string().contains("172 m"));
    assert!(
        SceneError::StartTooShort(40.0)
            .to_string()
            .contains("start/finish straight must be at least 40 m")
    );
    assert!(
        SceneError::BadName("road texture name")
            .to_string()
            .contains("unique")
    );
}

#[test]
fn rejects_grass_that_folds_over_inside_a_tight_turn() {
    // A 40 m radius turn with 7 m half-width leaves 33 m of room; 60 m of grass would fold.
    let tight = OvalSpec {
        radius_m: 40.0,
        spacing_m: 1.0,
        ..OvalSpec::default()
    }
    .centreline()
    .unwrap();
    let mut spec = SceneSpec::new("x");
    spec.grass_width_m = 60.0;
    assert_eq!(
        build_scene(&tight, &spec, assets()),
        Err(SceneError::GrassTooWide)
    );
    spec.grass_width_m = 20.0;
    assert!(build_scene(&tight, &spec, assets()).is_ok());
    assert!(SceneError::GrassTooWide.to_string().contains("grass band"));
}
