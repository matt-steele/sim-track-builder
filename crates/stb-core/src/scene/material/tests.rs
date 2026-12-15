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
    for (surface, name, specular) in cases {
        let m = surface_material(surface, "t.dds");
        assert_eq!(m.name, name, "{surface:?}");
        assert_eq!(property(&m, "ksSpecular"), specular, "{surface:?}");
        assert_eq!(m.samplers[0].texture, "t.dds");
    }
}
