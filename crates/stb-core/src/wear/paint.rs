//! The wear painted into the road's macro image (T-175, T-204), in the atlas columns
//! the lap's road meshes read.

use super::seams::SeamPlan;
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

/// Where the pit lane's run sits in the atlas, so its seams can be painted.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PitRun {
    /// Where the lane starts in the atlas's running length, metres.
    pub offset_m: f64,
    /// The lane's length, metres.
    pub length_m: f64,
}

/// One piece's column in the image: its texels and where the piece starts.
struct Column {
    /// Metres per texel.
    texel_m: f64,
    /// The running length at the piece's first row (on a tile, as the UVs do).
    start: f64,
    /// The column's centre across the image, metres.
    centre: f64,
    /// The column's first texel and the one past its last.
    texels: std::ops::Range<usize>,
}

impl Column {
    /// The column that `piece` of `atlas` has in an image `side` pixels square.
    fn of(atlas: &RoadAtlas, side: u32, piece: usize) -> Self {
        let texel_m = atlas.size_m / f64::from(side);
        let centre = piece as f64 * atlas.column_m + atlas.column_m / 2.0;
        let half = atlas.column_m / 2.0;
        let first = (((centre - half) / texel_m).floor().max(0.0)) as usize;
        let last = (((centre + half) / texel_m).ceil() as usize).min(side as usize);
        Self {
            texel_m,
            start: (piece as f64 * atlas.piece_m / atlas.tile_m).floor() * atlas.tile_m,
            centre,
            texels: first..last,
        }
    }

    /// The running length at the middle of image row `y`.
    fn along(&self, y: usize) -> f64 {
        self.start + (y as f64 + 0.5) * self.texel_m
    }

    /// The metres across the road at the middle of texel column `x`.
    fn lateral(&self, x: usize) -> f64 {
        (x as f64 + 0.5) * self.texel_m - self.centre
    }
}

/// Darkens the texel at column `x`, row `y` of the image to `darkness`.
fn shade(rgba: &mut [u8], side: u32, (x, y): (usize, usize), darkness: f64) {
    let level = (f64::from(u8::MAX) * (1.0 - darkness)).round() as u8;
    let at = (y * side as usize + x) * RGBA;
    rgba[at..at + 3].fill(level);
}

/// The road's macro image, `side` pixels square, laid out by `atlas`, with the wear
/// of `profile` painted into the lap's columns (the lap's run starts at 0) and the
/// pavement seams of `seams` over them. A `pit` lane gets its seams and no wear.
/// Pieces past the atlas's columns (a lap of 40 km or more) reuse the first columns'
/// pixels, so they are not painted again.
///
/// # Panics
///
/// If `side` is larger than [`crate::texture::MAX_SIDE`]; [`macro_side`] never is.
#[must_use]
pub fn paint_wear(
    profile: &WearProfile,
    atlas: &RoadAtlas,
    side: u32,
    seams: &SeamPlan,
    pit: Option<PitRun>,
) -> Image {
    // Step 1: a neutral image.
    let mut rgba = NEUTRAL.repeat(side as usize * side as usize);
    // Step 2: the band in each of the lap's pieces that has its own column.
    let pieces = atlas.pieces_for(profile.length_m).min(atlas.columns);
    for piece in 0..pieces {
        paint_piece(&mut rgba, (profile, seams), atlas, side, piece);
    }
    // Step 3: the pit lane's seams, in the columns after the lap's.
    if let Some(run) = pit {
        paint_pit(&mut rgba, atlas, side, run);
    }
    Image::new(side, side, rgba).expect("a square of whole pixels")
}

/// Paints `piece`'s column: each texel's place along the lap and across the road,
/// inverted from [`RoadAtlas::uv`], darkened by the layers' density there, or by a mark's or a pavement seam's if that is darker.
fn paint_piece(
    rgba: &mut [u8],
    (profile, seams): (&WearProfile, &SeamPlan),
    atlas: &RoadAtlas,
    side: u32,
    piece: usize,
) {
    // Step 1: the column's texels.
    let column = Column::of(atlas, side, piece);
    // Step 2: every row of the column; rows past the piece are never read, and wrap.
    for y in 0..side as usize {
        let along = column.along(y);
        let Some((line, layers)) = profile.at(along) else {
            return;
        };
        let spans = profile.mark_spans(along);
        // The seam across the road here, if any: the same at every place across it.
        let seam = seams.darkness(along);
        let reach = layers.reach_m();
        for x in column.texels.clone() {
            let lateral = column.lateral(x);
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
                shade(rgba, side, (x, y), darkness);
            }
        }
    }
}

/// Paints the pavement seams of the pit lane's run, measured from the lane's start,
/// across its columns. A piece that would share a column with the lap's is left as
/// the lap painted it.
fn paint_pit(rgba: &mut [u8], atlas: &RoadAtlas, side: u32, run: PitRun) {
    // Step 1: the lane's pieces, from the one its offset starts.
    let first = (run.offset_m / atlas.piece_m).round() as usize;
    let seams = SeamPlan::open();
    for piece in first..first + atlas.pieces_for(run.length_m) {
        if piece >= atlas.columns {
            return;
        }
        // Step 2: every row of the column, the seam the same across the lane.
        let column = Column::of(atlas, side, piece);
        for y in 0..side as usize {
            let darkness = seams.darkness(column.along(y) - run.offset_m);
            if darkness > 0.0 {
                for x in column.texels.clone() {
                    shade(rgba, side, (x, y), darkness);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
