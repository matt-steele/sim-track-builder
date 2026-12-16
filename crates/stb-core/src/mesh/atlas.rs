//! The road's macro image layout (T-165): the lap, then the pit lane, cut into
//! pieces laid side by side as columns of one square image.
//!
//! The image covers [`RoadAtlas::size_m`] metres on each side, the same scale in U
//! and V, so a detail normal map tiled over the UV (`detailNMMult`) keeps square
//! texels. Each piece of road gets its own column, so the whole lap has its own
//! pixels: wear along the racing line (texture slice 2) can be painted into it.
//! Pieces start on whole detail tiles and columns are whole tiles wide, so the
//! detail normal map runs on across piece and column breaks without a seam.

use super::uv::{RibbonUv, UvPoint};

/// One run of road placed in the atlas: the lap, or the pit lane, starting at
/// `offset_m` metres of the atlas's running length.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AtlasRun<'a> {
    /// The atlas.
    pub atlas: &'a RoadAtlas,
    /// Where this run starts in the atlas's running length, metres.
    pub offset_m: f64,
}

/// The road's macro layout: square, `size_m` metres a side, cut into columns.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RoadAtlas {
    /// Side of the square the image covers, metres (U and V alike).
    pub size_m: f64,
    /// Width of one column, metres: a whole number of `tile_m`.
    pub column_m: f64,
    /// Road length one column holds, metres.
    pub piece_m: f64,
    /// Columns across the image.
    pub columns: usize,
    /// The detail tile the breaks line up with, metres.
    pub tile_m: f64,
}

/// Metres of road surface outside the widest road that a column still holds, each
/// side, so filtering at the edge reads the same column.
pub const GUTTER_M: f64 = 2.0;
/// Metres a mesh's last row may run past its piece's end and still land in its own
/// column: more than the spacing of any centreline's samples.
pub const OVERRUN_M: f64 = 16.0;

impl RoadAtlas {
    /// The layout for a road at most `widest_m` wide, in a `size_m` square, with
    /// breaks on whole `tile_m` tiles. `None` when the sizes are not positive and
    /// finite, or a column (or a piece) would not fit in the square.
    #[must_use]
    pub fn new(size_m: f64, widest_m: f64, tile_m: f64) -> Option<Self> {
        // Step 1: every size must be usable.
        let positive = |v: f64| v.is_finite() && v > 0.0;
        if !(positive(size_m) && positive(widest_m) && positive(tile_m)) {
            return None;
        }
        // Step 2: a column is the road plus gutters, rounded up to an even number of
        // tiles, so its centre also sits on a tile line.
        let pair = 2.0 * tile_m;
        let column_m = ((widest_m + 2.0 * GUTTER_M) / pair).ceil() * pair;
        let columns = (size_m / column_m).floor() as usize;
        // Step 3: a piece leaves a tile (for the start's alignment) and the overrun.
        let piece_m = size_m - tile_m - OVERRUN_M;
        (columns > 0 && piece_m > 0.0).then_some(Self {
            size_m,
            column_m,
            piece_m,
            columns,
            tile_m,
        })
    }

    /// Where a run of `length_m` placed after `used_m` metres starts: on the next
    /// whole piece, so a run never shares a column with another.
    #[must_use]
    pub fn next_offset(&self, used_m: f64) -> f64 {
        (used_m / self.piece_m).ceil() * self.piece_m
    }

    /// Pieces needed for `used_m` metres of runs; more than [`Self::columns`] means
    /// the later pieces reuse the first columns' pixels.
    #[must_use]
    pub fn pieces_for(&self, used_m: f64) -> usize {
        (used_m / self.piece_m).ceil() as usize
    }

    /// The UV of a point `lateral` metres from the centreline, `along_m` metres
    /// into the atlas's running length, laid out in `piece`.
    #[must_use]
    pub fn uv(&self, along_m: f64, lateral: f64, piece: usize) -> [f32; 2] {
        // The piece starts on the tile at or before its first metre; its column is
        // its number, wrapping when a road is longer than the image holds.
        let start = ((piece as f64 * self.piece_m) / self.tile_m).floor() * self.tile_m;
        let column = (piece % self.columns) as f64;
        let u = column * self.column_m + self.column_m / 2.0 + lateral;
        [
            (u / self.size_m) as f32,
            ((along_m - start) / self.size_m) as f32,
        ]
    }
}

impl RibbonUv for AtlasRun<'_> {
    fn piece(&self, along: f64) -> usize {
        ((self.offset_m + along) / self.atlas.piece_m)
            .floor()
            .max(0.0) as usize
    }

    fn uv(&self, point: &UvPoint, piece: usize) -> [f32; 2] {
        self.atlas
            .uv(self.offset_m + point.along, point.lateral, piece)
    }
}

#[cfg(test)]
mod tests;
