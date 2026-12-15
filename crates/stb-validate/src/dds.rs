//! Header-level validation of DDS textures in every format AC's DirectX 11
//! renderer loads: DXT1 to DXT5, BC4 to BC7 (including the DX10 extended
//! header) and uncompressed RGB, luminance and alpha.
//!
//! Pixels are not decoded. The checks are the ones a loader trips over: the
//! magic and header sizes, sane dimensions, a mip count the size allows, a
//! known pixel format, and enough data for every mip of every face.

use std::fmt;

/// Magic bytes at the start of every DDS file.
const MAGIC: &[u8; 4] = b"DDS ";
/// Size the header declares for itself.
const HEADER_SIZE: u32 = 124;
/// Size the pixel format block declares for itself.
const PIXEL_FORMAT_SIZE: u32 = 32;
/// Bytes before the pixel data: magic plus header.
const DATA_START: usize = 4 + HEADER_SIZE as usize;
/// Extra bytes of the DX10 header.
const DX10_HEADER: usize = 20;
/// Longest side DirectX 11 allows.
pub const MAX_SIDE: u32 = 16_384;
/// Header flag: the mip count field is valid.
const FLAG_MIPMAPCOUNT: u32 = 0x2_0000;
/// Pixel format flag: the format is a four-character code.
const PF_FOURCC: u32 = 0x4;
/// Pixel format flags meaning uncompressed data with a bit count: RGB, luminance, alpha.
const PF_UNCOMPRESSED: u32 = 0x40 | 0x2_0000 | 0x2;
/// Caps2 flag: a cube map (six faces).
const CAPS2_CUBEMAP: u32 = 0x200;
/// Caps2 flag: a volume texture.
const CAPS2_VOLUME: u32 = 0x20_0000;
/// DX10 misc flag: a cube map.
const DX10_MISC_CUBE: u32 = 0x4;
/// Faces of a cube map.
const CUBE_FACES: u64 = 6;
/// Side of a compression block, pixels.
const BLOCK_SIDE: u32 = 4;
/// Bits in a byte.
const BYTE_BITS: u32 = 8;
/// Bit counts allowed for uncompressed data.
const BIT_COUNTS: [u32; 4] = [8, 16, 24, 32];

/// Byte offsets of the header fields used, from the start of the file.
mod at {
    pub const SIZE: usize = 4;
    pub const FLAGS: usize = 8;
    pub const HEIGHT: usize = 12;
    pub const WIDTH: usize = 16;
    pub const MIPS: usize = 28;
    pub const PF_SIZE: usize = 76;
    pub const PF_FLAGS: usize = 80;
    pub const FOURCC: usize = 84;
    pub const BIT_COUNT: usize = 88;
    pub const CAPS2: usize = 112;
    pub const DXGI: usize = 128;
    pub const DX10_MISC: usize = 136;
    pub const DX10_ARRAY: usize = 140;
}

/// How the pixel data is laid out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    /// Block compressed: bytes per 4x4 block.
    Blocks(usize),
    /// Uncompressed: bytes per pixel.
    Pixels(usize),
}

/// What a valid header describes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DdsInfo {
    /// Width of the top mip, pixels.
    pub width: u32,
    /// Height of the top mip, pixels.
    pub height: u32,
    /// Mip levels, at least 1.
    pub mips: u32,
    /// Pixel layout.
    pub layout: Layout,
}

/// Why a DDS header is unusable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DdsError {
    /// Shorter than the header.
    TooShort,
    /// Does not start with `DDS `.
    BadMagic,
    /// A header or pixel format size field is wrong.
    BadHeader,
    /// A side is zero or over [`MAX_SIDE`]; holds width and height.
    BadSize(u32, u32),
    /// Block-compressed but a side is not a multiple of 4; holds width and height.
    NotBlockAligned(u32, u32),
    /// More mips than the size allows; holds the count.
    BadMipCount(u32),
    /// An unknown four-character code.
    UnknownFourCc(String),
    /// An unknown DX10 `DXGI_FORMAT`.
    UnknownDxgi(u32),
    /// Uncompressed with an odd bit count.
    BadBitCount(u32),
    /// A volume texture, which tracks do not use.
    Volume,
    /// Less pixel data than the header needs; holds the bytes needed and present.
    Truncated(u64, u64),
    /// The header describes more data than any file could hold (a crafted array size).
    TooLarge,
}

