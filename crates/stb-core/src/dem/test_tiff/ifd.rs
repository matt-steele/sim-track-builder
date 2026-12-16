//! The TIFF directory and Deflate encoding for the test writer.

use std::io::Write;

/// Appends a directory holding `tags` to `file` and points the header at it; values over
/// four bytes go after the directory.
pub(super) fn write_ifd(file: &mut Vec<u8>, tags: Vec<(u16, u16, Vec<u8>, u32)>) {
    // The directory starts on a word boundary; its out-of-line values follow it.
    if file.len() % 2 == 1 {
        file.push(0);
    }
    let start = file.len() as u32;
    file[4..8].copy_from_slice(&start.to_le_bytes());
    let mut extra_at = start + 2 + 12 * tags.len() as u32 + 4;
    let mut extra = Vec::new();
    file.extend((tags.len() as u16).to_le_bytes());
    for (id, ty, bytes, count) in tags {
        file.extend(id.to_le_bytes());
        file.extend(ty.to_le_bytes());
        file.extend(count.to_le_bytes());
        if bytes.len() <= 4 {
            let mut inline = bytes.clone();
            inline.resize(4, 0);
            file.extend(inline);
        } else {
            file.extend(extra_at.to_le_bytes());
            extra_at += bytes.len() as u32;
            extra.extend(bytes);
        }
    }
    file.extend(0u32.to_le_bytes());
    file.extend(extra);
}

/// `raw` as a zlib (TIFF Deflate) stream.
pub(super) fn deflate(raw: &[u8]) -> Vec<u8> {
    let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    encoder.write_all(raw).expect("in-memory write");
    encoder.finish().expect("in-memory write")
}
