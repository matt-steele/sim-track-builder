//! Unit tests for the parent module.

use super::*;
use crate::texture::flatten;
use std::collections::HashSet;

/// Every pixel of `image` as RGBA.
fn pixels(image: &Image) -> Vec<[u8; 4]> {
    image
        .rgba()
        .chunks_exact(4)
        .map(|p| [p[0], p[1], p[2], p[3]])
        .collect()
}

#[test]
fn slots_follow_the_kind_order() {
    // Each kind has its own cache slot, in ALL's order.
    for (i, kind) in SurfaceTexture::ALL.into_iter().enumerate() {
        assert_eq!(kind.slot(), i);
    }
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

#[test]
fn every_kind_has_its_own_dds_file_name() {
    // Sixteen distinct names, all `.dds`.
    let names: HashSet<&str> = SurfaceTexture::ALL.iter().map(|k| k.file_name()).collect();
    assert_eq!(names.len(), SurfaceTexture::ALL.len());
    assert!(names.iter().all(|n| {
        std::path::Path::new(n)
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("dds"))
    }));
    assert_eq!(SurfaceTexture::RoadNormal.file_name(), "road_nm.dds");
}

#[test]
fn alpha_kinds_are_bc3_colour_kinds_bc1_and_the_kerb_uncompressed() {
    // BC3 wherever alpha means something.
    use SurfaceTexture as K;
    assert_eq!(K::Kerb.format(), DdsFormat::Bgra8);
    for kind in [
        K::Runoff,
        K::Gravel,
        K::Sand,
        K::RoadMacro,
        K::RoadMask,
        K::LandMask,
    ] {
        assert_eq!(kind.format(), DdsFormat::Bc3, "{kind:?}");
    }
    for kind in [
        K::Road,
        K::Grass,
        K::RoadNormal,
        K::LandMacro,
        K::GrassNormal,
        K::AreaGrain,
    ] {
        assert_eq!(kind.format(), DdsFormat::Bc1, "{kind:?}");
    }
}

#[test]
fn sides_round_up_to_whole_blocks_and_plain_fills_are_one_block() {
    // A 10 px export makes compressed kinds at 12; the kerb keeps 10; fills are 4.
    assert_eq!(SurfaceTexture::Road.side_for(10), 12);
    assert_eq!(SurfaceTexture::Road.side_for(0), 4);
    assert_eq!(SurfaceTexture::Kerb.side_for(10), 10);
    assert_eq!(SurfaceTexture::AreaNormal.side_for(512), PLAIN_SIDE);
    assert_eq!(SurfaceTexture::AreaMaps.side_for(512), PLAIN_SIDE);
}

#[test]
fn the_land_macro_is_slow_drift_at_its_own_side_not_a_flat_fill() {
    // T-235: the land's macro is made at DRIFT_SIDE whatever the export's side, only
    // darkens, and is not one flat colour (a flat macro would let the detail's repeat show).
    assert_eq!(SurfaceTexture::LandMacro.side_for(4), DRIFT_SIDE);
    assert_eq!(SurfaceTexture::LandMacro.side_for(2048), DRIFT_SIDE);
    let image = SurfaceTexture::LandMacro.image(16);
    let greens: Vec<u8> = pixels(&image).iter().map(|p| p[1]).collect();
    assert!(greens.iter().max() > greens.iter().min());
    assert!(pixels(&image).iter().all(|p| p[3] == u8::MAX));
}

#[test]
fn layer_images_are_neutral_until_slice_two_paints_them() {
    // Macros are white, masks pick layer R only, fills hold their value.
    let all = |kind: SurfaceTexture, v: [u8; 4]| pixels(&kind.image(4)).iter().all(|p| *p == v);
    assert!(all(SurfaceTexture::RoadMacro, NEUTRAL_MACRO));
    assert!(all(SurfaceTexture::RoadMask, FIRST_LAYER_MASK));
    assert!(all(SurfaceTexture::LandMask, FIRST_LAYER_MASK));
    assert!(all(SurfaceTexture::AreaNormal, FLAT_NORMAL));
    assert!(all(SurfaceTexture::AreaMaps, AREA_MAPS));
}

#[test]
fn area_diffuses_carry_half_grain_alpha_and_normals_come_from_their_detail() {
    // The areas' alpha shows half grain; each detail normal is its detail's slope.
    for kind in [
        SurfaceTexture::Runoff,
        SurfaceTexture::Gravel,
        SurfaceTexture::Sand,
    ] {
        assert!(
            pixels(&kind.image(8))
                .iter()
                .all(|p| p[3] == AREA_DIFFUSE_ALPHA)
        );
    }
    let strength = DETAIL_NORMAL_STRENGTH;
    assert_eq!(
        SurfaceTexture::RoadNormal.image(8),
        normal_map(&LibraryTexture::Asphalt.square(8), strength)
    );
    assert_eq!(
        SurfaceTexture::GrassNormal.image(8),
        normal_map(&flatten(&LibraryTexture::Grass.square(8)), strength)
    );
    assert_eq!(
        SurfaceTexture::AreaGrainNormal.image(8),
        normal_map(&grain(8), strength)
    );
    assert_eq!(SurfaceTexture::AreaGrain.image(8), grain(8));
    assert_eq!(SurfaceTexture::Kerb.image(8), kerb(8));
    assert_eq!(
        SurfaceTexture::Road.image(8),
        LibraryTexture::Asphalt.square(8)
    );
}

#[test]
fn layer_names_are_the_layer_kinds_file_names() {
    // Each name is its kind's file.
    let n = SurfaceTexture::layer_names();
    assert_eq!(n.road_macro, "road_macro.dds");
    assert_eq!(n.road_mask, "road_mask.dds");
    assert_eq!(n.road_normal, "road_nm.dds");
    assert_eq!(n.land_macro, "land_macro.dds");
    assert_eq!(n.land_mask, "land_mask.dds");
    assert_eq!(n.grass_normal, "grass_nm.dds");
    assert_eq!(n.area_grain, "area_grain.dds");
    assert_eq!(n.area_grain_normal, "area_grain_nm.dds");
    assert_eq!(n.area_normal, "area_flat_nm.dds");
    assert_eq!(n.area_maps, "area_maps.dds");
}

#[test]
fn only_the_grass_kinds_follow_the_ground_material() {
    use crate::texture::{GroundMaterial, LibraryTexture};
    for kind in SurfaceTexture::ALL {
        let followed = matches!(kind, SurfaceTexture::Grass | SurfaceTexture::GrassNormal);
        let expected = if followed {
            GroundMaterial::Scrub
        } else {
            GroundMaterial::Lawn
        };
        assert_eq!(
            kind.ground_for(GroundMaterial::Scrub.into()),
            expected.into(),
            "{kind:?}"
        );
    }
    assert_eq!(
        SurfaceTexture::Grass.image_for(8, GroundMaterial::DryDirt.into()),
        flatten(&LibraryTexture::DryDirt.square(8))
    );
    assert_eq!(
        SurfaceTexture::Road.image_for(8, GroundMaterial::DryDirt.into()),
        SurfaceTexture::Road.image(8)
    );
}
