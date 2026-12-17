//! The export's procedural surface textures, encoded once and reused (T-029, MESH-5).
//!
//! The road, grass and area textures depend only on their kind and size, yet making
//! and encoding them was about a tenth of every export. Live re-export runs after
//! each edit, so each texture is now built on first use and its DDS bytes are kept
//! for the next export of the same size.
//!
//! Memory stays bounded: one entry per kind (a new size replaces the old one), and
//! sides above [`MAX_CACHED_SIDE`] are built every time instead of kept.

use std::sync::{Arc, Mutex, PoisonError};

mod kinds;

pub use kinds::SurfaceTexture;

use super::error::ExportError;
use crate::acdata::AiParams;
use crate::kerb::{KerbBands, KerbColours};
use crate::kn5::Texture;
use crate::mesh::PlanFrame;
use crate::scene::{LayerTextures, TextureLayout};
use crate::site_photo::{SitePhoto, macro_side as land_macro_side};
use crate::texture::{GroundMaterial, encode_dds_as, kerb_atlas};
use crate::track::{Centreline, Frame};
use crate::wear::{macro_side, road_wear};

/// Largest texture side kept between exports, pixels: the sixteen kinds at 1,024 px,
/// mostly block compressed, are about 20 MB with their mip maps.
pub const MAX_CACHED_SIDE: u32 = 1024;
/// The texture kind AC writes for ordinary diffuse maps.
const TEXTURE_KIND: i32 = 1;

/// Encoded DDS bytes per kind, each with the side and ground material it was made at.
type Slots = [Option<(u32, GroundMaterial, Arc<[u8]>)>; SurfaceTexture::ALL.len()];

/// The textures kept between exports. A plain mutex: exports are few and the lock
/// is held only to read or replace one slot, never while a texture is being made.
static CACHE: Mutex<Slots> = Mutex::new([const { None }; SurfaceTexture::ALL.len()]);

/// The DDS bytes of `kind` for an export of `side` pixels with the default lawn
/// ground; see [`encoded_for`].
#[must_use]
pub fn encoded(kind: SurfaceTexture, side: u32) -> Arc<[u8]> {
    encoded_for(kind, side, GroundMaterial::default())
}

/// The DDS bytes of `kind` for an export of `side` pixels on `ground` (made at
/// [`SurfaceTexture::side_for`] in its own format), from the cache when it holds that
/// size and material. Only the grass kinds depend on `ground` (T-216).
///
/// # Panics
///
/// Never: [`SurfaceTexture::side_for`] gives block formats whole blocks.
#[must_use]
pub fn encoded_for(kind: SurfaceTexture, side: u32, ground: GroundMaterial) -> Arc<[u8]> {
    // Step 1: kinds that ignore the ground share one cache entry for every material.
    let ground = kind.ground_for(ground);
    // Step 2: a hit is a cheap clone of the shared bytes. A poisoned lock still holds
    // valid bytes (they are only ever replaced whole), so it is used as it is.
    let lookup = |slots: &Slots| match &slots[kind.slot()] {
        Some((kept, material, bytes)) if *kept == side && *material == ground => {
            Some(Arc::clone(bytes))
        }
        _ => None,
    };
    if let Some(bytes) = lookup(&CACHE.lock().unwrap_or_else(PoisonError::into_inner)) {
        return bytes;
    }
    // Step 3: make and encode it outside the lock, then keep it if it is small enough.
    let made = kind.side_for(side);
    let bytes: Arc<[u8]> = encode_dds_as(&kind.image_for(made, ground), kind.format())
        .expect("side_for gives block formats whole blocks")
        .into();
    if side <= MAX_CACHED_SIDE {
        let mut slots = CACHE.lock().unwrap_or_else(PoisonError::into_inner);
        slots[kind.slot()] = Some((side, ground, Arc::clone(&bytes)));
    }
    bytes
}

/// Makes `kinds` at `side` pixels at once, one thread each, so an export's
/// lookups are cache hits (T-029: the multilayer recipe needs sixteen textures, too
/// slow to make one after another). Kinds already kept are cheap hits; a side too
/// large to keep is left to be made where it is used.
pub fn prepare_textures(kinds: &[SurfaceTexture], side: u32) {
    prepare_textures_for(kinds, side, GroundMaterial::default());
}

/// [`prepare_textures`] on `ground` (T-216).
pub fn prepare_textures_for(kinds: &[SurfaceTexture], side: u32, ground: GroundMaterial) {
    if side > MAX_CACHED_SIDE {
        return;
    }
    std::thread::scope(|scope| {
        for &kind in kinds {
            scope.spawn(move || encoded_for(kind, side, ground));
        }
    });
}

/// The `.kn5` texture entry for `kind` at `side` pixels.
#[must_use]
pub fn surface_texture(kind: SurfaceTexture, side: u32) -> Texture {
    surface_texture_for(kind, side, GroundMaterial::default())
}

/// The `.kn5` texture entry for `kind` at `side` pixels on `ground` (T-216).
#[must_use]
pub fn surface_texture_for(kind: SurfaceTexture, side: u32, ground: GroundMaterial) -> Texture {
    Texture {
        kind: TEXTURE_KIND,
        name: kind.file_name().to_owned(),
        data: encoded_for(kind, side, ground).to_vec(),
    }
}

