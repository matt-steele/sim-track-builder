//! Unit tests for picking a shader variant.

use super::*;

/// A material with `shader`, `blend_mode` and `alpha_tested`, and nothing else.
fn material(shader: &str, blend_mode: u8, alpha_tested: bool) -> Material {
    Material {
        name: "m".into(),
        shader: shader.into(),
        blend_mode,
        alpha_tested,
        depth_mode: 0,
        properties: Vec::new(),
        samplers: Vec::new(),
    }
}

#[test]
fn multilayer_shaders_have_their_own_family_and_the_rest_are_lit() {
    // Every multilayer variant Mugello uses, then the per-pixel ones and an unknown name.
    for name in ["ksMultilayer", "ksMultilayer_fresnel_nm"] {
        assert_eq!(ShaderFamily::of(name), ShaderFamily::Multilayer, "{name}");
    }
    for name in [
        "ksPerPixel",
        "ksPerPixelAT",
        "ksPerPixelMultiMap",
        "ksFlags",
        "ksTree",
        "custom",
    ] {
        assert_eq!(ShaderFamily::of(name), ShaderFamily::Lit, "{name}");
    }
}

#[test]
fn alpha_mode_follows_blend_mode_then_the_test_flag() {
    // Blend wins, then the test flag or coverage, else opaque.
    assert_eq!(
        AlphaMode::of(&material("ksPerPixel", 0, false)),
        AlphaMode::Opaque
    );
    assert_eq!(
        AlphaMode::of(&material("ksPerPixelAT", 0, true)),
        AlphaMode::Cutout
    );
    assert_eq!(
        AlphaMode::of(&material("ksPerPixel", 2, false)),
        AlphaMode::Cutout
    );
    assert_eq!(
        AlphaMode::of(&material("ksPerPixelAlpha", 1, true)),
        AlphaMode::Blend
    );
}

#[test]
fn each_variant_has_its_own_shader_file() {
    // Opaque has no suffix; the other modes add theirs to the family's stem.
    let path =
        |shader, blend, test| ShaderVariant::of(&material(shader, blend, test)).resource_path();
    assert_eq!(
        path("ksPerPixel", 0, false),
        "res://shaders/track_lit.gdshader"
    );
    assert_eq!(
        path("ksPerPixelAT", 0, true),
        "res://shaders/track_lit_cutout.gdshader"
    );
    assert_eq!(
        path("ksPerPixelAlpha", 1, false),
        "res://shaders/track_lit_blend.gdshader"
    );
    assert_eq!(
        path("ksMultilayer", 0, false),
        "res://shaders/track_multilayer.gdshader"
    );
}
