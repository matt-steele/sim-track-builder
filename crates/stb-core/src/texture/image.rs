//! A plain 8-bit RGBA image and the mip-map filter.

use std::fmt;

/// Why an [`Image`] could not be made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageError {
    /// Width or height is zero.
    Empty,
    /// The pixel buffer is not `width * height * 4` bytes.
    SizeMismatch,
    /// A side is longer than [`MAX_SIDE`].
    TooLarge,
}

/// Longest side an image may have, pixels. Keeps every size calculation in `u32`.
pub const MAX_SIDE: u32 = 16_384;

impl fmt::Display for ImageError {
    /// A one-line description for logs and the UI.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // One message per case.
        match self {
            Self::Empty => write!(f, "image width and height must be at least 1"),
            Self::SizeMismatch => write!(f, "image data is not width * height * 4 bytes"),
            Self::TooLarge => write!(f, "image sides may be at most {MAX_SIDE} pixels"),
        }
    }
}

impl std::error::Error for ImageError {}

/// An 8-bit image, four bytes per pixel in R, G, B, A order, rows top to bottom.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    /// Width in pixels.
    width: u32,
    /// Height in pixels.
    height: u32,
    /// `width * height * 4` bytes.
    rgba: Vec<u8>,
}

impl Image {
    /// An image from raw RGBA bytes.
    ///
    /// # Errors
    /// [`ImageError`] if a side is zero or over [`MAX_SIDE`], or the buffer has the wrong length.
    pub fn new(width: u32, height: u32, rgba: Vec<u8>) -> Result<Self, ImageError> {
        // Check the sides first, then that the buffer fits them exactly.
        if width == 0 || height == 0 {
            return Err(ImageError::Empty);
        }
        if width > MAX_SIDE || height > MAX_SIDE {
            return Err(ImageError::TooLarge);
        }
        if u64::try_from(rgba.len()) != Ok(u64::from(width) * u64::from(height) * 4) {
            return Err(ImageError::SizeMismatch);
        }
        Ok(Self {
            width,
            height,
            rgba,
        })
    }

    /// Width in pixels.
    #[must_use]
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Height in pixels.
    #[must_use]
    pub fn height(&self) -> u32 {
        self.height
    }

    /// The RGBA bytes, rows top to bottom.
    #[must_use]
    pub fn rgba(&self) -> &[u8] {
        &self.rgba
    }

    /// Half-size copy made by averaging each 2x2 block (sides never go below 1).
    #[must_use]
    pub fn half(&self) -> Self {
        // For each output pixel, average the (up to) four source pixels it covers.
        let (w, h) = ((self.width / 2).max(1), (self.height / 2).max(1));
        let mut out = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h {
            for x in 0..w {
                for channel in 0..4 {
                    out.push(self.average(x, y, channel));
                }
            }
        }
        Self {
            width: w,
            height: h,
            rgba: out,
        }
    }

    /// Average of the source pixels under output pixel `(x, y)`, for one channel.
    fn average(&self, x: u32, y: u32, channel: usize) -> u8 {
        // Pixels past the edge (odd sizes, or a side of 1) repeat the last row or column.
        let at = |px: u32, py: u32| {
            let (px, py) = (px.min(self.width - 1), py.min(self.height - 1));
            u32::from(self.rgba[((py * self.width + px) * 4) as usize + channel])
        };
        let sum = at(2 * x, 2 * y)
            + at(2 * x + 1, 2 * y)
            + at(2 * x, 2 * y + 1)
            + at(2 * x + 1, 2 * y + 1);
        ((sum + 2) / 4) as u8
    }
}

#[cfg(test)]
mod tests;
