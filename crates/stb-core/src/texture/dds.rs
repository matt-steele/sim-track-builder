//! Encoder and decoder for DDS files with full mip chains, uncompressed 32-bit
//! (`A8R8G8B8`) or block compressed (BC1 and BC3, the `DXT1` and `DXT5` codes).
//!
//! These are the layouts every DirectX era loader reads, including AC, Formula
//! Libre and Godot. [`encode_dds`] writes the uncompressed format, as the first
//! exports did; [`encode_dds_as`] picks the format (texture foundation, T-165).

mod alpha_block;
mod colour_block;
mod format;

use std::fmt;

pub use format::DdsFormat;

use super::{Image, MAX_SIDE};

/// Magic bytes at the start of every DDS file.
const MAGIC: &[u8; 4] = b"DDS ";
/// Size of the DDS header after the magic, bytes.
const HEADER_SIZE: u32 = 124;
/// Size of the embedded pixel format block, bytes.
const PIXEL_FORMAT_SIZE: u32 = 32;
/// Header flags every file sets: caps, height, width, pixel format and mip count present.
const FLAGS: u32 = 0x1 | 0x2 | 0x4 | 0x1000 | 0x2_0000;
/// Header flag: the pitch field holds bytes per row (uncompressed).
const FLAG_PITCH: u32 = 0x8;
/// Header flag: the pitch field holds the top level's size (block compressed).
const FLAG_LINEAR_SIZE: u32 = 0x8_0000;
/// Pixel format flags: RGB data with an alpha channel.
const PF_RGB_ALPHA: u32 = 0x40 | 0x1;
/// Pixel format flag: the format is a four-character code.
const PF_FOURCC: u32 = 0x4;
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
    /// A pixel format other than uncompressed 32-bit BGRA, DXT1 or DXT5.
    Unsupported,
    /// Asked to block compress an image whose sides are not multiples of 4.
    NotBlockAligned,
    /// The pixel data is shorter than the header says.
    Truncated,
    /// The mip count does not match the image size.
    BadMipCount,
}

