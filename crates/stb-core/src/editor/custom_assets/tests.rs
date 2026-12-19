//! Unit tests for the parent module.
use super::*;
use crate::editor::{FileMeta, open_file};
use crate::pit::test_support::{ids, stadium_spec};
use crate::scenery::custom::{CustomMaterial, MeshPart};

/// A document holding the stadium.
fn doc() -> Document {
    Document::from_track(stadium_spec(), ids(), FileMeta::default())
}

/// A triangle mesh, two metres wide, three high and one deep.
fn mesh() -> CustomMesh {
    CustomMesh {
        name: "tri".into(),
        positions: vec![[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 3.0, 1.0]],
        normals: vec![[0.0, 0.0, 1.0]; 3],
        uvs: vec![[0.0, 0.0]; 3],
        parts: vec![MeshPart {
            material: 0,
            indices: vec![0, 1, 2],
        }],
        materials: vec![CustomMaterial {
            name: "m".into(),
            colour: [1.0; 3],
            image: None,
        }],
        images: Vec::new(),
    }
}

#[test]
fn a_mesh_is_kept_and_an_item_is_placed_at_its_size() {
    let mut d = doc();
    let asset = d.import_asset(mesh()).unwrap();
    assert_eq!(asset, "a1");
    let id = d.add_custom(&asset, 5.0, 6.0).unwrap();
    let item = d.structures().iter().find(|s| s.id == id).unwrap();
    assert_eq!(item.kind, StructureKind::Custom);
    assert_eq!(item.asset.as_deref(), Some("a1"));
    assert_eq!((item.width_m, item.height_m, item.depth_m), (2.0, 3.0, 1.0));
    assert_eq!(d.import_asset(mesh()).unwrap(), "a2");
    assert!(d.asset("a2").is_some() && d.asset("a9").is_none());
}

#[test]
fn unknown_meshes_and_limits_are_refused() {
    let mut d = doc();
    assert!(d.add_custom("a9", 0.0, 0.0).is_err());
    for _ in 0..MAX_ASSETS {
        d.import_asset(mesh()).unwrap();
    }
    assert!(d.import_asset(mesh()).is_err());
    // A plain add of the custom kind has no mesh, so it is refused.
    assert!(d.add_structure(StructureKind::Custom, 0.0, 0.0).is_err());
    let asset = d.assets()[0].id.clone();
    assert!(d.add_custom(&asset, f64::NAN, 0.0).is_err());
    for _ in 0..MAX_STRUCTURES {
        let _ = d.add_custom(&asset, 0.0, 0.0);
    }
    assert!(d.add_custom(&asset, 0.0, 0.0).is_err());
}

#[test]
fn only_meshes_in_use_are_saved_and_they_read_back() {
    let mut d = doc();
    let used = d.import_asset(mesh()).unwrap();
    d.import_asset(mesh()).unwrap();
    d.add_custom(&used, 1.0, 2.0).unwrap();
    let text = d.to_file_text("t", "2026-12-19T00:00:00Z");
    let saved: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(saved["scenario"][ASSETS_FIELD].as_array().unwrap().len(), 1);
    let back = open_file(&text).unwrap();
    assert_eq!(back.assets().len(), 1);
    assert_eq!(back.structures()[0].asset.as_deref(), Some("a1"));
    // Without an item there is no field at all.
    let mut bare = doc();
    bare.import_asset(mesh()).unwrap();
    let text = bare.to_file_text("t", "2026-12-19T00:00:00Z");
    assert!(!text.contains(ASSETS_FIELD));
}

#[test]
fn an_item_whose_mesh_is_missing_is_left_out_on_open() {
    let mut d = doc();
    let asset = d.import_asset(mesh()).unwrap();
    d.add_custom(&asset, 0.0, 0.0).unwrap();
    d.add_structure(StructureKind::Cone, 3.0, 3.0).unwrap();
    let mut saved: Value = serde_json::from_str(&d.to_file_text("t", "x")).unwrap();
    saved["scenario"]
        .as_object_mut()
        .unwrap()
        .remove(ASSETS_FIELD);
    let back = open_file(&saved.to_string()).unwrap();
    assert_eq!(back.structures().len(), 1);
    assert_eq!(back.structures()[0].kind, StructureKind::Cone);
}

#[test]
fn damaged_or_repeated_meshes_stay_extras() {
    let mut extras = Map::new();
    extras.insert(ASSETS_FIELD.into(), json!([{ "id": "a1", "name": 3 }]));
    assert!(take_assets(&mut extras).is_empty());
    assert!(extras.contains_key(ASSETS_FIELD));
    let one = serde_json::to_value(CustomAsset {
        id: "a1".into(),
        mesh: Arc::new(mesh()),
    })
    .unwrap();
    extras.insert(ASSETS_FIELD.into(), json!([one.clone(), one.clone()]));
    assert!(take_assets(&mut extras).is_empty());
    extras.insert(ASSETS_FIELD.into(), json!([one]));
    assert_eq!(take_assets(&mut extras).len(), 1);
    assert!(!extras.contains_key(ASSETS_FIELD));
    assert!(take_assets(&mut Map::new()).is_empty());
}

#[test]
fn importing_and_placing_is_one_undo_step() {
    let mut editor = Editor::default();
    editor.open(doc(), 0).unwrap();
    let id = editor.add_custom_mesh(mesh(), (1.0, 2.0), 1_000).unwrap();
    assert_eq!(editor.document().assets().len(), 1);
    let again = editor.add_custom_copy("a1", (5.0, 5.0), 3_000).unwrap();
    assert_ne!(id, again);
    assert!(editor.add_custom_copy("zz", (5.0, 5.0), 4_000).is_err());
    assert!(editor.undo());
    assert_eq!(editor.document().structures().len(), 1);
    assert!(editor.undo());
    assert!(editor.document().assets().is_empty());
}

#[test]
fn changing_a_custom_items_kind_drops_its_mesh_reference() {
    let mut d = doc();
    let asset = d.import_asset(mesh()).unwrap();
    let id = d.add_custom(&asset, 0.0, 0.0).unwrap();
    d.set_structure_kind(&id, StructureKind::Building).unwrap();
    assert_eq!(d.structures()[0].asset, None);
    // And back to custom has nothing to draw, so it is refused.
    assert!(d.set_structure_kind(&id, StructureKind::Custom).is_err());
}