impl fmt::Display for DdsError {
    /// A one-line description.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // One message per case.
        match self {
            Self::TooShort => write!(f, "too short for a DDS header"),
            Self::BadMagic => write!(f, "not a DDS file (no \"DDS \" magic)"),
            Self::BadHeader => write!(f, "DDS header or pixel format size is wrong"),
            Self::BadSize(w, h) => write!(f, "DDS size {w}x{h} is outside 1 to {MAX_SIDE}"),
            Self::NotBlockAligned(w, h) => {
                write!(
                    f,
                    "block-compressed DDS size {w}x{h} is not a multiple of 4"
                )
            }
            Self::BadMipCount(n) => write!(f, "DDS has {n} mips, more than its size allows"),
            Self::UnknownFourCc(c) => write!(f, "unknown DDS format {c:?}"),
            Self::UnknownDxgi(n) => write!(f, "unknown DX10 DXGI format {n}"),
            Self::BadBitCount(n) => write!(f, "uncompressed DDS with {n} bits per pixel"),
            Self::Volume => write!(f, "volume DDS textures are not supported"),
            Self::TooLarge => write!(f, "DDS header describes an impossibly large texture"),
            Self::Truncated(need, have) => {
                write!(f, "DDS needs {need} bytes of pixel data but has {have}")
            }
        }
    }
}

impl std::error::Error for DdsError {}

/// A little-endian `u32` at `offset` (the caller has checked the length).
fn word(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ])
}

/// The layout of a four-character code.
fn fourcc_layout(code: [u8; 4]) -> Result<Layout, DdsError> {
    match &code {
        b"DXT1" | b"ATI1" | b"BC4U" | b"BC4S" => Ok(Layout::Blocks(8)),
        b"DXT2" | b"DXT3" | b"DXT4" | b"DXT5" | b"ATI2" | b"BC5U" | b"BC5S" => {
            Ok(Layout::Blocks(16))
        }
        _ => Err(DdsError::UnknownFourCc(
            String::from_utf8_lossy(&code).into_owned(),
        )),
    }
}

/// The layout of a DX10 `DXGI_FORMAT` (the families AC's renderer uses).
fn dxgi_layout(format: u32) -> Result<Layout, DdsError> {
    match format {
        70..=72 | 79..=81 => Ok(Layout::Blocks(8)),
        73..=78 | 82..=84 | 94..=99 => Ok(Layout::Blocks(16)),
        2 => Ok(Layout::Pixels(16)),
        10 => Ok(Layout::Pixels(8)),
        27..=29 | 87 | 88 | 90..=93 => Ok(Layout::Pixels(4)),
        85 | 86 => Ok(Layout::Pixels(2)),
        61 => Ok(Layout::Pixels(1)),
        other => Err(DdsError::UnknownDxgi(other)),
    }
}

/// Bytes one mip of `width` x `height` takes.
///
/// Sides are at most [`MAX_SIDE`] and units at most 16 bytes, so this fits a `u64` easily.
fn mip_bytes(layout: Layout, width: u32, height: u32) -> u64 {
    match layout {
        Layout::Blocks(block) => {
            let blocks = |side: u32| u64::from(side.div_ceil(BLOCK_SIDE).max(1));
            blocks(width) * blocks(height) * block as u64
        }
        Layout::Pixels(bpp) => u64::from(width) * u64::from(height) * bpp as u64,
    }
}

/// Bytes the whole mip chain takes for one face.
///
/// At most 32 mips of at most `MAX_SIDE`² x 16 bytes each, so the sum fits a `u64`.
fn chain_bytes(info: &DdsInfo) -> u64 {
    // Each mip halves both sides, never below 1.
    (0..info.mips)
        .map(|level| {
            mip_bytes(
                info.layout,
                (info.width >> level).max(1),
                (info.height >> level).max(1),
            )
        })
        .sum()
}

