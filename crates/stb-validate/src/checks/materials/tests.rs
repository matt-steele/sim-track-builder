//! Unit tests for the parent module.
use super::*;
use crate::testing::{Fixture, mentions};
use stb_core::kn5::{MaterialProperty, Sampler};

/// A material using `shader` with the given scalar properties and samplers.
fn material(shader: &str, props: &[(&str, f32)], samplers: &[&str]) -> Material {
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
            .zip(0..)
            .map(|(n, slot)| Sampler {
                name: (*n).into(),
                slot,
                texture: "t.dds".into(),
            })
            .collect(),
    }
}

#[test]
fn the_exported_oval_passes() {
    // Our multilayer road and grass and the areas' NMDetail bind everything.
    assert_eq!(Fixture::oval("oval").run(&Materials), Vec::<String>::new());
}

#[test]
fn a_property_reads_its_scalar() {
    // Present properties give their value; absent ones give none.
    let m = material("ksPerPixel", &[("ksDiffuse", 0.4)], &[]);
    assert_eq!(property(&m, "ksDiffuse"), Some(0.4));
    assert_eq!(property(&m, "ksAmbient"), None);
}

#[test]
fn needed_samplers_follow_the_shader_and_its_switches() {
    // Plain shaders need none of these; multilayer needs six; the switches add more.
    assert!(needed_samplers(&material("ksPerPixel", &[], &[])).is_empty());
    assert_eq!(
        needed_samplers(&material("ksMultilayer", &[], &[])).len(),
        6
    );
    let off = material(FRESNEL_NM_SHADER, &[(DETAIL_NM_MULT, 0.0)], &[]);
    assert!(!needed_samplers(&off).contains(&DETAIL_NM_SAMPLER));
    let on = material(FRESNEL_NM_SHADER, &[(DETAIL_NM_MULT, 4.0)], &[]);
    assert!(needed_samplers(&on).contains(&DETAIL_NM_SAMPLER));
    let detail = material(NM_DETAIL_SHADER, &[(USE_DETAIL, 1.0)], &[]);
    assert_eq!(needed_samplers(&detail), NM_DETAIL_SAMPLERS.to_vec());
    assert!(needed_samplers(&material(NM_DETAIL_SHADER, &[], &[])).is_empty());
}

#[test]
fn check_material_flags_bad_tiling_unbound_samplers_and_missing_textures() {
    // A NaN tiling is an error; an unbound layer and a missing texture are warnings.
    let kn5 = Kn5::default();
    let mut m = material(
        "ksMultilayer",
        &[("multR", f32::NAN)],
        &MULTILAYER_SAMPLERS[..5],
    );
    m.name = "road".into();
    let mut out = Vec::new();
    check_material("t.kn5", &kn5, &m, &mut out);
    let lines: Vec<String> = out.iter().map(ToString::to_string).collect();
    assert!(
        mentions(&lines, "error: t.kn5: material road: multR is NaN"),
        "{lines:?}"
    );
    assert!(mentions(&lines, "does not bind txDetailA"), "{lines:?}");
    assert!(
        mentions(&lines, "txDiffuse names missing texture t.dds"),
        "{lines:?}"
    );
}

#[test]
fn an_unbound_layer_in_an_export_is_reported() {
    // Removing the road's mask sampler from the exported model.
    let fx = Fixture::oval("oval");
    fx.edit_kn5("oval.kn5", |kn5| {
        for m in kn5
            .materials
            .iter_mut()
            .filter(|m| m.shader == FRESNEL_NM_SHADER)
        {
            m.samplers.retain(|s| s.name != "txMask");
        }
    });
    assert!(mentions(&fx.run(&Materials), "does not bind txMask"));
}
