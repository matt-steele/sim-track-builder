//! Decodes PNG images of any colour type and bit depth, as AC's loader does,
//! to prove the whole file is readable. Pixels are discarded.

use std::io::Cursor;

/// Most pixels an image may have before it is refused unread (8192 x 8192),
/// so a hostile header cannot make the checker allocate gigabytes.
pub const MAX_PNG_PIXELS: u64 = 8192 * 8192;

/// Decodes the first frame of a PNG and returns its width and height.
///
/// # Errors
/// A message from the decoder, or one saying the image is too large.
pub fn png_size(bytes: &[u8]) -> Result<(u32, u32), String> {
    let mut reader = png::Decoder::new(Cursor::new(bytes))
        .read_info()
        .map_err(|e| format!("PNG: {e}"))?;
    let (width, height) = {
        let info = reader.info();
        (info.width, info.height)
    };
    // Check the size before allocating the frame buffer.
    if u64::from(width) * u64::from(height) > MAX_PNG_PIXELS {
        return Err(format!(
            "PNG is {width}x{height}, over {MAX_PNG_PIXELS} pixels"
        ));
    }
    let Some(size) = reader.output_buffer_size() else {
        return Err("PNG frame is too large".to_owned());
    };
    let mut buffer = vec![0; size];
    reader
        .next_frame(&mut buffer)
        .map_err(|e| format!("PNG: {e}"))?;
    Ok((width, height))
}

#[cfg(test)]
mod tests {
    use super::*;
    use stb_core::texture::{Image, encode_png};

    /// An RGB PNG of `width` x `height` at `depth`, with `pixel_bytes` bytes per pixel.
    fn encode(width: u32, height: u32, depth: png::BitDepth, pixel_bytes: usize) -> Vec<u8> {
        let mut out = Vec::new();
        let mut encoder = png::Encoder::new(&mut out, width, height);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(depth);
        let mut writer = encoder.write_header().unwrap();
        let bytes = (width * height) as usize * pixel_bytes;
        writer.write_image_data(&vec![0; bytes]).unwrap();
        drop(writer);
        out
    }

    /// The CRC-32 PNG chunks use (bitwise, so no table is needed).
    fn crc32(bytes: &[u8]) -> u32 {
        let mut crc = !0u32;
        for &b in bytes {
            crc ^= u32::from(b);
            for _ in 0..8 {
                crc = if crc & 1 == 1 {
                    (crc >> 1) ^ 0xEDB8_8320
                } else {
                    crc >> 1
                };
            }
        }
        !crc
    }

    #[test]
    fn decodes_any_colour_type() {
        // Our own RGBA images, and the 16-bit RGB kind Mugello's preview uses.
        let ours = encode_png(&Image::new(3, 2, vec![0; 24]).unwrap()).unwrap();
        assert_eq!(png_size(&ours), Ok((3, 2)));
        let rgb16 = encode(4, 5, png::BitDepth::Sixteen, 6);
        assert_eq!(png_size(&rgb16), Ok((4, 5)));
    }

    #[test]
    fn refuses_broken_and_huge_images() {
        // Junk, a cut-off file, and a header claiming too many pixels.
        assert!(png_size(b"nope").unwrap_err().starts_with("PNG:"));
        let ok = encode(4, 4, png::BitDepth::Eight, 3);
        assert!(png_size(&ok[..ok.len() - 20]).is_err());
        let mut huge = ok.clone();
        // IHDR's width and height sit at bytes 16..24, its CRC (over bytes 12..29) at 29..33.
        huge[16..20].copy_from_slice(&9000u32.to_be_bytes());
        huge[20..24].copy_from_slice(&9000u32.to_be_bytes());
        let crc = crc32(&huge[12..29]);
        huge[29..33].copy_from_slice(&crc.to_be_bytes());
        assert_eq!(
            png_size(&huge),
            Err(format!("PNG is 9000x9000, over {MAX_PNG_PIXELS} pixels"))
        );
    }
}
