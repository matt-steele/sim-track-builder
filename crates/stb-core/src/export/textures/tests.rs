//! Unit tests for the export's surface texture cache.

use super::{MAX_CACHED_SIDE, SurfaceTexture, encoded, is_cached, surface_texture};
use crate::scene::Surface;
use crate::texture::{asphalt, decode_dds, encode_dds, grass, gravel, runoff, sand};

// Each test uses its own sides, so tests running at once in one process never
// replace each other's cache entries.

#[test]
fn each_kind_has_its_own_file_name_and_image() {
    let names: Vec<&str> = SurfaceTexture::ALL.iter().map(|k| k.file_name()).collect();
    assert_eq!(
        names,
        [
            "road.dds",
            "grass.dds",
            "runoff.dds",
            "gravel.dds",
            "sand.dds",
            "kerb.dds"
        ]
    );
    let makers = [asphalt, grass, runoff, gravel, sand];
    for (kind, make) in SurfaceTexture::ALL.into_iter().zip(makers) {
        assert_eq!(kind.image(8), make(8));
    }
    // Slots follow ALL's order.
    for (i, kind) in SurfaceTexture::ALL.into_iter().enumerate() {
        assert_eq!(kind.slot(), i);
    }
}

#[test]
fn a_cached_texture_is_the_same_bytes_made_once() {
    let first = encoded(SurfaceTexture::Gravel, 16);
    assert!(is_cached(SurfaceTexture::Gravel, 16));
    let again = encoded(SurfaceTexture::Gravel, 16);
    assert!(std::sync::Arc::ptr_eq(&first, &again));
    assert_eq!(&*first, encode_dds(&gravel(16)).as_slice());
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
    assert_eq!(texture.data, encode_dds(&asphalt(4)));
}

#[test]
fn each_surface_samples_its_own_texture() {
    // The pit lane shares the road's asphalt; every other surface has its own.
    assert_eq!(
        SurfaceTexture::for_surface(Surface::Road),
        SurfaceTexture::Road
    );
    assert_eq!(
        SurfaceTexture::for_surface(Surface::Pit),
        SurfaceTexture::Road
    );
    assert_eq!(
        SurfaceTexture::for_surface(Surface::Grass),
        SurfaceTexture::Grass
    );
    assert_eq!(
        SurfaceTexture::for_surface(Surface::Runoff),
        SurfaceTexture::Runoff
    );
    assert_eq!(
        SurfaceTexture::for_surface(Surface::Gravel),
        SurfaceTexture::Gravel
    );
    assert_eq!(
        SurfaceTexture::for_surface(Surface::Sand),
        SurfaceTexture::Sand
    );
    assert_eq!(
        SurfaceTexture::for_surface(Surface::Kerb),
        SurfaceTexture::Kerb
    );
}