/// Most mips a texture of this size can have.
fn max_mips(width: u32, height: u32) -> u32 {
    u32::BITS - width.max(height).leading_zeros()
}

/// The layout, data offset and face count from the pixel format (and DX10 header).
fn format(bytes: &[u8]) -> Result<(Layout, usize, u64), DdsError> {
    let flags = word(bytes, at::PF_FLAGS);
    let cube = word(bytes, at::CAPS2) & CAPS2_CUBEMAP != 0;
    let faces = if cube { CUBE_FACES } else { 1 };
    if flags & PF_FOURCC != 0 {
        let code: [u8; 4] = bytes[at::FOURCC..at::FOURCC + 4]
            .try_into()
            .unwrap_or_default();
        if &code != b"DX10" {
            return Ok((fourcc_layout(code)?, DATA_START, faces));
        }
        // The DX10 header follows: format, then array size and its own cube flag.
        if bytes.len() < DATA_START + DX10_HEADER {
            return Err(DdsError::TooShort);
        }
        let cube = word(bytes, at::DX10_MISC) & DX10_MISC_CUBE != 0;
        let array = u64::from(word(bytes, at::DX10_ARRAY).max(1));
        let faces = array * if cube { CUBE_FACES } else { 1 };
        return Ok((
            dxgi_layout(word(bytes, at::DXGI))?,
            DATA_START + DX10_HEADER,
            faces,
        ));
    }
    if flags & PF_UNCOMPRESSED != 0 {
        let bits = word(bytes, at::BIT_COUNT);
        if !BIT_COUNTS.contains(&bits) {
            return Err(DdsError::BadBitCount(bits));
        }
        return Ok((
            Layout::Pixels((bits / BYTE_BITS) as usize),
            DATA_START,
            faces,
        ));
    }
    Err(DdsError::UnknownFourCc(String::new()))
}

/// Checks a DDS file's header against its data and returns what it describes.
///
/// # Errors
/// The first [`DdsError`] found.
pub fn check_dds(bytes: &[u8]) -> Result<DdsInfo, DdsError> {
    // Fixed header: magic and self-declared sizes.
    if bytes.len() < DATA_START {
        return Err(DdsError::TooShort);
    }
    if &bytes[..MAGIC.len()] != MAGIC {
        return Err(DdsError::BadMagic);
    }
    if word(bytes, at::SIZE) != HEADER_SIZE || word(bytes, at::PF_SIZE) != PIXEL_FORMAT_SIZE {
        return Err(DdsError::BadHeader);
    }
    if word(bytes, at::CAPS2) & CAPS2_VOLUME != 0 {
        return Err(DdsError::Volume);
    }
    // Size and mips.
    let (width, height) = (word(bytes, at::WIDTH), word(bytes, at::HEIGHT));
    if !(1..=MAX_SIDE).contains(&width) || !(1..=MAX_SIDE).contains(&height) {
        return Err(DdsError::BadSize(width, height));
    }
    let declared = if word(bytes, at::FLAGS) & FLAG_MIPMAPCOUNT != 0 {
        word(bytes, at::MIPS)
    } else {
        1
    };
    let mips = declared.max(1);
    if mips > max_mips(width, height) {
        return Err(DdsError::BadMipCount(mips));
    }
    // Format, then enough data for every face's mip chain.
    let (layout, start, faces) = format(bytes)?;
    if matches!(layout, Layout::Blocks(_)) && (width % BLOCK_SIDE != 0 || height % BLOCK_SIDE != 0)
    {
        return Err(DdsError::NotBlockAligned(width, height));
    }
    let info = DdsInfo {
        width,
        height,
        mips,
        layout,
    };
    // A crafted array size can make this overflow even a u64: that is never a real texture.
    let need = chain_bytes(&info)
        .checked_mul(faces)
        .ok_or(DdsError::TooLarge)?;
    let have = bytes.len().saturating_sub(start) as u64;
    if have < need {
        return Err(DdsError::Truncated(need, have));
    }
    Ok(info)
}

#[cfg(test)]
mod tests;
