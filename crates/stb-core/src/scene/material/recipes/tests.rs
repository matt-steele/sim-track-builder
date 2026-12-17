//! Unit tests for the parent module.
use super::*;
use crate::kn5::Texture;
use crate::scene::material::layers::LayerTextures;
use crate::scene::material::{GRASS_LOOK, GRAVEL_LOOK, ROAD_LOOK};

/// A material's scalar property `name`.
fn prop(m: &Material, name: &str) -> Option<f32> {
    m.properties
        .iter()
        .find(|p| p.name == name)
        .map(|p| p.value)
}

/// A material's samplers as (name, slot, texture).
fn bound(m: &Material) -> Vec<(&str, i32, &str)> {
    m.samplers
        .iter()
        .map(|s| (s.name.as_str(), s.slot, s.texture.as_str()))
        .collect()
}

#[test]
fn detail_tiles_default_to_the_scene_defaults_and_follow_a_spec() {
    // The defaults are the scene's; a spec's own sizes carry over.
    let d = DetailTiles::default();
    assert_eq!(
        (d.road_m, d.grass_m),
        (DEFAULT_UV_ALONG_M, DEFAULT_GRASS_TILE_M)
    );
    let spec = SceneSpec {
        uv_along_tile_m: 3.0,
        grass_tile_m: 7.0,
        ..SceneSpec::new("t")
    };
    assert_eq!(
        DetailTiles::of(&spec),
        DetailTiles {
            road_m: 3.0,
            grass_m: 7.0
        }
    );
}

#[test]
fn lighting_carries_the_look() {
    // The four look values, then no emission and no alpha test.
    let props = lighting(&ROAD_LOOK);
    let names: Vec<&str> = props.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "ksAmbient",
            "ksDiffuse",
            "ksSpecular",
            "ksSpecularEXP",
            "ksEmissive",
            "ksAlphaRef"
        ]
    );
    assert_eq!(props[2].value, ROAD_LOOK.specular);
    assert_eq!(props[4].value, 0.0);
}

#[test]
fn samplers_take_slots_in_order() {
    // Slots count from 0 in the order given.
    let s = samplers([("a", "x.dds"), ("b", "y.dds")]);
    assert_eq!((s[0].slot, s[1].slot), (0, 1));
    assert_eq!((s[1].name.as_str(), s[1].texture.as_str()), ("b", "y.dds"));
}

#[test]
fn opaque_names_the_material_after_its_look() {
    // Opaque, no samplers yet, the look's name and the shader asked for.
    let m = opaque(&GRASS_LOOK, NM_DETAIL_SHADER);
    assert_eq!(
        (m.name.as_str(), m.shader.as_str()),
        ("grass", NM_DETAIL_SHADER)
    );
    assert_eq!((m.blend_mode, m.alpha_tested), (0, false));
    assert!(m.samplers.is_empty());
}

#[test]
fn multilayer_tiles_every_layer_and_binds_the_detail_normal_in_slot_21() {
    // 5 m tiles are 0.2 repeats per metre in every layer.
    let m = multilayer(
        &ROAD_LOOK,
        ROAD_FRESNEL,
        ["c.dds", "m.dds", "n.dds"],
        ["d.dds"; 4],
        (5.0, 64.0),
    );
    assert_eq!(m.shader, MULTILAYER_SHADER);
    for layer in ["multR", "multG", "multB", "multA"] {
        assert_eq!(prop(&m, layer), Some(0.2));
    }
    assert_eq!(prop(&m, "magicMult"), Some(1.0));
    assert_eq!(prop(&m, "detailNMMult"), Some(64.0));
    assert_eq!(prop(&m, "fresnelMaxLevel"), Some(ROAD_FRESNEL.max_level));
    assert_eq!(
        bound(&m),
        vec![
            ("txDiffuse", 0, "c.dds"),
            ("txMask", 1, "m.dds"),
            ("txDetailR", 2, "d.dds"),
            ("txDetailG", 3, "d.dds"),
            ("txDetailB", 4, "d.dds"),
            ("txDetailA", 5, "d.dds"),
            ("txDetailNM", 21, "n.dds"),
        ]
    );
}

