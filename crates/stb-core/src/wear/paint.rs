//! The wear painted into the road's macro image (T-175, T-204), in the atlas columns
//! the lap's road meshes read.

use super::seams::seam_darkness;
use super::track::WearProfile;
use crate::mesh::RoadAtlas;
use crate::texture::Image;

/// The road's macro image is this many times the export's texture side: the atlas
/// covers 1,024 m, so at the default 512 px export it is 2,048 px, half a metre a
/// texel, fine enough for a band about two metres wide.
pub const MACRO_SCALE: u32 = 4;
/// Largest macro image side, pixels: AC's own tracks stop at 4,096, and a BC3
/// image that size is 16 MB before its mip maps.
pub const MAX_MACRO_SIDE: u32 = 4096;
/// Share of the road's brightness the heaviest rubber takes away (the summed layers'
/// cap).
pub const DARKEST: f64 = 0.45;
/// The macro colour where there is no wear: white leaves the detail as it is, and
/// full alpha keeps the road's highlight.
const NEUTRAL: [u8; 4] = [u8::MAX; 4];
/// Bytes per pixel.
const RGBA: usize = 4;
/// Pixels of a compression block's side; the image is a whole number of them.
const BLOCK: u32 = 4;

/// The macro image's side for an export of `side` pixels: [`MACRO_SCALE`] times it,
/// at most the largest image, in whole compression blocks.
#[must_use]
pub fn macro_side(side: u32) -> u32 {
    side.saturating_mul(MACRO_SCALE)
        .min(MAX_MACRO_SIDE)
        .next_multiple_of(BLOCK)
}

/// The road's macro image, `side` pixels square, laid out by `atlas`, with the wear
/// of `profile` painted into the lap's columns (the lap's run starts at 0). The pit
/// lane's columns stay neutral. Pieces past the atlas's columns (a lap of 40 km or
/// more) reuse the first columns' pixels, so they are not painted again.
///
/// # Panics
///
/// If `side` is larger than [`crate::texture::MAX_SIDE`]; [`macro_side`] never is.
#[must_use]
pub fn paint_wear(profile: &WearProfile, atlas: &RoadAtlas, side: u32) -> Image {
    // Step 1: a neutral image.
    let mut rgba = NEUTRAL.repeat(side as usize * side as usize);
    // Step 2: the band in each of the lap's pieces that has its own column.
    let pieces = atlas.pieces_for(profile.length_m).min(atlas.columns);
    for piece in 0..pieces {
        paint_piece(&mut rgba, profile, atlas, side, piece);
    }
    Image::new(side, side, rgba).expect("a square of whole pixels")
}

/// Paints `piece`'s column: each texel's place along the lap and across the road,
/// inverted from [`RoadAtlas::uv`], darkened by the layers' density there, or by a mark's or a pavement seam's if that is darker.
fn paint_piece(rgba: &mut [u8], profile: &WearProfile, atlas: &RoadAtlas, side: u32, piece: usize) {
    // Step 1: metres per texel, where the piece starts (on a tile, as the UVs do) and
    // the column's centre and texel range.
    let texel_m = atlas.size_m / f64::from(side);
    let start = (piece as f64 * atlas.piece_m / atlas.tile_m).floor() * atlas.tile_m;
    let centre = piece as f64 * atlas.column_m + atlas.column_m / 2.0;
    let half = atlas.column_m / 2.0;
    let first = (((centre - half) / texel_m).floor().max(0.0)) as usize;
    let last = (((centre + half) / texel_m).ceil() as usize).min(side as usize);
    // Step 2: every row of the column; rows past the piece are never read, and wrap.
    for y in 0..side as usize {
        let along = start + (y as f64 + 0.5) * texel_m;
        let Some((line, layers)) = profile.at(along) else {
            return;
        };
        let spans = profile.mark_spans(along);
        // The seam across the road here, if any: the same at every place across it.
        let seam = seam_darkness(along);
        let reach = layers.reach_m();
        for x in first..last {
            let lateral = (x as f64 + 0.5) * texel_m - centre;
            // The layers' darkness, or a mark's if that is darker.
            let across = lateral - line;
            let layered = if across.abs() > reach {
                0.0
            } else {
                DARKEST * layers.density(across)
            };
            let darkness = spans.iter().fold(layered.max(seam), |dark, span| {
                dark.max(span.darkness_at(lateral))
            });
            if darkness > 0.0 {
                let shade = (f64::from(u8::MAX) * (1.0 - darkness)).round() as u8;
                let at = (y * side as usize + x) * RGBA;
                rgba[at..at + 3].fill(shade);
            }
        }
    }
}

#[cfg(test)]
mod tests;
