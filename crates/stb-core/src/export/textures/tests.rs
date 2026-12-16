//! Unit tests for the export's surface texture cache.

use super::{
    MAX_CACHED_SIDE, SurfaceTexture, encoded, is_cached, prepare_textures, surface_texture,
};
use crate::texture::{DdsFormat, asphalt, decode_dds, encode_dds_as};

// Each test uses its own sides, so tests running at once in one process never
// replace each other's cache entries.

#[test]
fn a_cached_texture_is_the_same_bytes_made_once() {
    let first = encoded(SurfaceTexture::Gravel, 16);
    assert!(is_cached(SurfaceTexture::Gravel, 16));
    let again = encoded(SurfaceTexture::Gravel, 16);
    assert!(std::sync::Arc::ptr_eq(&first, &again));
    let made = SurfaceTexture::Gravel.image(16);
    assert_eq!(
        &*first,
        encode_dds_as(&made, DdsFormat::Bc3).unwrap().as_slice()
    );
}

#[test]
fn a_new_size_replaces_the_kept_one() {
    let small = encoded(SurfaceTexture::Sand, 8);
    let larger = encoded(SurfaceTexture::Sand, 32);
    assert!(is_cached(SurfaceTexture::Sand, 32) && !is_cached(SurfaceTexture::Sand, 8));
    assert_ne!(small.len(), larger.len());
    assert_eq!(decode_dds(&larger).unwrap().0.width(), 32);
}

#[test]
fn very_large_textures_are_not_kept() {
    let side = MAX_CACHED_SIDE * 2;
    let bytes = encoded(SurfaceTexture::Runoff, side);
    assert!(!is_cached(SurfaceTexture::Runoff, side));
    assert_eq!(decode_dds(&bytes).unwrap().0.width(), side);
}

#[test]
fn a_kn5_texture_carries_the_kind_name_and_bytes() {
    let texture = surface_texture(SurfaceTexture::Road, 4);
    assert_eq!(texture.kind, 1);
    assert_eq!(texture.name, "road.dds");
    assert_eq!(
        texture.data,
        encode_dds_as(&asphalt(4), DdsFormat::Bc1).unwrap()
    );
}

#[test]
fn layer_textures_carry_their_kinds() {
    // Every layer is the kind of the same name, made for the export's side.
    let layers = super::layer_textures(12);
    let names = SurfaceTexture::layer_names();
    assert_eq!(layers.names(), names);
    assert_eq!(
        layers.road_mask.data,
        encoded(SurfaceTexture::RoadMask, 12).to_vec()
    );
    assert_eq!(decode_dds(&layers.area_maps.data).unwrap().0.width(), 4);
}

#[test]
fn prepare_textures_makes_the_kinds_asked_for_and_skips_sides_too_large_to_keep() {
    // Kinds no other test here checks the cache of (tests share it). Another export
    // may still replace a slot, so each kind is checked to read back as its own
    // encoding, not to still be kept.
    let kinds = [
        SurfaceTexture::RoadMacro,
        SurfaceTexture::AreaGrain,
        SurfaceTexture::Kerb,
    ];
    prepare_textures(&kinds, 28);
    for kind in kinds {
        let made = kind.image(kind.side_for(28));
        let expected = encode_dds_as(&made, kind.format()).unwrap();
        assert_eq!(&*encoded(kind, 28), expected.as_slice(), "{kind:?}");
    }
    // A side too large to keep is never cached.
    let huge = MAX_CACHED_SIDE * 2;
    prepare_textures(&kinds, huge);
    assert!(!is_cached(SurfaceTexture::RoadMacro, huge));
}
