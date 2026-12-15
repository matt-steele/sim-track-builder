//! Encoder and decoder for uncompressed 32-bit DDS files with mip maps.
//!
//! The format is the plain `A8R8G8B8` layout every DirectX 9 era loader reads,
//! including AC and Godot. Block compression (DXT) can replace it later
//! without changing callers.

use std::fmt;

use super::Image;

/// Magic bytes at the start of every DDS file.
const MAGIC: &[u8; 4] = b"DDS ";
/// Size of the DDS header after the magic, bytes.
const HEADER_SIZE: u32 = 124;
/// Size of the embedded pixel format block, bytes.
const PIXEL_FORMAT_SIZE: u32 = 32;
/// Header flags: caps, height, width, pixel format, pitch and mip count present.
const FLAGS: u32 = 0x1 | 0x2 | 0x4 | 0x8 | 0x1000 | 0x2_0000;
/// Pixel format flags: RGB data with an alpha channel.
const PF_RGB_ALPHA: u32 = 0x40 | 0x1;
/// Caps: texture, with a mip chain.
const CAPS: u32 = 0x1000 | 0x8 | 0x40_0000;
/// Bits per pixel.
const BITS: u32 = 32;
/// Colour masks for bytes stored B, G, R, A.
const MASKS: [u32; 4] = [0x00ff_0000, 0x0000_ff00, 0x0000_00ff, 0xff00_0000];
/// Offset of the first pixel: magic plus header.
const DATA_START: usize = 4 + HEADER_SIZE as usize;

/// Why DDS bytes could not be decoded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DdsError {
    /// Too short, or the magic or header size is wrong.
    BadHeader,
    /// A pixel format other than uncompressed 32-bit BGRA.
    Unsupported,
    /// The pixel data is shorter than the header says.
    Truncated,
}

impl fmt::Display for DdsError {
    /// A one-line description for logs and the UI.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // One message per case.
        match self {
            Self::BadHeader => write!(f, "not a DDS file"),
            Self::Unsupported => write!(f, "only uncompressed 32-bit BGRA DDS is supported"),
            Self::Truncated => write!(f, "DDS pixel data is shorter than its header says"),
        }
    }
}

impl std::error::Error for DdsError {}

/// Mip images from full size down to 1x1.
fn mip_chain(image: &Image) -> Vec<Image> {
    // Keep halving until both sides are 1.
    let mut chain = vec![image.clone()];
    while chain
        .last()
        .is_some_and(|m| m.width() > 1 || m.height() > 1)
    {
        let next = chain[chain.len() - 1].half();
        chain.push(next);
    }
    chain
}

/// Encodes `image` as a DDS file with a full mip chain.
#[must_use]
pub fn encode_dds(image: &Image) -> Vec<u8> {
    let chain = mip_chain(image);
    let words = [
        HEADER_SIZE,
        FLAGS,
        image.height(),
        image.width(),
        image.width() * 4,
        0,
        chain.len() as u32,
    ];
    let mut out = Vec::from(*MAGIC);
    for w in words {
        out.extend(w.to_le_bytes());
    }
    // Eleven reserved words, then the pixel format block.
    out.extend([0u8; 44]);
    for word in [PIXEL_FORMAT_SIZE, PF_RGB_ALPHA, 0, BITS] {
        out.extend(word.to_le_bytes());
    }
    for mask in MASKS {
        out.extend(mask.to_le_bytes());
    }
    // Caps, three more caps words and a reserved word.
    out.extend(CAPS.to_le_bytes());
    out.extend([0u8; 16]);
    // Pixels as B, G, R, A, level after level.
    for level in &chain {
        for px in level.rgba().chunks_exact(4) {
            out.extend([px[2], px[1], px[0], px[3]]);
        }
    }
    out
}

/// Reads a `u32` at `offset`, or `None` past the end.
fn word(bytes: &[u8], offset: usize) -> Option<u32> {
    let raw = bytes.get(offset..offset + 4)?;
    Some(u32::from_le_bytes(raw.try_into().ok()?))
}

/// Decodes the top mip level of a DDS file made by [`encode_dds`], and returns
/// it with the number of mip levels in the file.
///
/// # Errors
/// [`DdsError`] for anything that is not uncompressed 32-bit BGRA, or is cut short.
pub fn decode_dds(bytes: &[u8]) -> Result<(Image, u32), DdsError> {
    // Header: magic, size, then height, width and mip count.
    if bytes.get(..4) != Some(MAGIC) || word(bytes, 4) != Some(HEADER_SIZE) {
        return Err(DdsError::BadHeader);
    }
    let field = |offset| word(bytes, offset).ok_or(DdsError::BadHeader);
    let (height, width, mips) = (field(12)?, field(16)?, field(28)?);
    // Pixel format block at byte 76: size, flags, fourcc, bits, masks.
    let pf = |i: usize| field(76 + 4 * i);
    let masks_match = (0..4).all(|i| pf(4 + i).is_ok_and(|m| m == MASKS[i]));
    if pf(1)? != PF_RGB_ALPHA || pf(3)? != BITS || !masks_match {
        return Err(DdsError::Unsupported);
    }
    // Take the first level's pixels and swap back to R, G, B, A.
    let len = (u64::from(width) * u64::from(height) * 4) as usize;
    let data = bytes
        .get(DATA_START..DATA_START + len)
        .ok_or(DdsError::Truncated)?;
    let rgba = data
        .chunks_exact(4)
        .flat_map(|p| [p[2], p[1], p[0], p[3]])
        .collect();
    let image = Image::new(width, height, rgba).map_err(|_| DdsError::BadHeader)?;
    Ok((image, mips))
}

#[cfg(test)]
mod tests;