impl fmt::Display for DdsError {
    /// A one-line description for logs and the UI.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // One message per case.
        match self {
            Self::BadHeader => write!(f, "not a DDS file"),
            Self::Unsupported => {
                write!(
                    f,
                    "only uncompressed 32-bit BGRA, DXT1 and DXT5 DDS are supported"
                )
            }
            Self::NotBlockAligned => {
                write!(f, "block-compressed DDS sides must be multiples of 4")
            }
            Self::Truncated => write!(f, "DDS pixel data is shorter than its header says"),
            Self::BadMipCount => write!(f, "DDS mip count does not match the image size"),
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

/// Encodes `image` as an uncompressed DDS file with a full mip chain.
#[must_use]
pub fn encode_dds(image: &Image) -> Vec<u8> {
    // Uncompressed data has no block size to line up with, so this cannot fail.
    let chain = mip_chain(image);
    let mut out = header(DdsFormat::Bgra8, image, chain.len() as u32);
    for level in &chain {
        out.extend(DdsFormat::Bgra8.encode_level(level.rgba(), level.width(), level.height()));
    }
    out
}

/// Encodes `image` as a DDS file in `format` with a full mip chain. The mips are
/// halved from the full-size image, then each level is packed on its own.
///
/// # Errors
/// [`DdsError::NotBlockAligned`] when `format` is block compressed and a side of
/// `image` is not a multiple of 4.
pub fn encode_dds_as(image: &Image, format: DdsFormat) -> Result<Vec<u8>, DdsError> {
    // Step 1: Direct3D 11 needs whole blocks on the top level.
    let block = DdsFormat::block_side();
    if format.is_block_compressed()
        && (!image.width().is_multiple_of(block) || !image.height().is_multiple_of(block))
    {
        return Err(DdsError::NotBlockAligned);
    }
    // Step 2: header, then each level packed in turn.
    Ok(encode_chain(&mip_chain(image), format))
}

/// Packs an already built mip `chain` (full size first) as a DDS file in `format`.
/// The caller has checked block alignment of the top level.
pub(super) fn encode_chain(chain: &[Image], format: DdsFormat) -> Vec<u8> {
    // Step 1: header from the top level, then each level packed in turn.
    let mut out = header(format, &chain[0], chain.len() as u32);
    for level in chain {
        out.extend(format.encode_level(level.rgba(), level.width(), level.height()));
    }
    out
}

/// The magic and the 124-byte header for `image` in `format` with `mips` levels.
fn header(format: DdsFormat, image: &Image, mips: u32) -> Vec<u8> {
    // Step 1: flags, size and the pitch or linear size field.
    let (width, height) = (image.width(), image.height());
    let size_flag = if format.is_block_compressed() {
        FLAG_LINEAR_SIZE
    } else {
        FLAG_PITCH
    };
    let words = [
        HEADER_SIZE,
        FLAGS | size_flag,
        height,
        width,
        format.pitch_or_linear_size(width, height),
        0,
        mips,
    ];
    let mut out = Vec::from(*MAGIC);
    for w in words {
        out.extend(w.to_le_bytes());
    }
    // Step 2: eleven reserved words, then the pixel format block: a code for the
    // block formats, bit count and channel masks for the uncompressed one.
    out.extend([0u8; 44]);
    out.extend(PIXEL_FORMAT_SIZE.to_le_bytes());
    if let Some(code) = format.four_cc() {
        out.extend(PF_FOURCC.to_le_bytes());
        out.extend(code);
        out.extend([0u8; 20]);
    } else {
        for word in [PF_RGB_ALPHA, 0, BITS].into_iter().chain(MASKS) {
            out.extend(word.to_le_bytes());
        }
    }
    // Step 3: caps, three more caps words and a reserved word.
    out.extend(CAPS.to_le_bytes());
    out.extend([0u8; 16]);
    out
}

/// Byte size of the top level and of the whole mip chain for a `width` by
/// `height` image in `format`.
fn chain_sizes(format: DdsFormat, width: u32, height: u32) -> (usize, usize) {
    // Each level is half the last, never below 1.
    let (mut w, mut h) = (width, height);
    let (top, mut total) = (format.level_size(w, h), 0);
    loop {
        total += format.level_size(w, h);
        if w == 1 && h == 1 {
            return (top, total);
        }
        (w, h) = ((w / 2).max(1), (h / 2).max(1));
    }
}

/// Bytes of a whole DDS file (header and every mip level) for a `width` by `height`
/// image in `format`, without making it (used to budget an export's textures).
#[must_use]
pub fn dds_file_size(format: DdsFormat, width: u32, height: u32) -> usize {
    // Step 1: the header, then the sum of the mip chain.
    DATA_START + chain_sizes(format, width, height).1
}

/// Reads a `u32` at `offset`, or `None` past the end.
fn word(bytes: &[u8], offset: usize) -> Option<u32> {
    let raw = bytes.get(offset..offset + 4)?;
    Some(u32::from_le_bytes(raw.try_into().ok()?))
}

/// The pixel format a header's pixel format block (at byte 76) describes.
fn format_of(bytes: &[u8]) -> Result<DdsFormat, DdsError> {
    // Size, flags, code, bit count, then the four channel masks.
    let pf = |i: usize| word(bytes, 76 + 4 * i).ok_or(DdsError::BadHeader);
    if pf(1)? & PF_FOURCC != 0 {
        let code = bytes.get(84..88).ok_or(DdsError::BadHeader)?;
        return DdsFormat::from_four_cc(code).ok_or(DdsError::Unsupported);
    }
    let masks_match = (0..4).all(|i| pf(4 + i).is_ok_and(|m| m == MASKS[i]));
    if pf(1)? != PF_RGB_ALPHA || pf(3)? != BITS || !masks_match {
        return Err(DdsError::Unsupported);
    }
    Ok(DdsFormat::Bgra8)
}

/// Decodes the top mip level of a DDS file made by [`encode_dds`] or
/// [`encode_dds_as`], and returns it with the number of mip levels in the file.
///
/// # Errors
/// [`DdsError`] for a format other than BGRA, DXT1 or DXT5, or a file cut short.
pub fn decode_dds(bytes: &[u8]) -> Result<(Image, u32), DdsError> {
    // Step 1: magic and size, then height, width and mip count.
    if bytes.get(..4) != Some(MAGIC) || word(bytes, 4) != Some(HEADER_SIZE) {
        return Err(DdsError::BadHeader);
    }
    let field = |offset| word(bytes, offset).ok_or(DdsError::BadHeader);
    let (height, width, mips) = (field(12)?, field(16)?, field(28)?);
    // Sides must be sane before any size is calculated from them.
    if width == 0 || height == 0 || width > MAX_SIDE || height > MAX_SIDE {
        return Err(DdsError::BadHeader);
    }
    let format = format_of(bytes)?;
    // Step 2: a full chain has one level per halving, down to 1x1, all present.
    if mips != width.max(height).ilog2() + 1 {
        return Err(DdsError::BadMipCount);
    }
    let (top, total) = chain_sizes(format, width, height);
    if bytes.len() < DATA_START + total {
        return Err(DdsError::Truncated);
    }
    // Step 3: unpack the first level back to R, G, B, A.
    let rgba = format.decode_level(&bytes[DATA_START..DATA_START + top], width, height);
    let image = Image::new(width, height, rgba).map_err(|_| DdsError::BadHeader)?;
    Ok((image, mips))
}

#[cfg(test)]
mod tests;
