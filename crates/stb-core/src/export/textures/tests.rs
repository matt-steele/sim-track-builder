//! Unit tests for the export's surface texture cache.

use super::{
    ExportError, MAX_CACHED_SIDE, SurfaceTexture, encoded, is_cached, kerb_texture,
    kerb_texture_for, prepare_textures, road_macro, surface_texture,
};
use crate::texture::{DdsFormat, decode_dds, encode_dds_as};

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
        encode_dds_as(
            &crate::texture::LibraryTexture::Asphalt.square(4),
            DdsFormat::Bc1
        )
        .unwrap()
    );
}

#[test]
fn layer_textures_carry_their_kinds() {
    // Every layer is the kind of the same name, made for the export's side.
    let layers = super::layer_textures(12, surface_texture(SurfaceTexture::RoadMacro, 12));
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

#[test]
fn the_road_macro_carries_the_wear_at_four_times_the_side() {
    // The oval driven down its centre: the macro is the road's own, darkened, and
    // compressed like the plain one; a road too wide for the atlas gets the plain one.
    use crate::acdata::AiParams;
    use crate::track::{Centreline, CentrelineSource, OvalSpec};
    let road = OvalSpec::default().centreline().unwrap();
    let params = AiParams::default();
    let texture = road_macro(&road, &road, &[], &params, 256).unwrap();
    assert_eq!(texture.name, "road_macro.dds");
    let (image, _) = decode_dds(&texture.data).unwrap();
    assert_eq!(
        DdsFormat::from_four_cc(&texture.data[84..88]),
        Some(DdsFormat::Bc3)
    );
    assert_eq!(image.width(), crate::wear::macro_side(256));
    assert!(image.rgba().chunks(4).any(|p| p[0] < u8::MAX - 20));
    let frames = road
        .frames()
        .iter()
        .map(|f| crate::track::Frame {
            half_width_left: 600.0,
            half_width_right: 600.0,
            ..*f
        })
        .collect();
    let wide = Centreline::new(frames, road.length()).unwrap();
    let plain = road_macro(&wide, &wide, &[], &params, 16).unwrap();
    assert_eq!(plain.data, encoded(SurfaceTexture::RoadMacro, 16).to_vec());
    // Bad AI settings are the export's AI error.
    let bad = AiParams {
        lateral_g: 0.0,
        ..params
    };
    assert!(matches!(
        road_macro(&road, &road, &[], &bad, 16),
        Err(ExportError::Ai(_))
    ));
}

#[test]
fn the_ground_material_picks_the_grass_and_is_cached_per_material() {
    use super::{encoded_for, layer_textures_for, prepare_textures_for, surface_texture_for};
    use crate::texture::GroundMaterial;
    // Different materials give different grass bytes, and the cache follows the choice.
    let lawn = encoded_for(SurfaceTexture::Grass, 44, GroundMaterial::Lawn.into());
    let dirt = encoded_for(SurfaceTexture::Grass, 44, GroundMaterial::DryDirt.into());
    assert_ne!(lawn, dirt);
    assert!(std::sync::Arc::ptr_eq(
        &dirt,
        &encoded_for(SurfaceTexture::Grass, 44, GroundMaterial::DryDirt.into())
    ));
    // The default wrappers are the lawn.
    assert_eq!(encoded(SurfaceTexture::Grass, 44), lawn);
    // A kind that ignores the material is the same for all of them.
    assert_eq!(
        encoded_for(SurfaceTexture::Sand, 40, GroundMaterial::Scrub.into()),
        encoded_for(SurfaceTexture::Sand, 40, GroundMaterial::Lawn.into())
    );
    // The entry keeps its file name; the layers' grass normal follows the material.
    let entry = surface_texture_for(SurfaceTexture::Grass, 44, GroundMaterial::Scrub.into());
    assert_eq!(entry.name, SurfaceTexture::Grass.file_name());
    let macro_tex = surface_texture(SurfaceTexture::RoadMacro, 44);
    let on_dirt = layer_textures_for(44, macro_tex.clone(), GroundMaterial::DryDirt.into());
    let on_lawn = layer_textures_for(44, macro_tex, GroundMaterial::Lawn.into());
    assert_ne!(on_dirt.grass_normal.data, on_lawn.grass_normal.data);
    assert_eq!(on_dirt.land_mask.data, on_lawn.land_mask.data);
    prepare_textures_for(&[SurfaceTexture::Grass], 44, GroundMaterial::Scrub.into());
    assert!(is_cached(SurfaceTexture::Grass, 44));
}

#[test]
fn the_kerb_texture_follows_the_track_s_colour_patterns() {
    use crate::kerb::KerbColours;
    let one = kerb_texture(32, &[KerbColours::default()]);
    let two = kerb_texture(
        32,
        &[
            KerbColours::default(),
            KerbColours {
                colours: vec![[250, 220, 0], [10, 10, 10]],
                band_m: 0.5,
            },
        ],
    );
    assert_eq!(one.name, "kerb.dds");
    assert_eq!(one.data.len(), two.data.len());
    assert_ne!(one.data, two.data);
}

#[test]
fn only_tracks_with_kerbs_get_a_kerb_texture() {
    use crate::kerb::KerbBands;
    assert!(kerb_texture_for(&KerbBands::default(), 32).is_none());
}

#[test]
fn the_land_macro_is_the_photo_at_the_site_photo_size() {
    use crate::mesh::PlanFrame;
    use crate::photo::Placement;
    use crate::site_photo::{SitePhoto, macro_side};
    use crate::texture::{DdsFormat, Image, dds_file_size};
    // A one-colour photo over the whole frame makes a macro of that colour.
    let image = Image::new(2, 2, [90, 120, 60, 255].repeat(4)).unwrap();
    let mut placement = Placement::starting("img-x", 1.0, None).unwrap();
    placement.width_m = 500.0;
    let photo = SitePhoto::new(std::sync::Arc::new(image), &placement);
    let frame = PlanFrame {
        min_x: -100.0,
        min_z: -100.0,
        size_m: 200.0,
    };
    let texture = super::land_macro(&photo, &frame, 16, &[]);
    assert_eq!(texture.name, "land_macro.dds");
    // It is block compressed at twice the export side, with its mip maps.
    let side = macro_side(16);
    assert_eq!(side, 32);
    assert_eq!(
        texture.data.len(),
        dds_file_size(DdsFormat::Bc1, side, side)
    );
}

#[test]
fn a_picked_colour_changes_the_grass_and_is_cached_apart_from_the_plain_ground() {
    use super::encoded_for;
    use crate::texture::{GroundLook, GroundMaterial};
    let plain = encoded_for(SurfaceTexture::Grass, 48, GroundMaterial::Tarmac.into());
    let red = GroundLook::new(GroundMaterial::Tarmac, Some([200, 30, 30]));
    let tinted = encoded_for(SurfaceTexture::Grass, 48, red);
    assert_ne!(plain, tinted);
    // Kinds that ignore the ground ignore its colour too.
    assert_eq!(
        encoded_for(SurfaceTexture::Sand, 48, red),
        encoded_for(SurfaceTexture::Sand, 48, GroundLook::default())
    );
}
