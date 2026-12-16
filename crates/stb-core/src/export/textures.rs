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
use crate::kn5::Texture;
use crate::scene::{LayerTextures, TextureLayout};
use crate::texture::encode_dds_as;
use crate::track::{Centreline, Frame};
use crate::wear::{macro_side, road_wear};

/// Largest texture side kept between exports, pixels: the sixteen kinds at 1,024 px,
/// mostly block compressed, are about 20 MB with their mip maps.
pub const MAX_CACHED_SIDE: u32 = 1024;
/// The texture kind AC writes for ordinary diffuse maps.
const TEXTURE_KIND: i32 = 1;

/// Encoded DDS bytes per kind, each with the side it was made at.
type Slots = [Option<(u32, Arc<[u8]>)>; SurfaceTexture::ALL.len()];

/// The textures kept between exports. A plain mutex: exports are few and the lock
/// is held only to read or replace one slot, never while a texture is being made.
static CACHE: Mutex<Slots> = Mutex::new([const { None }; SurfaceTexture::ALL.len()]);

/// The DDS bytes of `kind` for an export of `side` pixels (made at
/// [`SurfaceTexture::side_for`] in its own format), from the cache when it holds that size.
///
/// # Panics
///
/// Never: [`SurfaceTexture::side_for`] gives block formats whole blocks.
#[must_use]
pub fn encoded(kind: SurfaceTexture, side: u32) -> Arc<[u8]> {
    // Step 1: a hit is a cheap clone of the shared bytes. A poisoned lock still holds
    // valid bytes (they are only ever replaced whole), so it is used as it is.
    let lookup = |slots: &Slots| match &slots[kind.slot()] {
        Some((kept, bytes)) if *kept == side => Some(Arc::clone(bytes)),
        _ => None,
    };
    if let Some(bytes) = lookup(&CACHE.lock().unwrap_or_else(PoisonError::into_inner)) {
        return bytes;
    }
    // Step 2: make and encode it outside the lock, then keep it if it is small enough.
    let made = kind.side_for(side);
    let bytes: Arc<[u8]> = encode_dds_as(&kind.image(made), kind.format())
        .expect("side_for gives block formats whole blocks")
        .into();
    if side <= MAX_CACHED_SIDE {
        let mut slots = CACHE.lock().unwrap_or_else(PoisonError::into_inner);
        slots[kind.slot()] = Some((side, Arc::clone(&bytes)));
    }
    bytes
}

/// Makes `kinds` at `side` pixels at once, one thread each, so an export's
/// lookups are cache hits (T-029: the multilayer recipe needs sixteen textures, too
/// slow to make one after another). Kinds already kept are cheap hits; a side too
/// large to keep is left to be made where it is used.
pub fn prepare_textures(kinds: &[SurfaceTexture], side: u32) {
    if side > MAX_CACHED_SIDE {
        return;
    }
    std::thread::scope(|scope| {
        for &kind in kinds {
            scope.spawn(move || encoded(kind, side));
        }
    });
}

/// The `.kn5` texture entry for `kind` at `side` pixels.
#[must_use]
pub fn surface_texture(kind: SurfaceTexture, side: u32) -> Texture {
    Texture {
        kind: TEXTURE_KIND,
        name: kind.file_name().to_owned(),
        data: encoded(kind, side).to_vec(),
    }
}

/// The layer textures for an export of `side` pixels (T-165), with the road's own
/// macro texture `road_macro` (see [`road_macro`]).
#[must_use]
pub fn layer_textures(side: u32, road_macro: Texture) -> LayerTextures {
    let t = |kind| surface_texture(kind, side);
    LayerTextures {
        road_macro,
        road_mask: t(SurfaceTexture::RoadMask),
        road_normal: t(SurfaceTexture::RoadNormal),
        land_macro: t(SurfaceTexture::LandMacro),
        land_mask: t(SurfaceTexture::LandMask),
        grass_normal: t(SurfaceTexture::GrassNormal),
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

/// Whether the cache holds `kind` at `side` pixels (for tests).
#[cfg(test)]
fn is_cached(kind: SurfaceTexture, side: u32) -> bool {
    let slots = CACHE.lock().unwrap_or_else(PoisonError::into_inner);
    matches!(&slots[kind.slot()], Some((kept, _)) if *kept == side)
}

#[cfg(test)]
mod tests;
