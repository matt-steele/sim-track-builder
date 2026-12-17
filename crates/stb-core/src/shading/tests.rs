//! Unit tests for reading a material into our shaders' uniforms.

use super::*;
use crate::kn5::Sampler;

/// A material with `shader`, scalar `props` and `samplers` (sampler, texture).
fn material(shader: &str, props: &[(&str, f32)], samplers: &[(&str, &str)]) -> Material {
    Material {
        name: "m".into(),
        shader: shader.into(),
        blend_mode: 0,
        alpha_tested: false,
        depth_mode: 0,
        properties: props
            .iter()
            .map(|&(n, v)| MaterialProperty::scalar(n, v))
            .collect(),
        samplers: samplers
            .iter()
            .enumerate()
            .map(|(slot, &(name, texture))| Sampler {
                name: name.into(),
                slot: i32::try_from(slot).unwrap(),
                texture: texture.into(),
            })
            .collect(),
    }
}

#[test]
fn a_per_pixel_material_feeds_the_lighting_uniforms() {
    // Given values come through; the rest take the table's defaults.
    let m = material(
        "ksPerPixel",
        &[("ksAmbient", 0.6), ("ksDiffuse", 0.5), ("ksSpecular", 0.1)],
        &[("txDiffuse", "road.dds")],
    );
    let s = shading_of(&m);
    assert_eq!(
        s.variant.resource_path(),
        "res://shaders/track_lit.gdshader"
    );
    assert_eq!(s.float("ks_ambient"), Some(0.6));
    assert_eq!(s.float("ks_diffuse"), Some(0.5));
    assert_eq!(s.float("ks_specular"), Some(0.1));
    assert_eq!(s.float("ks_specular_exp"), Some(10.0));
    assert_eq!(s.float("use_normal_map"), Some(0.0));
    assert_eq!(s.float("mult_r"), None);
    assert_eq!(s.textures, vec![("tx_diffuse", "road.dds".to_owned())]);
    assert!(s.ignored.is_empty());
    assert_eq!(s.emissive, [0.0; 3]);
}

#[test]
fn a_multimap_material_binds_its_normal_maps_and_detail() {
    // Mugello's ksPerPixelMultiMap: normal map flag on, detail tiling read, damage ignored.
    let m = material(
        "ksPerPixelMultiMap",
        &[
            ("useDetail", 1.0),
            ("detailUVMultiplier", 8.0),
            ("damageZones", 0.0),
        ],
        &[
            ("txDiffuse", "d"),
            ("txNormal", "n"),
            ("txMaps", "m"),
            ("txDetail", "x"),
        ],
    );
    let s = shading_of(&m);
    assert_eq!(s.float("use_normal_map"), Some(1.0));
    assert_eq!(s.float("detail_uv_multiplier"), Some(8.0));
    let bound: Vec<&str> = s.textures.iter().map(|(u, _)| *u).collect();
    assert_eq!(bound, ["tx_diffuse", "tx_normal", "tx_maps", "tx_detail"]);
    assert_eq!(s.ignored, ["damageZones"]);
}

#[test]
fn a_multilayer_material_reads_its_layers_and_reports_what_it_skips() {
    // ksMultilayer_fresnel_nm (Mugello's road): layer tiling, the fresnel highlight and
    // the detail normal map are read; an unknown property is reported.
    let m = material(
        "ksMultilayer_fresnel_nm",
        &[
            ("multR", 2.0),
            ("magicMult", 1.2),
            ("tarmacSpecularMultiplier", 2.5),
            ("boh", 0.0),
        ],
        &[
            ("txDiffuse", "d"),
            ("txMask", "k"),
            ("txDetailR", "r"),
            ("txDetailNM", "nm"),
        ],
    );
    let s = shading_of(&m);
    assert_eq!(s.variant.family, ShaderFamily::Multilayer);
    assert_eq!(s.float("mult_r"), Some(2.0));
    assert_eq!(s.float("mult_g"), Some(1.0));
    assert_eq!(s.float("magic_mult"), Some(1.2));
    assert_eq!(s.float("tarmac_specular_multiplier"), Some(2.5));
    assert_eq!(s.float("detail_nm_mult"), Some(0.0));
    assert_eq!(s.float("use_normal_map"), Some(0.0));
    assert_eq!(s.float("use_detail_normal_map"), Some(1.0));
    assert_eq!(s.float("use_fresnel_specular"), Some(1.0));
    assert_eq!(s.textures.len(), 4);
    assert_eq!(s.textures[3], ("tx_detail_nm", "nm".to_owned()));
    assert_eq!(s.ignored, ["boh"]);
}

