//! The export's texture size budget (T-201).
//!
//! The textures are most of an export's size. A track's textures are held to a
//! budget in bytes: when the side the user asked for would pass it, the export
//! steps the side down to the largest one that fits. The size is worked out from
//! the formats and sides alone, so checking it makes no texture.

use super::textures::SurfaceTexture;
use super::{MAX_TEXTURE_SIDE, MIN_TEXTURE_SIDE};
use crate::site_photo::{detail_side, macro_side as land_macro_side, mask_side};
use crate::texture::DdsFormat;
use crate::texture::dds_file_size;
use crate::wear::macro_side;

/// Bytes in a mebibyte.
const MIB: u64 = 1024 * 1024;
/// The default texture budget: 40 MiB, a tenth of Mugello's 369 MB `.kn5`.
pub const DEFAULT_TEXTURE_BUDGET_BYTES: u64 = 40 * MIB;

/// The bytes the textures of an export at `side` pixels take: every kind's DDS file,
/// the road's macro at its own larger side, and the land's macro at the side a site
/// photo makes it, its class mask, and its three extra detail layers (all counted
/// whether or not the track has a photo, so a photo never pushes an export over).
#[must_use]
pub fn texture_bytes(side: u32) -> u64 {
    // Step 1: the photo's extra detail layers, three block-compressed colour maps.
    let details = 3 * dds_file_size(DdsFormat::Bc1, detail_side(side), detail_side(side)) as u64;
    // Step 2: add up each kind at the side it is made at.
    details
        + SurfaceTexture::ALL
            .iter()
            .map(|&kind| {
                let made = match kind {
                    SurfaceTexture::RoadMacro => macro_side(side),
                    // The photo's macro, or the no-photo drift when that is bigger.
                    SurfaceTexture::LandMacro => land_macro_side(side).max(kind.side_for(side)),
                    // The photo's class mask, or the plain one-block fill.
                    SurfaceTexture::LandMask => {
                        mask_side(land_macro_side(side)).max(kind.side_for(side))
                    }
                    _ => kind.side_for(side),
                };
                dds_file_size(kind.format(), made, made) as u64
            })
            .sum::<u64>()
}

/// The largest side at most `side` whose textures fit `budget_bytes`: `side` itself
/// when it fits, else halved until it does, never below [`MIN_TEXTURE_SIDE`].
#[must_use]
pub fn fit_side(side: u32, budget_bytes: u64) -> u32 {
    // Step 1: halve a side that is too big, and keep the floor.
    let mut fitted = side.clamp(MIN_TEXTURE_SIDE, MAX_TEXTURE_SIDE);
    while fitted > MIN_TEXTURE_SIDE && texture_bytes(fitted) > budget_bytes {
        fitted = (fitted / 2).max(MIN_TEXTURE_SIDE);
    }
    fitted
}

#[cfg(test)]
mod tests;
