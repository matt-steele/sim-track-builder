use super::*;
use crate::testing::{Fixture, mentions, mesh};
use stb_core::kn5::Node;

#[test]
fn the_exported_oval_passes() {
    // Our own model parses, samples only embedded textures and has finite vertices.
    assert_eq!(Fixture::oval("oval").run(&Kn5Read), Vec::<String>::new());
}

#[test]
fn a_truncated_kn5_is_an_error() {
    // Cutting the file short is caught by the reader.
    let fx = Fixture::oval("oval");
    let bytes = fx.read("oval.kn5");
    fx.write("oval.kn5", &bytes[..bytes.len() / 2]);
    let found = fx.errors(&Kn5Read);
    assert!(mentions(&found, "error: oval.kn5: "), "{found:?}");
}

#[test]
fn a_missing_kn5_is_left_to_the_structure_check() {
    // Reported once, as missing, by the structure check.
    let fx = Fixture::oval("oval");
    fx.remove("oval.kn5");
    assert!(fx.run(&Kn5Read).is_empty());
}

#[test]
fn missing_textures_and_bad_vertices_are_found() {
    // A sampler naming an absent texture warns; a NaN vertex is an error.
    let fx = Fixture::oval("oval");
    fx.edit_kn5("oval.kn5", |kn5| {
        kn5.materials[0].samplers[0].texture = "gone.dds".into();
        let mut bad = mesh(1);
        bad.vertices[0].position[1] = f32::NAN;
        kn5.root.children.push(Node::mesh("broken", bad));
    });
    let found = fx.run(&Kn5Read);
    assert!(mentions(&found, "samples gone.dds, which is not embedded"));
    assert!(mentions(
        &found,
        "error: oval.kn5: mesh broken has a NaN or infinite vertex"
    ));
}

#[test]
fn a_model_without_meshes_warns() {
    // Only dummies: nothing to draw or drive on.
    let fx = Fixture::oval("oval");
    fx.edit_kn5("oval.kn5", |kn5| kn5.root.children.clear());
    assert_eq!(
        fx.run(&Kn5Read),
        vec!["warning: oval.kn5: has no meshes".to_owned()]
    );
}
