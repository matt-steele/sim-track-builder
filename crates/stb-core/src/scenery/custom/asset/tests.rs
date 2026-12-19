//! Unit tests for the parent module.
use super::*;
use crate::scenery::custom::mesh::tests::triangle;

/// An asset holding the test triangle.
fn asset() -> CustomAsset {
    CustomAsset {
        id: "a1".into(),
        mesh: Arc::new(triangle()),
    }
}

#[test]
fn an_asset_saves_and_reads_back_whole() {
    let json = serde_json::to_value(asset()).unwrap();
    assert_eq!(json["id"], "a1");
    assert!(json["positions"].is_string());
    let back: CustomAsset = serde_json::from_value(json).unwrap();
    assert_eq!(back, asset());
}

#[test]
fn a_damaged_asset_does_not_read() {
    let mut json = serde_json::to_value(asset()).unwrap();
    json["normals"] = "AAAA".into();
    assert!(serde_json::from_value::<CustomAsset>(json).is_err());
}

#[test]
fn cloning_shares_the_mesh() {
    let a = asset();
    let b = a.clone();
    assert!(Arc::ptr_eq(&a.mesh, &b.mesh));
}

#[test]
fn equality_is_by_id_and_mesh() {
    let a = asset();
    let mut other = asset();
    other.mesh = Arc::new((*a.mesh).clone());
    assert_eq!(a, other);
    other.id = "a2".into();
    assert_ne!(a, other);
    let mut changed = asset();
    Arc::make_mut(&mut changed.mesh).name = "other".into();
    assert_ne!(a, changed);
}
