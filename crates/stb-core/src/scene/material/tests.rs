//! Unit tests for material construction.

use super::*;

/// The value of the named property.
fn property(m: &Material, name: &str) -> f32 {
    m.properties.iter().find(|p| p.name == name).unwrap().value
}

#[test]
fn a_textured_material_samples_its_texture() {
    // Lighting comes from the look; the diffuse sampler is bound to slot 0.
    let m = material(&ROAD_LOOK, Some("road.dds"));
    assert_eq!((m.name.as_str(), m.shader.as_str()), ("road", "ksPerPixel"));
    assert_eq!(property(&m, "ksSpecular"), 0.1);
    assert_eq!(property(&m, "ksAmbient"), 0.6);
    assert_eq!(m.samplers.len(), 1);
    assert_eq!(
        (m.samplers[0].name.as_str(), m.samplers[0].slot),
        ("txDiffuse", 0)
    );
    assert_eq!(m.samplers[0].texture, "road.dds");
}

#[test]
fn an_untextured_material_has_no_samplers_and_grass_is_matte() {
    // Markers use no texture; grass has no specular highlight.
    let marker = material(&MARKER_LOOK, None);
    assert!(marker.samplers.is_empty());
    assert_eq!(marker.name, MARKER_MATERIAL);
    assert_eq!(property(&material(&GRASS_LOOK, None), "ksSpecular"), 0.0);
}

#[test]
fn surface_materials_use_the_exported_looks() {
    // Every surface gets the look its exported meshes use; the pit lane is road.
    let cases = [
        (Surface::Road, "road", 0.1),
        (Surface::Pit, "road", 0.1),
        (Surface::Grass, "grass", 0.0),
        (Surface::Runoff, "runoff", 0.1),
        (Surface::Gravel, "gravel", 0.0),
        (Surface::Sand, "sand", 0.0),
        (Surface::Kerb, "kerb", 0.1),
    ];
    let layers = LayerTextures::sample();
    let names = layers.names();
    for (surface, name, specular) in cases {
        let m = surface_material(surface, "t.dds", &names);
        assert_eq!(m.name, name, "{surface:?}");
        assert_eq!(property(&m, "ksSpecular"), specular, "{surface:?}");
        // The surface's own texture is the multilayer detail, or the diffuse elsewhere.
        let own = m.samplers.iter().find(|s| s.texture == "t.dds").unwrap();
        let expected = match surface {
            Surface::Road | Surface::Pit | Surface::Grass => "txDetailR",
            _ => "txDiffuse",
        };
        assert_eq!(own.name, expected, "{surface:?}");
    }
    // Road and grass are multilayer, the areas NMDetail, the kerb plain.
    let shader = |s| surface_material(s, "t.dds", &names).shader;
    assert_eq!(shader(Surface::Road), MULTILAYER_SHADER);
    assert_eq!(shader(Surface::Grass), MULTILAYER_SHADER);
    assert_eq!(shader(Surface::Sand), NM_DETAIL_SHADER);
    assert_eq!(shader(Surface::Kerb), SHADER);
    assert_eq!(
        surface_material(Surface::Road, "t.dds", &names).samplers[0].texture,
        names.road_macro
    );
    assert_eq!(
        surface_material(Surface::Grass, "t.dds", &names).samplers[1].texture,
        names.land_mask
    );
}
