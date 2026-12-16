//! The pixel formats our DDS files use, and how one mip level is packed in each.
//!
//! Uncompressed `A8R8G8B8` is what the first exports wrote. The block-compressed
//! formats (BC1, which DirectX 9 called DXT1, and BC3, called DXT5) store each 4x4
//! block of pixels in 8 or 16 bytes, so a texture is 8 or 4 times smaller. AC and
//! Formula Libre read both; 91 of Mugello's 112 textures use them.
//!
//! The block encoders are our own ([`super::colour_block`], [`super::alpha_block`]):
//! `texpresso`'s fast mode put one colour in every block, and its good mode took
//! ten times our live re-export budget for a 512 px texture.

use super::alpha_block::{ALPHA_BLOCK_BYTES, decode_alpha, encode_alpha};
use super::colour_block::{BLOCK_PIXELS, COLOUR_BLOCK_BYTES, decode_colour, encode_colour};

/// Bytes per pixel of the uncompressed format.
const BGRA_BYTES: usize = 4;
/// Side of a compression block, pixels.
const BLOCK_SIDE: usize = 4;

/// How a DDS file stores its pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DdsFormat {
    /// Uncompressed 32-bit `A8R8G8B8`, stored B, G, R, A.
    Bgra8,
    /// BC1 (`DXT1`): colour only, 8 bytes a block. Alpha is dropped and reads 1
    /// (the encoder never uses BC1's punch-through mode).
    Bc1,
    /// BC3 (`DXT5`): colour plus a smooth alpha channel, 16 bytes a block.
    Bc3,
}

impl DdsFormat {
    /// Every format, in the order the tests walk them.
    pub const ALL: [Self; 3] = [Self::Bgra8, Self::Bc1, Self::Bc3];

    /// The four-character code in the header, or `None` for the uncompressed format.
    #[must_use]
    pub const fn four_cc(self) -> Option<&'static [u8; 4]> {
        match self {
            Self::Bgra8 => None,
            Self::Bc1 => Some(b"DXT1"),
            Self::Bc3 => Some(b"DXT5"),
        }
    }

    /// The block-compressed format with four-character code `code`, if we read it.
    #[must_use]
    pub fn from_four_cc(code: &[u8]) -> Option<Self> {
        [Self::Bc1, Self::Bc3]
            .into_iter()
            .find(|f| f.four_cc().is_some_and(|c| c.as_slice() == code))
    }

    /// Bytes per 4x4 block, or `None` for the uncompressed format.
    const fn block_bytes(self) -> Option<usize> {
        match self {
            Self::Bgra8 => None,
            Self::Bc1 => Some(COLOUR_BLOCK_BYTES),
            Self::Bc3 => Some(ALPHA_BLOCK_BYTES + COLOUR_BLOCK_BYTES),
        }
    }

    /// Bytes one `width` by `height` level takes in this format. Block formats
    /// round each side up to whole blocks, so 2x2 and 1x1 mips take one block.
    #[must_use]
    pub fn level_size(self, width: u32, height: u32) -> usize {
        let (w, h) = (width as usize, height as usize);
        match self.block_bytes() {
            None => w * h * BGRA_BYTES,
            Some(bytes) => w.div_ceil(BLOCK_SIDE) * h.div_ceil(BLOCK_SIDE) * bytes,
        }
    }

    /// The header's pitch or linear size field: bytes per row when uncompressed,
    /// the whole top level's size when block compressed (as the DDS docs ask).
    #[must_use]
    pub fn pitch_or_linear_size(self, width: u32, height: u32) -> u32 {
        match self {
            Self::Bgra8 => width * BGRA_BYTES as u32,
            Self::Bc1 | Self::Bc3 => self.level_size(width, height) as u32,
        }
    }

    /// Packs one level from tightly packed R, G, B, A bytes.
    #[must_use]
    pub fn encode_level(self, rgba: &[u8], width: u32, height: u32) -> Vec<u8> {
        // Uncompressed: swap to B, G, R, A. Compressed: each block row by row,
        // BC3's alpha half first.
        if self == Self::Bgra8 {
            return swap_red_blue(rgba);
        }
        let (w, h) = (width as usize, height as usize);
        let bytes = self.block_bytes().unwrap_or_default();
        let mut out = Vec::with_capacity(self.level_size(width, height));
        // The last single-colour block and where its encoding is: a run of one colour
        // (most of the road's macro image, T-175) is encoded once and copied.
        let mut solid: Option<([u8; 4], usize)> = None;
        for by in 0..h.div_ceil(BLOCK_SIDE) {
            for bx in 0..w.div_ceil(BLOCK_SIDE) {
                let block = gather(rgba, w, h, bx, by);
                let colour = solid_colour(&block);
                let start = out.len();
                if let (Some(c), Some((kept, at))) = (colour, solid)
                    && c == kept
                {
                    out.extend_from_within(at..at + bytes);
                    continue;
                }
                if self == Self::Bc3 {
                    out.extend(encode_alpha(&block));
                }
                out.extend(encode_colour(&block));
                solid = colour.map(|c| (c, start)).or(solid);
            }
        }
        out
    }

    /// Unpacks one level into R, G, B, A bytes. `data` must hold at least
    /// [`level_size`](Self::level_size) bytes.
    #[must_use]
    pub fn decode_level(self, data: &[u8], width: u32, height: u32) -> Vec<u8> {
        // Uncompressed: swap back. Compressed: unpack each block into place.
        let Some(bytes) = self.block_bytes() else {
            return swap_red_blue(data);
        };
        let (w, h) = (width as usize, height as usize);
        let mut out = vec![0; w * h * BGRA_BYTES];
        let wide = w.div_ceil(BLOCK_SIDE);
        for (n, block) in data
            .chunks_exact(bytes)
            .take(self.level_size(width, height) / bytes)
            .enumerate()
        {
            // BC3 carries alpha first, then a colour block whose alpha is replaced.
            let (alpha, colour) = block.split_at(bytes - COLOUR_BLOCK_BYTES);
            let mut pixels = decode_colour(colour, self == Self::Bc3);
            if self == Self::Bc3 {
                for (p, a) in pixels.iter_mut().zip(decode_alpha(alpha)) {
                    p[3] = a;
                }
            }
            scatter(&pixels, &mut out, w, h, n % wide, n / wide);
        }
        out
    }

    /// Whether this format stores 4x4 blocks, whose top level must have sides that
    /// are multiples of 4 for Direct3D 11 (the validator's rule).
    #[must_use]
    pub const fn is_block_compressed(self) -> bool {
        !matches!(self, Self::Bgra8)
    }

    /// Side of the blocks a block format stores, pixels.
    #[must_use]
    pub const fn block_side() -> u32 {
        BLOCK_SIDE as u32
    }
}

