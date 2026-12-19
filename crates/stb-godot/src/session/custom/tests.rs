//! Unit tests for the parent module.
use super::*;

/// The shared test model: a box 2 m wide, 1 m high and 3 m deep, in centimetres.
const CRATE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../stb-core/tests/fixtures/crate.fbx"
);

#[test]
fn a_model_loads_with_its_size_in_metres_and_waits_to_be_placed() {
    let mut session = Session::default();
    let loaded = session.load_custom_mesh(CRATE).unwrap();
    assert_eq!(loaded.file_name, "crate.fbx");
    assert_eq!(loaded.triangles, 12);
    for (got, want) in loaded.size_m.iter().zip([2.0, 1.0, 3.0]) {
        assert!((got - want).abs() < 1e-4, "{got}");
    }
    assert!(loaded.warnings.is_empty());
    assert!(session.has_loaded_mesh());
    // Looking at it changes nothing in the track.
    assert!(session.custom_assets().is_empty() && session.structures().is_empty());
    session.drop_loaded_mesh();
    assert!(!session.has_loaded_mesh());
}

#[test]
fn placing_keeps_the_mesh_in_the_track_and_copies_share_it() {
    let mut session = Session::default();
    session.load_custom_mesh(CRATE).unwrap();
    let id = session.place_loaded_mesh([10.0, 20.0]).unwrap();
    assert!(!session.has_loaded_mesh());
    let assets = session.custom_assets();
    assert_eq!(assets.len(), 1);
    assert_eq!(
        (
            assets[0].id.as_str(),
            assets[0].name.as_str(),
            assets[0].triangles
        ),
        ("a1", "crate.fbx", 12)
    );
    let copy = session.add_custom_at("a1", [30.0, 20.0]).unwrap();
    assert_ne!(id, copy);
    assert_eq!(session.custom_assets().len(), 1);
    let views = session.structures();
    assert_eq!((views[0].kind, views[1].category), ("custom", "custom"));
    assert_eq!(views[0].asset.as_deref(), Some("a1"));
}

#[test]
fn nothing_loaded_or_an_unknown_mesh_is_refused() {
    let mut session = Session::default();
    assert!(
        session
            .place_loaded_mesh([0.0, 0.0])
            .unwrap_err()
            .contains("no mesh")
    );
    assert!(session.add_custom_at("a9", [0.0, 0.0]).is_err());
    session.load_custom_mesh(CRATE).unwrap();
    assert!(session.place_loaded_mesh([f64::NAN, 0.0]).is_err());
    // A refused placing keeps the mesh loaded to try again.
    assert!(session.has_loaded_mesh());
}

#[test]
fn bad_files_say_why_and_keep_what_was_loaded() {
    let mut session = Session::default();
    session.load_custom_mesh(CRATE).unwrap();
    assert!(
        session
            .load_custom_mesh("/no/such/file.fbx")
            .unwrap_err()
            .contains("cannot open")
    );
    let dir = tempfile::tempdir().unwrap();
    assert!(
        session
            .load_custom_mesh(dir.path().to_str().unwrap())
            .unwrap_err()
            .contains("ordinary")
    );
    let obj = dir.path().join("a.obj");
    std::fs::write(&obj, b"v 0 0 0").unwrap();
    assert!(
        session
            .load_custom_mesh(obj.to_str().unwrap())
            .unwrap_err()
            .contains(".obj")
    );
    let junk = dir.path().join("junk.fbx");
    std::fs::write(&junk, b"nonsense").unwrap();
    assert!(session.load_custom_mesh(junk.to_str().unwrap()).is_err());
    assert!(session.has_loaded_mesh());
}

#[test]
fn only_a_bare_file_name_is_read_beside_the_model() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("tex.png"), b"png").unwrap();
    assert_eq!(sibling(dir.path(), "tex.png"), Some(b"png".to_vec()));
    // Folders in the name are dropped, so a model cannot reach outside its folder.
    assert_eq!(
        sibling(dir.path(), "../../etc/tex.png"),
        Some(b"png".to_vec())
    );
    assert_eq!(sibling(dir.path(), "missing.png"), None);
    assert_eq!(sibling(dir.path(), ""), None);
}

#[test]
fn the_chooser_lists_the_loaders_extensions() {
    assert_eq!(Session::custom_mesh_extensions(), ["fbx"]);
}

#[test]
fn a_texture_beside_the_model_is_found_and_kept() {
    // The crate with a red material whose picture sits next to the file.
    let text = std::fs::read_to_string(CRATE).unwrap();
    let text = text
        .replace(
            "  GeometryVersion: 124\n",
            "  GeometryVersion: 124\n  LayerElementMaterial: 0 {\n   Version: 101\n   Name: \"\"\n   MappingInformationType: \"AllSame\"\n   ReferenceInformationType: \"IndexToDirect\"\n   Materials: *1 {\n    a: 0\n   }\n  }\n  Layer: 0 {\n   Version: 100\n   LayerElement:  {\n    Type: \"LayerElementMaterial\"\n    TypedIndex: 0\n   }\n  }\n",
        )
        .replace(
            "}\nConnections:",
            " Material: 3000, \"Material::Red\", \"\" {\n  Version: 102\n  ShadingModel: \"phong\"\n  Properties70:  {\n  }\n }\n Texture: 4000, \"Texture::t\", \"\" {\n  Type: \"TextureVideoClip\"\n  FileName: \"C:\\\\art\\\\red.png\"\n  RelativeFilename: \"..\\\\art\\\\red.png\"\n }\n}\nConnections:",
        )
        .replace(
            " C: \"OO\",1000,2000\n",
            " C: \"OO\",1000,2000\n C: \"OO\",3000,2000\n C: \"OP\",4000,3000, \"DiffuseColor\"\n",
        );
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("box.fbx"), text).unwrap();
    let png =
        stb_core::texture::encode_png(&stb_core::texture::Image::new(2, 2, vec![90; 16]).unwrap())
            .unwrap();
    std::fs::write(dir.path().join("red.png"), png).unwrap();
    let mut session = Session::default();
    let loaded = session
        .load_custom_mesh(dir.path().join("box.fbx").to_str().unwrap())
        .unwrap();
    // The picture was found, so there is no "missing texture" warning.
    assert!(loaded.warnings.is_empty(), "{:?}", loaded.warnings);
}
