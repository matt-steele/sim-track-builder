//! Unit tests for custom items in the 3D preview.
use super::tests::session_with;
use super::*;

/// A one-triangle mesh, 2 m across and 3 m high, as a custom asset.
fn wedge_asset() -> stb_core::scenery::custom::CustomAsset {
    use stb_core::scenery::custom::{CustomAsset, CustomMaterial, CustomMesh, MeshPart};
    let mesh = CustomMesh {
        name: "wedge".into(),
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
        images: vec![],
    };
    CustomAsset {
        id: "a1".into(),
        mesh: std::sync::Arc::new(mesh),
    }
}

#[test]
fn a_custom_item_draws_its_own_triangles_and_nothing_without_its_mesh() {
    use stb_core::scenery::StructureKind;
    let mut item = Structure::new("s1", StructureKind::Custom, 100.0, 30.0);
    item.asset = Some("a1".into());
    let mut s = session_with(vec![item]);
    // Its mesh is not in the track yet: nothing to draw.
    assert!(s.wall_arrays().is_empty());
    s.set_assets(vec![wedge_asset()]);
    let walls = s.wall_arrays();
    assert_eq!(walls.len(), 1);
    assert_eq!(walls[0].kind, WallLook::Concrete);
    assert_eq!(walls[0].arrays.indices.len(), 3);
}
