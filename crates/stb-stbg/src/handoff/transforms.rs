//! World-space instance transforms (`placements/*.bin`): the handoff's counterpart of the
//! package's float32 instance buffers, kept in f64 so far-from-origin positions keep their
//! precision until the packager rebases them (STBG-3).

/// Floats per transform: the same 3x4 `MultiMesh` order as [`crate::instances::Transform`].
pub const FLOATS: usize = 12;
/// The first four bytes of a placements file.
pub const MAGIC: [u8; 4] = *b"STBP";
/// Layout major version.
pub const LAYOUT_MAJOR: u16 = 0;
/// Layout minor version.
pub const LAYOUT_MINOR: u16 = 1;
/// Header length in bytes (the data starts 16-byte aligned).
pub const HEADER_LEN: usize = 16;
/// Bytes per transform.
pub const BYTES_PER_TRANSFORM: usize = FLOATS * 8;

/// One world transform in `MultiMesh` order:
/// `bx.x, by.x, bz.x, o.x, bx.y, by.y, bz.y, o.y, bx.z, by.z, bz.z, o.z`, origin in world
/// metres.
pub type WorldTransform = [f64; FLOATS];

/// Writes a placements file holding `transforms`.
///
/// # Panics
/// If there are more than `u32::MAX` transforms, which no track comes near.
#[must_use]
pub fn encode_world_transforms(transforms: &[WorldTransform]) -> Vec<u8> {
    // Header: magic, layout version, count, floats per transform; then every f64 LE.
    let count = u32::try_from(transforms.len()).expect("count fits in u32");
    let mut bytes = Vec::with_capacity(HEADER_LEN + transforms.len() * BYTES_PER_TRANSFORM);
    bytes.extend_from_slice(&MAGIC);
    bytes.extend_from_slice(&LAYOUT_MAJOR.to_le_bytes());
    bytes.extend_from_slice(&LAYOUT_MINOR.to_le_bytes());
    bytes.extend_from_slice(&count.to_le_bytes());
    bytes.extend_from_slice(&(FLOATS as u32).to_le_bytes());
    for value in transforms.iter().flatten() {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    bytes
}

/// Reads a placements file and checks it holds `expected` transforms.
///
/// # Errors
/// When the magic, layout version, float count, count or file length is wrong, or any
/// number is not finite.
pub fn decode_world_transforms(bytes: &[u8], expected: u32) -> Result<Vec<WorldTransform>, String> {
    // Header first: magic, major version, count and floats per transform.
    if bytes.len() < HEADER_LEN || bytes[..4] != MAGIC {
        return Err("is not a placements file (bad magic)".into());
    }
    let word = |at: usize| u32::from_le_bytes(std::array::from_fn(|i| bytes[at + i]));
    if u16::from_le_bytes([bytes[4], bytes[5]]) != LAYOUT_MAJOR {
        return Err("has another layout major version".into());
    }
    let (count, floats) = (word(8), word(12));
    if floats as usize != FLOATS || count != expected {
        return Err(format!(
            "holds {count} transforms of {floats} floats, expected {expected} of {FLOATS}"
        ));
    }
    // The body must be exactly count records; every number must be finite.
    let body = &bytes[HEADER_LEN..];
    if body.len() != count as usize * BYTES_PER_TRANSFORM {
        return Err(format!(
            "is {} bytes, expected {}",
            bytes.len(),
            HEADER_LEN + count as usize * BYTES_PER_TRANSFORM
        ));
    }
    let mut out = Vec::with_capacity(count as usize);
    for record in body.chunks_exact(BYTES_PER_TRANSFORM) {
        let mut transform = [0.0; FLOATS];
        for (slot, raw) in transform.iter_mut().zip(record.chunks_exact(8)) {
            *slot = f64::from_le_bytes(std::array::from_fn(|i| raw[i]));
            if !slot.is_finite() {
                return Err("holds a number that is not finite".into());
            }
        }
        out.push(transform);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A transform with a recognisable value in every slot.
    fn sample(n: f64) -> WorldTransform {
        std::array::from_fn(|i| n + i as f64 * 0.5)
    }

    #[test]
    fn encode_then_decode_round_trips_with_the_exact_length() {
        let transforms = vec![sample(1.0), sample(1e7)];
        let bytes = encode_world_transforms(&transforms);
        assert_eq!(bytes.len(), HEADER_LEN + 2 * BYTES_PER_TRANSFORM);
        assert_eq!(
            decode_world_transforms(&bytes, 2).expect("decodes"),
            transforms
        );
    }

    #[test]
    fn decode_names_each_kind_of_damage() {
        let good = encode_world_transforms(&[sample(1.0)]);
        assert!(
            decode_world_transforms(&good[..8], 1)
                .unwrap_err()
                .contains("magic")
        );
        assert!(
            decode_world_transforms(&good, 2)
                .unwrap_err()
                .contains("expected 2")
        );
        assert!(
            decode_world_transforms(&good[..good.len() - 1], 1)
                .unwrap_err()
                .contains("bytes")
        );
        let mut major = good.clone();
        major[4] = 1;
        assert!(
            decode_world_transforms(&major, 1)
                .unwrap_err()
                .contains("major")
        );
        let mut nan = good;
        nan[HEADER_LEN..HEADER_LEN + 8].copy_from_slice(&f64::NAN.to_le_bytes());
        assert!(
            decode_world_transforms(&nan, 1)
                .unwrap_err()
                .contains("finite")
        );
    }
}
