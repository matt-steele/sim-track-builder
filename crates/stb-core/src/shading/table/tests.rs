//! Unit tests for the mapping tables.

use std::collections::HashSet;

use super::*;

#[test]
fn each_family_reads_the_common_properties_then_its_own() {
    // Lit adds alpha and detail; multilayer adds the layer tiling and magicMult.
    let lit: Vec<&str> = properties(ShaderFamily::Lit).iter().map(|r| r.ac).collect();
    assert_eq!(lit.len(), COMMON_PROPERTIES.len() + LIT_PROPERTIES.len());
    assert_eq!(lit[0], "ksAmbient");
    assert!(lit.contains(&"detailUVMultiplier"));
    let multi: Vec<&str> = properties(ShaderFamily::Multilayer)
        .iter()
        .map(|r| r.ac)
        .collect();
    assert!(multi.contains(&"magicMult") && !multi.contains(&"useDetail"));
}

#[test]
fn uniform_names_are_unique_within_a_family() {
    // Two AC names feeding one uniform would make one of them silently win.
    for family in [ShaderFamily::Lit, ShaderFamily::Multilayer] {
        let mut seen = HashSet::new();
        let props = properties(family);
        let names = props.iter().map(|r| r.uniform);
        let textures = samplers(family).iter().map(|r| r.uniform);
        for name in names.chain(textures).chain([
            EMISSIVE_UNIFORM,
            NORMAL_MAP_FLAG,
            DETAIL_NORMAL_FLAG,
            FRESNEL_SPECULAR_FLAG,
        ]) {
            assert!(seen.insert(name), "{family:?} repeats {name}");
        }
    }
}

#[test]
fn samplers_bind_the_diffuse_texture_in_both_families() {
    // Both start with the diffuse map; only lit has a normal map, only multilayer a mask.
    for family in [ShaderFamily::Lit, ShaderFamily::Multilayer] {
        assert_eq!(samplers(family)[0], tex("txDiffuse", "tx_diffuse"));
    }
    assert!(
        samplers(ShaderFamily::Lit)
            .iter()
            .any(|r| r.ac == NORMAL_SAMPLER)
    );
    assert!(
        samplers(ShaderFamily::Multilayer)
            .iter()
            .any(|r| r.ac == "txMask")
    );
}

#[test]
fn row_helpers_keep_their_fields() {
    // The shorthands only package their arguments.
    assert_eq!(
        prop("a", "b", 2.0),
        PropertyRow {
            ac: "a",
            uniform: "b",
            default: 2.0
        }
    );
    assert_eq!(
        tex("c", "d"),
        SamplerRow {
            ac: "c",
            uniform: "d"
        }
    );
}

#[test]
fn each_family_has_its_detail_normal_sampler() {
    // NMDetail's txNormalDetail is a lit sampler; txDetailNM is a multilayer one.
    let has = |family, name: &str| samplers(family).iter().any(|r| r.ac == name);
    assert!(has(ShaderFamily::Lit, DETAIL_NORMAL_SAMPLERS[0]));
    assert!(has(ShaderFamily::Multilayer, DETAIL_NORMAL_SAMPLERS[1]));
    assert!(!has(ShaderFamily::Lit, DETAIL_NORMAL_SAMPLERS[1]));
}