/// Swaps the first and third byte of every pixel (RGBA to BGRA and back).
fn swap_red_blue(bytes: &[u8]) -> Vec<u8> {
    bytes
        .chunks_exact(BGRA_BYTES)
        .flat_map(|p| [p[2], p[1], p[0], p[3]])
        .collect()
}

/// The 16 pixels of block (`bx`, `by`), repeating the last row or column where
/// the block hangs over the image's edge (small mips).
fn gather(rgba: &[u8], w: usize, h: usize, bx: usize, by: usize) -> [[u8; 4]; BLOCK_PIXELS] {
    std::array::from_fn(|n| {
        let x = (bx * BLOCK_SIDE + n % BLOCK_SIDE).min(w - 1);
        let y = (by * BLOCK_SIDE + n / BLOCK_SIDE).min(h - 1);
        let at = (y * w + x) * BGRA_BYTES;
        [rgba[at], rgba[at + 1], rgba[at + 2], rgba[at + 3]]
    })
}

/// The colour of a block whose pixels are all one colour, else `None`.
fn solid_colour(pixels: &[[u8; 4]; BLOCK_PIXELS]) -> Option<[u8; 4]> {
    let first = pixels[0];
    pixels.iter().all(|p| *p == first).then_some(first)
}

/// Writes block (`bx`, `by`)'s pixels into `out`, skipping any past the edge.
fn scatter(
    pixels: &[[u8; 4]; BLOCK_PIXELS],
    out: &mut [u8],
    w: usize,
    h: usize,
    bx: usize,
    by: usize,
) {
    for (n, p) in pixels.iter().enumerate() {
        let (x, y) = (
            bx * BLOCK_SIDE + n % BLOCK_SIDE,
            by * BLOCK_SIDE + n / BLOCK_SIDE,
        );
        if x < w && y < h {
            let at = (y * w + x) * BGRA_BYTES;
            out[at..at + BGRA_BYTES].copy_from_slice(p);
        }
    }
}

#[cfg(test)]
mod tests;