#[test]
fn the_road_material_uses_the_road_layers_and_highlight() {
    // The road's macro, mask and normal around the asphalt, with the road's fresnel.
    let layers = LayerTextures::sample();
    let m = road_material(
        &ROAD_LOOK,
        "road.dds",
        &layers.names(),
        DetailTiles::default(),
    );
    let textures: Vec<&str> = m.samplers.iter().map(|s| s.texture.as_str()).collect();
    assert_eq!(textures[..3], ["layer0.dds", "layer1.dds", "road.dds"]);
    assert_eq!(textures[6], "layer2.dds");
    assert_eq!(prop(&m, "fresnelC"), Some(ROAD_FRESNEL.c));
    assert_eq!(prop(&m, "detailNMMult"), Some(road_normal_mult() as f32));
}

#[test]
fn the_grass_material_uses_the_land_layers_and_no_highlight() {
    // The land's macro, mask and grass normal, with no fresnel.
    let layers = LayerTextures::sample();
    let m = grass_material(
        &GRASS_LOOK,
        "grass.dds",
        &layers.names(),
        DetailTiles::default(),
    );
    let textures: Vec<&str> = m.samplers.iter().map(|s| s.texture.as_str()).collect();
    assert_eq!(textures[..3], ["layer3.dds", "layer4.dds", "grass.dds"]);
    assert_eq!(textures[6], "layer5.dds");
    assert_eq!(prop(&m, "fresnelMaxLevel"), Some(0.0));
    assert_eq!(
        prop(&m, "tarmacSpecularMultiplier"),
        Some(GRASS_FRESNEL.tarmac)
    );
    assert_eq!(prop(&m, "detailNMMult"), Some(grass_normal_mult() as f32));
}

#[test]
fn an_area_material_grains_its_own_diffuse() {
    // NMDetail with the area's diffuse, the flat normal and maps, and the grain pair;
    // a 2 m area tile holds four 0.5 m grain repeats.
    let layers = LayerTextures::sample();
    let m = area_material(&GRAVEL_LOOK, "gravel.dds", &layers.names(), 2.0);
    assert_eq!(m.shader, NM_DETAIL_SHADER);
    assert_eq!(prop(&m, "useDetail"), Some(1.0));
    assert_eq!(prop(&m, "detailUVMultiplier"), Some(4.0));
    assert_eq!(
        prop(&m, "detailNormalBlend"),
        Some(AREA_DETAIL_NORMAL_BLEND)
    );
    assert_eq!(
        bound(&m),
        vec![
            ("txDiffuse", 0, "gravel.dds"),
            ("txNormal", 1, "layer8.dds"),
            ("txMaps", 2, "layer9.dds"),
            ("txDetail", 3, "layer6.dds"),
            ("txNormalDetail", 4, "layer7.dds"),
        ]
    );
}

#[test]
fn the_grass_material_binds_a_detail_per_layer_with_a_site_photo() {
    // Grass first, then the photo's three classes in the mask's channel order.
    let mut layers = LayerTextures::sample();
    layers.land_details = Some(["dirt.dds", "scrub.dds", "gravel.dds"].map(|name| Texture {
        kind: 1,
        name: name.into(),
        data: vec![0],
    }));
    let m = grass_material(
        &GRASS_LOOK,
        "grass.dds",
        &layers.names(),
        DetailTiles::default(),
    );
    let textures: Vec<&str> = m.samplers.iter().map(|s| s.texture.as_str()).collect();
    assert_eq!(
        textures[..6],
        [
            "layer3.dds",
            "layer4.dds",
            "grass.dds",
            "dirt.dds",
            "scrub.dds",
            "gravel.dds"
        ]
    );
}

#[test]
fn the_grass_material_repeats_the_grass_detail_without_a_photo() {
    let layers = LayerTextures::sample();
    let m = grass_material(
        &GRASS_LOOK,
        "grass.dds",
        &layers.names(),
        DetailTiles::default(),
    );
    let textures: Vec<&str> = m.samplers.iter().map(|s| s.texture.as_str()).collect();
    assert_eq!(textures[2..6], ["grass.dds"; 4]);
}
