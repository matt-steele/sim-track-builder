//! Unit tests for the parent module.
use super::*;

#[test]
fn all_lists_every_layer_in_kn5_order() {
    // The sample's names run layer0 to layer9 in field order.
    let layers = LayerTextures::sample();
    let names: Vec<&str> = layers.all().iter().map(|t| t.name.as_str()).collect();
    let expected: Vec<String> = (0..10).map(|n| format!("layer{n}.dds")).collect();
    assert_eq!(names, expected);
}

#[test]
fn names_borrow_each_layers_name() {
    // Each name field matches its texture.
    let layers = LayerTextures::sample();
    let n = layers.names();
    assert_eq!(
        [
            n.road_macro,
            n.road_mask,
            n.road_normal,
            n.land_macro,
            n.land_mask,
            n.grass_normal,
            n.area_grain,
            n.area_grain_normal,
            n.area_normal,
            n.area_maps,
        ],
        layers.all().map(|t| t.name.as_str())
    );
}

#[test]
fn the_sample_holds_one_byte_textures() {
    // Placeholders for tests that do not look at the images.
    let layers = LayerTextures::sample();
    assert!(
        layers
            .all()
            .iter()
            .all(|t| t.data == vec![0] && t.kind == 1)
    );
}

#[test]
fn into_array_moves_every_layer_in_the_same_order() {
    // The owned textures match the borrowed list.
    let layers = LayerTextures::sample();
    let expected: Vec<Texture> = layers.all().into_iter().cloned().collect();
    assert_eq!(layers.into_array().to_vec(), expected);
}
