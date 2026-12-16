//! Decoding a background photo's pixels (T-218): the editor draws the photo with
//! Godot's own decoder, but the export lays its pixels on the ground, so the core
//! reads the two formats the app stores (JPEG, which the app re-encodes every photo
//! to, and PNG) into a plain RGBA [`Image`].

use std::io::Cursor;

use super::PhotoError;
use crate::texture::Image;

/// Alpha of a decoded pixel that has none: fully opaque.
const OPAQUE: u8 = u8::MAX;
/// Media type of a JPEG image.
const JPEG_TYPE: &str = "image/jpeg";
/// Media type of a PNG image.
const PNG_TYPE: &str = "image/png";

/// Why an image's pixels could not be read: the format, or its damage.
fn undecodable(why: impl std::fmt::Display) -> PhotoError {
    PhotoError::Undecodable(why.to_string())
}

/// One pixel of a grey, grey and alpha, RGB or RGBA image as four-byte RGBA, or `None`
/// for any other layout.
fn expand_pixel(pixel: &[u8]) -> Option<[u8; 4]> {
    // Each layout has its own way of filling red, green, blue and alpha.
    match *pixel {
        [g] => Some([g, g, g, OPAQUE]),
        [g, a] => Some([g, g, g, a]),
        [r, g, b] => Some([r, g, b, OPAQUE]),
        [r, g, b, a] => Some([r, g, b, a]),
        _ => None,
    }
}

/// Spreads `pixels` of `channels` bytes each into four-byte RGBA pixels, or `None` for
/// a layout [`expand_pixel`] does not know (or no channels at all).
fn to_rgba(pixels: &[u8], channels: usize) -> Option<Vec<u8>> {
    // Every pixel must be a layout we know.
    let mut out = Vec::with_capacity(pixels.len() / channels.max(1) * 4);
    for pixel in pixels.chunks_exact(channels.max(1)) {
        out.extend(expand_pixel(pixel)?);
    }
    Some(out)
}

/// Reads a JPEG into RGBA.
fn decode_jpeg(bytes: &[u8]) -> Result<Image, PhotoError> {
    // Step 1: decode to the decoder's own channel layout, then read the size.
    let mut decoder = zune_jpeg::JpegDecoder::new(Cursor::new(bytes));
    let pixels = decoder.decode().map_err(undecodable)?;
    let Some(info) = decoder.info() else {
        return Err(undecodable("no image header"));
    };
    let (width, height) = (u32::from(info.width), u32::from(info.height));
    // Step 2: the channel count is what the buffer holds per pixel.
    let count = (width as usize) * (height as usize);
    let channels = pixels.len().checked_div(count).unwrap_or(0);
    let Some(rgba) = to_rgba(&pixels, channels) else {
        return Err(undecodable("odd pixel layout"));
    };
    Image::new(width, height, rgba).map_err(undecodable)
}

/// Reads a PNG of any 8 or 16 bit colour type into RGBA.
fn decode_any_png(bytes: &[u8]) -> Result<Image, PhotoError> {
    // Step 1: ask the decoder to expand palettes and narrow 16-bit samples to 8.
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().map_err(undecodable)?;
    let Some(size) = reader.output_buffer_size() else {
        return Err(undecodable("too large"));
    };
    let mut buffer = vec![0; size];
    let info = reader.next_frame(&mut buffer).map_err(undecodable)?;
    buffer.truncate(info.buffer_size());
    // Step 2: widen to four channels.
    let channels = info.color_type.samples();
    let Some(rgba) = to_rgba(&buffer, channels) else {
        return Err(undecodable("odd pixel layout"));
    };
    Image::new(info.width, info.height, rgba).map_err(undecodable)
}

/// The pixels of an encoded image of `media_type`.
///
/// # Errors
/// [`PhotoError::UnsupportedImage`] for a type other than JPEG or PNG, and
/// [`PhotoError::Undecodable`] when the bytes are not a good image of that type.
pub fn decode_image(media_type: &str, bytes: &[u8]) -> Result<Image, PhotoError> {
    match media_type {
        JPEG_TYPE => decode_jpeg(bytes),
        PNG_TYPE => decode_any_png(bytes),
        other => Err(PhotoError::UnsupportedImage(other.to_owned())),
    }
}

#[cfg(test)]
mod tests;
