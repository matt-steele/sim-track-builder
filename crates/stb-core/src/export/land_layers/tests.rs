//! Unit tests for the export's layer textures with the site photo.

use std::sync::Arc;

use super::*;
use crate::photo::Placement;
use crate::site_photo::SitePhoto;
use crate::texture::{GroundMaterial, Image};
use crate::track::{CentrelineSource, OvalSpec};

/// A made-up one-colour photo, 4 km wide so it covers the oval's square.
fn photo() -> SitePhoto {
    let image = Image::new(4, 4, [90, 120, 60, 255].repeat(16)).unwrap();
    let mut placement = Placement::starting("img-x", 1.0, None).unwrap();
    placement.width_m = 4000.0;
    SitePhoto::new(Arc::new(image), &placement)
}

/// The oval the export tests use.
fn line() -> Centreline {
    OvalSpec::default().centreline().unwrap()
}

/// The land macro the layers hold for `land_photo`, at 16 px.
fn macro_for(land_photo: Option<SitePhoto>) -> Texture {
    let spec = ExportSpec {
        ground_material: GroundMaterial::SitePhoto,
        land_photo,
        ..ExportSpec::new("t")
    };
    let plain = crate::export::surface_texture(crate::export::SurfaceTexture::RoadMacro, 16);
    land_layers(&line(), &spec, 16, plain).land_macro
}

#[test]
fn a_site_photo_gives_the_land_a_macro_of_its_own() {
    // Without a photo the land's macro is the slow colour drift; with one it is the
    // photo's own pixels, so the two differ.
    let (plain, photographed) = (macro_for(None), macro_for(Some(photo())));
    assert_eq!(plain.name, photographed.name);
    assert_ne!(plain.data, photographed.data);
}

#[test]
fn the_photo_is_laid_over_the_square_round_the_road() {
    // The layers' macro is the photo laid over `land_plan` of the road's frames.
    let line = line();
    let expected =
        crate::export::land_macro(&photo(), &land_plan(line.frames()), 16, line.frames());
    assert_eq!(macro_for(Some(photo())), expected);
}

/// The layers with a one-colour green photo, at 16 px.
fn photographed() -> LayerTextures {
    let spec = ExportSpec {
        ground_material: GroundMaterial::SitePhoto,
        land_photo: Some(photo()),
        ..ExportSpec::new("t")
    };
    let plain = crate::export::surface_texture(crate::export::SurfaceTexture::RoadMacro, 16);
    land_layers(&line(), &spec, 16, plain)
}

#[test]
fn a_site_photo_brings_three_extra_detail_layers_and_a_mask_of_its_own() {
    let layers = photographed();
    let names: Vec<&str> = layers
        .land_details
        .as_ref()
        .unwrap()
        .iter()
        .map(|t| t.name.as_str())
        .collect();
    assert_eq!(
        names,
        ["land_dirt.dds", "land_scrub.dds", "land_gravel.dds"]
    );
    // The photo's mask is bigger than the plain one-block fill.
    let plain = layer_textures_for(
        16,
        layers.road_macro.clone(),
        GroundMaterial::SitePhoto.into(),
    );
    assert_eq!(plain.land_mask.name, layers.land_mask.name);
    assert!(layers.land_mask.data.len() >= plain.land_mask.data.len());
}

#[test]
fn without_a_photo_there_are_no_extra_details() {
    let spec = ExportSpec::new("t");
    let plain = crate::export::surface_texture(crate::export::SurfaceTexture::RoadMacro, 16);
    assert!(
        land_layers(&line(), &spec, 16, plain)
            .land_details
            .is_none()
    );
}

#[test]
fn a_green_photo_picks_the_grass_layer_in_the_mask() {
    // The mask's first pixel, decoded: red (grass) is nearly all of it.
    let layers = photographed();
    let mask = crate::texture::decode_dds(&layers.land_mask.data).unwrap();
    let p = &mask.0.rgba()[..4];
    assert!(p[0] > 200, "{p:?}");
}

#[test]
fn the_photos_mask_and_details_are_the_sizes_the_budget_counts() {
    // The budget counts the mask at `mask_side` of the macro and each detail at `detail_side`.
    use crate::texture::{DdsFormat, dds_file_size};
    let layers = photographed();
    let mask = mask_side(macro_side(16));
    assert_eq!(
        layers.land_mask.data.len(),
        dds_file_size(DdsFormat::Bc3, mask, mask)
    );
    let side = detail_side(16);
    for detail in layers.land_details.as_ref().unwrap() {
        assert_eq!(detail.data.len(), dds_file_size(DdsFormat::Bc1, side, side));
    }
}
