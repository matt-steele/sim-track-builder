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
    // Without a photo the land's macro is the plain one-block fill; with one it is the
    // photo at twice the side, so it is far bigger.
    let (plain, photographed) = (macro_for(None), macro_for(Some(photo())));
    assert_eq!(plain.name, photographed.name);
    assert!(photographed.data.len() > plain.data.len());
}

#[test]
fn the_photo_is_laid_over_the_square_round_the_road() {
    // The layers' macro is the photo laid over `land_plan` of the road's frames.
    let line = line();
    let expected = crate::export::land_macro(&photo(), &land_plan(line.frames()), 16);
    assert_eq!(macro_for(Some(photo())), expected);
}
