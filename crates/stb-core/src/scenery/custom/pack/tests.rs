//! Unit tests for the parent module.
use super::*;
use crate::scenery::custom::mesh::tests::triangle;

#[test]
fn a_mesh_round_trips_exactly() {
    let mut mesh = triangle();
    mesh.images = vec![CustomImage {
        name: "a.png".into(),
        png: vec![1, 2, 3, 255],
    }];
    mesh.materials[0].image = Some(0);
    let json = serde_json::to_string(&PackedMesh::from(&mesh)).unwrap();
    let back: PackedMesh = serde_json::from_str(&json).unwrap();
    assert_eq!(CustomMesh::try_from(back).unwrap(), mesh);
}

#[test]
fn words_pack_and_unpack() {
    let text = pack_words([1_u32, 0xDEAD_BEEF].into_iter());
    assert_eq!(unpack_words(&text).unwrap(), [1, 0xDEAD_BEEF]);
    assert!(unpack_words("!!!").is_err());
    // Three bytes are not a whole number of words.
    assert!(unpack_words(&STANDARD.encode([1, 2, 3])).is_err());
}

#[test]
fn floats_must_come_in_whole_groups() {
    let text = pack_words([1.0_f32, 2.0].into_iter().map(f32::to_bits));
    assert!(unpack_floats::<3>(&text).is_err());
    assert_eq!(unpack_floats::<2>(&text).unwrap(), [[1.0, 2.0]]);
}

#[test]
fn damaged_parts_and_images_are_refused() {
    let good = PackedMesh::from(&triangle());
    let mut bad = serde_json::to_value(&good).unwrap();
    bad["parts"][0]["indices"] = "@@".into();
    let packed: PackedMesh = serde_json::from_value(bad).unwrap();
    assert!(CustomMesh::try_from(packed).is_err());
    let mut bad = serde_json::to_value(&good).unwrap();
    bad["images"] = serde_json::json!([{ "name": "x", "png": "@@" }]);
    let packed: PackedMesh = serde_json::from_value(bad).unwrap();
    assert!(CustomMesh::try_from(packed).is_err());
}

#[test]
fn an_unchecked_mesh_is_refused() {
    let mut mesh = triangle();
    mesh.parts[0].indices[0] = 99;
    assert!(CustomMesh::try_from(PackedMesh::from(&mesh)).is_err());
}