/// The `.kn5` kerb texture at `side` pixels for kerbs using `schemes` (T-234): one slot
/// for each colour pattern. It depends on the track, so it is made every time, not kept.
///
/// # Panics
///
/// Never: the kerb texture is uncompressed, so any side encodes.
#[must_use]
pub fn kerb_texture(side: u32, schemes: &[KerbColours]) -> Texture {
    let kind = SurfaceTexture::Kerb;
    let image = kerb_atlas(kind.side_for(side), schemes);
    Texture {
        kind: TEXTURE_KIND,
        name: kind.file_name().to_owned(),
        data: encode_dds_as(&image, kind.format())
            .expect("the kerb texture is uncompressed, so any side encodes"),
    }
}

/// The kerb texture for `kerbs`, or none when the track has no kerbs.
#[must_use]
pub fn kerb_texture_for(kerbs: &KerbBands, side: u32) -> Option<Texture> {
    (!kerbs.is_empty()).then(|| kerb_texture(side, &kerbs.schemes()))
}

/// The layer textures for an export of `side` pixels (T-165), with the road's own
/// macro texture `road_macro` (see [`road_macro`]).
#[must_use]
pub fn layer_textures(side: u32, road_macro: Texture) -> LayerTextures {
    layer_textures_for(side, road_macro, GroundMaterial::default())
}

/// [`layer_textures`] on `ground`: the land's grass detail normal follows it (T-216).
#[must_use]
pub fn layer_textures_for(side: u32, road_macro: Texture, ground: GroundMaterial) -> LayerTextures {
    let t = |kind| surface_texture_for(kind, side, ground);
    LayerTextures {
        road_macro,
        road_mask: t(SurfaceTexture::RoadMask),
        road_normal: t(SurfaceTexture::RoadNormal),
        land_macro: t(SurfaceTexture::LandMacro),
        land_mask: t(SurfaceTexture::LandMask),
        grass_normal: t(SurfaceTexture::GrassNormal),
        land_details: None,
        area_grain: t(SurfaceTexture::AreaGrain),
        area_grain_normal: t(SurfaceTexture::AreaGrainNormal),
        area_normal: t(SurfaceTexture::AreaNormal),
        area_maps: t(SurfaceTexture::AreaMaps),
    }
}

/// The road's macro texture for an export of `side` pixels (T-175): the wear along
/// `ai_line` (driven with `params`) on the lap `road`, laid out as the scene lays
/// out the lap and the pit lane `pit` (empty for none), at [`macro_side`] pixels.
/// It belongs to one track, so it is made for every export and never kept. A road
/// too wide for the atlas gets the plain macro; the scene refuses that road anyway.
///
/// # Errors
/// [`ExportError::Ai`] if the AI settings cannot sample the line.
///
/// # Panics
///
/// Never: [`macro_side`] gives whole blocks of a side an image may have.
pub fn road_macro(
    road: &Centreline,
    ai_line: &Centreline,
    pit: &[Frame],
    params: &AiParams,
    side: u32,
) -> Result<Texture, ExportError> {
    // Step 1: the scene's layout, or the plain macro without one.
    let kind = SurfaceTexture::RoadMacro;
    let Some(layout) = TextureLayout::new(road.frames(), road.length(), pit) else {
        return Ok(surface_texture(kind, side));
    };
    // Step 2: the wear painted and compressed like the plain macro.
    let image = road_wear(road, ai_line, params, &layout, macro_side(side))?;
    Ok(Texture {
        kind: TEXTURE_KIND,
        name: kind.file_name().to_owned(),
        data: encode_dds_as(&image, kind.format()).expect("macro_side gives whole blocks"),
    })
}

/// The land's macro texture for an export of `side` pixels (T-218): the site `photo`
/// laid over `frame` (the land's square, see [`TextureLayout`]) at [`land_macro_side`]
/// pixels, compressed like the plain macro, with the ground under `road` painted over
/// with the ground beside it (T-219). It belongs to one track and one photo, so it
/// is made for every export and never kept.
///
/// # Panics
///
/// Never: [`land_macro_side`] gives whole blocks of a side an image may have.
#[must_use]
pub fn land_macro(photo: &SitePhoto, frame: &PlanFrame, side: u32, road: &[Frame]) -> Texture {
    let kind = SurfaceTexture::LandMacro;
    let image = photo.macro_image(frame, land_macro_side(side), road);
    Texture {
        kind: TEXTURE_KIND,
        name: kind.file_name().to_owned(),
        data: encode_dds_as(&image, kind.format()).expect("land_macro_side gives whole blocks"),
    }
}

/// Whether the cache holds `kind` at `side` pixels (for tests).
#[cfg(test)]
fn is_cached(kind: SurfaceTexture, side: u32) -> bool {
    let slots = CACHE.lock().unwrap_or_else(PoisonError::into_inner);
    matches!(&slots[kind.slot()], Some((kept, _, _)) if *kept == side)
}

#[cfg(test)]
mod tests;
