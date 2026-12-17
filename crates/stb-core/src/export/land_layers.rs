//! The export's layer textures with the site photo on the land (T-218, T-241).
//!
//! With a photo the land's colour is the photo and nothing else: its detail layers are
//! picked by what the photo shows, through the land's mask (see [`crate::site_photo`]).

use super::ExportSpec;
use super::textures::{SurfaceTexture, layer_textures_for};
use crate::kn5::Texture;
use crate::scene::{LayerTextures, land_plan};
use crate::site_photo::{LandClass, class_mask, detail_side, macro_side, mask_side};
use crate::texture::{Image, encode_dds_as};
use crate::track::Centreline;

/// The texture kind AC writes for ordinary diffuse maps.
const TEXTURE_KIND: i32 = 1;
/// The classes whose detail is an extra layer: all but the grass, which is the land's
/// own detail texture.
const EXTRA_CLASSES: [LandClass; 3] = [LandClass::DryDirt, LandClass::Scrub, LandClass::Gravel];

/// The layer textures of an export of `side` pixels: the surface textures on the
/// track's ground, and when it has a site photo (T-218) the land's macro made from it
/// over the land's square round `line`, the mask that picks each place's detail by the
/// photo's colour and the extra detail layers (T-241).
pub(super) fn land_layers(
    line: &Centreline,
    spec: &ExportSpec,
    side: u32,
    road_macro: Texture,
) -> LayerTextures {
    // Step 1: the surface textures, then the photo's over the land's.
    let mut layers = layer_textures_for(side, road_macro, spec.ground_material);
    if let Some(photo) = &spec.land_photo {
        let colour = photo.macro_image(&land_plan(line.frames()), macro_side(side), line.frames());
        let mask = class_mask(&colour, mask_side(colour.width()));
        layers.land_macro = encode(SurfaceTexture::LandMacro, &colour);
        layers.land_mask = encode(SurfaceTexture::LandMask, &mask);
        layers.land_details = Some(extra_details(side));
    }
    layers
}

/// `image` as the texture file of `kind`, in its format.
///
/// # Panics
///
/// Never: the sides come from [`macro_side`], [`mask_side`] and [`detail_side`], which
/// give whole compression blocks.
fn encode(kind: SurfaceTexture, image: &Image) -> Texture {
    Texture {
        kind: TEXTURE_KIND,
        name: kind.file_name().to_owned(),
        data: encode_dds_as(image, kind.format()).expect("sides are whole blocks"),
    }
}

/// The three extra detail layers of an export of `side` pixels (dry dirt, scrub, gravel),
/// each made on its own thread: they are the slowest part of a photo's export.
///
/// # Panics
///
/// Never: the sides are whole blocks, and a detail's thread does not panic.
fn extra_details(side: u32) -> [Texture; 3] {
    std::thread::scope(|scope| {
        let made = EXTRA_CLASSES.map(|class| {
            scope.spawn(move || Texture {
                kind: TEXTURE_KIND,
                name: class.detail_file().to_owned(),
                data: encode_dds_as(
                    &class.detail(detail_side(side)),
                    SurfaceTexture::Grass.format(),
                )
                .expect("detail_side gives whole blocks"),
            })
        });
        made.map(|handle| handle.join().expect("a detail thread does not panic"))
    })
}

#[cfg(test)]
mod tests;
