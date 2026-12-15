//! PNG encoding for the map and UI images.

use std::fmt;

use super::Image;

/// Why an image could not be encoded as PNG.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PngError(String);

impl fmt::Display for PngError {
    /// A one-line description for logs and the UI.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "PNG encoding failed: {}", self.0)
    }
}

impl std::error::Error for PngError {}

/// Wraps any encoder, decoder or image error.
fn png_err(e: impl std::fmt::Display) -> PngError {
    PngError(e.to_string())
}

/// Encodes `image` as an 8-bit RGBA PNG.
///
/// # Errors
/// [`PngError`] if the encoder rejects the image.
pub fn encode_png(image: &Image) -> Result<Vec<u8>, PngError> {
    // Write header and pixels into an in-memory buffer.
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, image.width(), image.height());
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(png_err)?;
    writer.write_image_data(image.rgba()).map_err(png_err)?;
    writer.finish().map_err(png_err)?;
    Ok(out)
}

/// Decodes an 8-bit RGBA PNG made by [`encode_png`], for round-trip checks.
///
/// # Errors
/// [`PngError`] for anything else.
pub fn decode_png(bytes: &[u8]) -> Result<Image, PngError> {
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes))
        .read_info()
        .map_err(png_err)?;
    let mut buffer = vec![
        0;
        reader
            .output_buffer_size()
            .ok_or(PngError("too large".into()))?
    ];
    let info = reader.next_frame(&mut buffer).map_err(png_err)?;
    if info.color_type != png::ColorType::Rgba || info.bit_depth != png::BitDepth::Eight {
        return Err(PngError("only 8-bit RGBA is supported".into()));
    }
    buffer.truncate(info.buffer_size());
    Image::new(info.width, info.height, buffer).map_err(png_err)
}

#[cfg(test)]
mod tests;