#[test]
fn an_nm_detail_material_binds_its_detail_normal_map() {
    // Mugello's gravel (ksPerPixelMultiMap_NMDetail): detail normal map and its blend read.
    let m = material(
        "ksPerPixelMultiMap_NMDetail",
        &[("useDetail", 1.0), ("detailNormalBlend", 1.5)],
        &[
            ("txDiffuse", "d"),
            ("txNormal", "n"),
            ("txNormalDetail", "dn"),
        ],
    );
    let s = shading_of(&m);
    assert_eq!(s.float("detail_normal_blend"), Some(1.5));
    assert_eq!(s.float("use_detail_normal_map"), Some(1.0));
    assert_eq!(s.float("use_fresnel_specular"), Some(0.0));
    assert_eq!(s.textures[2], ("tx_normal_detail", "dn".to_owned()));
    // A family that has no row for a sampler does not switch on for it.
    let wrong = material("ksPerPixel", &[], &[("txDetailNM", "x")]);
    assert_eq!(shading_of(&wrong).float("use_detail_normal_map"), Some(0.0));
    assert_eq!(shading_of(&wrong).ignored, ["txDetailNM"]);
}

#[test]
fn emissive_comes_from_the_vector_or_the_scalar() {
    // A vec3 wins; a file that only stores the scalar lights all three channels.
    let mut vector = MaterialProperty::scalar("ksEmissive", 0.0);
    vector.v3 = [1.0, 0.5, 0.25];
    assert_eq!(emissive_of(&vector), [1.0, 0.5, 0.25]);
    assert_eq!(
        emissive_of(&MaterialProperty::scalar("ksEmissive", 0.3)),
        [0.3; 3]
    );
    let mut m = material("ksPerPixel", &[], &[]);
    m.properties.push(vector);
    assert_eq!(shading_of(&m).emissive, [1.0, 0.5, 0.25]);
}

#[test]
fn surfaces_shade_as_they_export() {
    // The road is a little shiny and samples the asphalt; the pit lane shares it; grass is matte.
    let (road, texture) = surface_shading(Surface::Road);
    assert_eq!(texture, SurfaceTexture::Road);
    assert_eq!(road.float("ks_specular"), Some(0.1));
    // The road is multilayer: a macro, a mask, four asphalt detail layers and a detail normal.
    let texture_of = |key: &str| {
        road.textures
            .iter()
            .find(|(name, _)| *name == key)
            .map(|(_, file)| file.clone())
    };
    assert_eq!(texture_of("tx_diffuse").as_deref(), Some("road_macro.dds"));
    assert_eq!(texture_of("tx_mask").as_deref(), Some("road_mask.dds"));
    assert_eq!(texture_of("tx_detail_r").as_deref(), Some("road.dds"));
    assert_eq!(texture_of("tx_detail_nm").as_deref(), Some("road_nm.dds"));
    assert_eq!(road.float("use_fresnel_specular"), Some(1.0));
    assert_eq!(surface_shading(Surface::Pit).1, SurfaceTexture::Road);
    let (grass, texture) = surface_shading(Surface::Grass);
    assert_eq!(
        (grass.float("ks_specular"), texture),
        (Some(0.0), SurfaceTexture::Grass)
    );
    assert!(road.ignored.is_empty() && grass.ignored.is_empty());
}

#[test]
fn the_photo_land_gives_each_detail_layer_its_own_texture() {
    // Grass, dirt, scrub and gravel in the mask's order; everything else as the plain land.
    let photo = photo_land_shading();
    let texture_of = |s: &TrackShading, key: &str| {
        s.textures
            .iter()
            .find(|(name, _)| *name == key)
            .map(|(_, file)| file.clone())
    };
    let names: Vec<_> = ["tx_detail_r", "tx_detail_g", "tx_detail_b", "tx_detail_a"]
        .iter()
        .map(|k| texture_of(&photo, k).unwrap())
        .collect();
    assert_eq!(
        names,
        [
            "grass.dds",
            "land_dirt.dds",
            "land_scrub.dds",
            "land_gravel.dds"
        ]
    );
    let (plain, _) = surface_shading(Surface::Grass);
    assert_eq!(
        texture_of(&plain, "tx_detail_g").as_deref(),
        Some("grass.dds")
    );
    assert_eq!(texture_of(&photo, "tx_mask"), texture_of(&plain, "tx_mask"));
    assert!(photo.ignored.is_empty());
}
