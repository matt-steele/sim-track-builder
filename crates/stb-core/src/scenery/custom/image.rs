//! Turns the image bytes a model or a sign carries into PNG, whatever they were, so
//! what the track keeps is always a checked 8-bit RGBA PNG.

use crate::photo::decode_image;
use crate::texture::encode_png;

/// The PNG file's first bytes.
const PNG_MAGIC: &[u8] = &[0x89, b'P', b'N', b'G'];
/// The JPEG file's first bytes.
const JPEG_MAGIC: &[u8] = &[0xFF, 0xD8];
/// The media type of a PNG, as the photo decoder is asked for it.
const PNG_TYPE: &str = "image/png";
/// The media type of a JPEG.
const JPEG_TYPE: &str = "image/jpeg";

/// `bytes` as a PNG file: a PNG is decoded and written again (so what is kept is
/// always checked, 8-bit RGBA), and a JPEG is converted.
///
/// # Errors
/// The words for why it could not be done: an unknown type, or damaged bytes.
pub fn to_png(bytes: &[u8]) -> Result<Vec<u8>, String> {
    // Step 1: the type is told by the first bytes, never by the file name.
    let media = if bytes.starts_with(PNG_MAGIC) {
        PNG_TYPE
    } else if bytes.starts_with(JPEG_MAGIC) {
        JPEG_TYPE
    } else {
        return Err("only PNG and JPEG images are supported".to_owned());
    };
    // Step 2: decode and encode again.
    let image = decode_image(media, bytes).map_err(text)?;
    encode_png(&image).map_err(text)
}

/// An error as the text the caller shows.
fn text(error: impl std::fmt::Display) -> String {
    error.to_string()
}

#[cfg(test)]
pub(in crate::scenery::custom) mod tests;
