//! Instance buffers (`instances/*.bin`, STBG-FR-12): a 16-byte header, then float32 3x4
//! transforms in Godot `MultiMesh` order, little-endian, so the runtime hands the float data to
//! the engine without conversion. Layout: docs/stbg/0.1.0/FORMAT.md, Instance buffers.

/// The first four bytes of every instance buffer.
pub const MAGIC: [u8; 4] = *b"STBI";
/// Layout major version.
pub const LAYOUT_MAJOR: u16 = 0;
/// Layout minor version.
pub const LAYOUT_MINOR: u16 = 1;
/// Header length in bytes; keeps the float data 16-byte aligned.
pub const HEADER_LEN: usize = 16;
/// Floats per transform (3 rows of basis x, y, z and origin).
pub const FLOATS_PER_INSTANCE: usize = 12;
/// Bytes per transform.
pub const BYTES_PER_INSTANCE: usize = FLOATS_PER_INSTANCE * 4;

/// One chunk-local transform in `MultiMesh` order:
/// `bx.x, by.x, bz.x, o.x, bx.y, by.y, bz.y, o.y, bx.z, by.z, bz.z, o.z`.
pub type Transform = [f32; FLOATS_PER_INSTANCE];

/// The identity transform at chunk-local `origin`.
#[must_use]
pub fn translation(origin: [f32; 3]) -> Transform {
    // Unit basis columns with the origin in the last slot of each row.
    [
        1.0, 0.0, 0.0, origin[0], 0.0, 1.0, 0.0, origin[1], 0.0, 0.0, 1.0, origin[2],
    ]
}

/// The exact file length for `count` transforms.
#[must_use]
pub fn expected_len(count: u32) -> u64 {
    // Header plus one fixed-size record per instance.
    HEADER_LEN as u64 + u64::from(count) * BYTES_PER_INSTANCE as u64
}

/// Writes a buffer holding `transforms`.
///
/// # Panics
/// If there are more than `u32::MAX` transforms, which no track comes near.
#[must_use]
pub fn encode(transforms: &[Transform]) -> Vec<u8> {
    // Header: magic, layout version, count, floats per instance; then every float LE.
    let count = u32::try_from(transforms.len()).expect("instance count fits in u32");
    let mut bytes = Vec::with_capacity(expected_len(count) as usize);
    bytes.extend_from_slice(&MAGIC);
    bytes.extend_from_slice(&LAYOUT_MAJOR.to_le_bytes());
    bytes.extend_from_slice(&LAYOUT_MINOR.to_le_bytes());
    bytes.extend_from_slice(&count.to_le_bytes());
    bytes.extend_from_slice(&(FLOATS_PER_INSTANCE as u32).to_le_bytes());
    for value in transforms.iter().flatten() {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    bytes
}

/// Reads the header and returns the instance count it states.
///
/// # Errors
/// When the header is short, has another magic or layout major version, or another number
/// of floats per instance.
pub fn read_header(bytes: &[u8]) -> Result<u32, String> {
    // Check each header field in file order and say which one is wrong.
    let header = bytes
        .get(..HEADER_LEN)
        .ok_or("shorter than the 16-byte header")?;
    if header[..4] != MAGIC {
        return Err("does not start with STBI".into());
    }
    let major = u16::from_le_bytes([header[4], header[5]]);
    if major != LAYOUT_MAJOR {
        return Err(format!(
            "layout major version {major}, expected {LAYOUT_MAJOR}"
        ));
    }
    let floats = u32::from_le_bytes([header[12], header[13], header[14], header[15]]);
    if floats as usize != FLOATS_PER_INSTANCE {
        return Err(format!(
            "{floats} floats per instance, expected {FLOATS_PER_INSTANCE}"
        ));
    }
    Ok(u32::from_le_bytes([
        header[8], header[9], header[10], header[11],
    ]))
}

/// Reads a whole buffer back into transforms.
///
/// # Errors
/// When the header is wrong or the length does not match its count.
pub fn decode(bytes: &[u8]) -> Result<Vec<Transform>, String> {
    // Validate the header and the exact length before reading any float.
    let count = read_header(bytes)?;
    if bytes.len() as u64 != expected_len(count) {
        return Err(format!(
            "{} bytes, expected {} for {count} instances",
            bytes.len(),
            expected_len(count)
        ));
    }
    let transforms = bytes[HEADER_LEN..]
        .chunks_exact(BYTES_PER_INSTANCE)
        .map(|record| {
            let mut transform = [0.0; FLOATS_PER_INSTANCE];
            for (value, raw) in transform.iter_mut().zip(record.chunks_exact(4)) {
                *value = f32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]);
            }
            transform
        })
        .collect();
    Ok(transforms)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translation_puts_the_origin_last_in_each_row() {
        let t = translation([1.0, 2.0, 3.0]);
        assert_eq!([t[3], t[7], t[11]], [1.0, 2.0, 3.0]);
        assert_eq!([t[0], t[5], t[10]], [1.0, 1.0, 1.0]);
    }

    #[test]
    fn encode_and_decode_round_trip_with_the_documented_header() {
        let transforms = [translation([1.5, -2.0, 300.25]), translation([0.0; 3])];
        let bytes = encode(&transforms);
        assert_eq!(&bytes[..4], b"STBI");
        assert_eq!(bytes.len() as u64, expected_len(2));
        assert_eq!(read_header(&bytes), Ok(2));
        assert_eq!(decode(&bytes).expect("decodes"), transforms.to_vec());
        assert_eq!(
            decode(&encode(&[])).expect("empty"),
            Vec::<Transform>::new()
        );
    }

    #[test]
    fn read_header_and_decode_name_what_is_wrong() {
        let good = encode(&[translation([0.0; 3])]);
        assert!(read_header(&good[..8]).unwrap_err().contains("16-byte"));
        let mut magic = good.clone();
        magic[0] = b'X';
        assert!(read_header(&magic).unwrap_err().contains("STBI"));
        let mut major = good.clone();
        major[4] = 9;
        assert!(read_header(&major).unwrap_err().contains("major"));
        let mut floats = good.clone();
        floats[12] = 16;
        assert!(read_header(&floats).unwrap_err().contains("floats"));
        assert!(
            decode(&good[..good.len() - 4])
                .unwrap_err()
                .contains("expected 64")
        );
    }

    #[test]
    fn expected_len_is_header_plus_records() {
        assert_eq!(expected_len(0), 16);
        assert_eq!(expected_len(3), 16 + 3 * 48);
    }
}
