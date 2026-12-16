//! One BC1 colour block: 4x4 pixels as two RGB565 end colours and a 2-bit index
//! per pixel picking one of four colours on the line between them.
//!
//! The encoder is a principal-axis range fit: the end colours are the block's
//! extreme pixels along the direction its colours vary most, pulled in slightly
//! so the two middle colours land where pixels are. It always uses BC1's
//! four-colour mode (first end colour greater), which BC3's colour half also
//! requires. The decoder reads both modes, as any loader does.

/// Pixels in a block.
pub const BLOCK_PIXELS: usize = 16;
/// Bytes of an encoded colour block.
pub const COLOUR_BLOCK_BYTES: usize = 8;
/// Power iterations used to find the principal axis; four settle any 3x3 matrix
/// well enough to pick end colours.
const AXIS_ITERATIONS: usize = 4;
/// Share of the colour range trimmed from each end, as libsquish's range fit
/// does (1/16 of the range), so rounding does not push ends past the pixels.
const INSET_SHARE: f32 = 1.0 / 16.0;
/// Largest value of the 5-bit red and blue channels.
const MAX_5: f32 = 31.0;
/// Largest value of the 6-bit channel.
const MAX_6: f32 = 63.0;
/// Largest byte value as a float.
const MAX_BYTE: f32 = 255.0;

/// RGB as floats, 0 to 255.
type Rgb = [f32; 3];

/// Packs an RGB colour (0 to 255) into RGB565, rounding to the nearest step.
fn pack_565(c: Rgb) -> u16 {
    // Scale each channel to its bit depth, round and clamp.
    let q = |v: f32, max: f32| (v / MAX_BYTE * max).round().clamp(0.0, max) as u16;
    (q(c[0], MAX_5) << 11) | (q(c[1], MAX_6) << 5) | q(c[2], MAX_5)
}

/// Unpacks RGB565 to bytes, copying the high bits down as hardware does.
#[must_use]
pub fn unpack_565(c: u16) -> [u8; 3] {
    let (r, g, b) = ((c >> 11) & 0x1f, (c >> 5) & 0x3f, c & 0x1f);
    [
        ((r << 3) | (r >> 2)) as u8,
        ((g << 2) | (g >> 4)) as u8,
        ((b << 3) | (b >> 2)) as u8,
    ]
}

/// The direction the block's colours vary most, from the covariance matrix by
/// power iteration; `None` when every pixel has the same colour.
fn principal_axis(pixels: &[Rgb; BLOCK_PIXELS], mean: Rgb) -> Option<Rgb> {
    // Step 1: the covariance of the colours about their mean.
    let mut cov = [[0.0f32; 3]; 3];
    for p in pixels {
        let d = [p[0] - mean[0], p[1] - mean[1], p[2] - mean[2]];
        for (i, row) in cov.iter_mut().enumerate() {
            for (j, cell) in row.iter_mut().enumerate() {
                *cell += d[i] * d[j];
            }
        }
    }
    // Step 2: repeated multiplication turns a start vector towards the axis. The
    // start is the covariance row of the channel that varies most, which is never
    // square to the axis (a fixed start such as grey is, when red and green move
    // against each other).
    let widest = (0..3)
        .max_by(|&i, &j| cov[i][i].total_cmp(&cov[j][j]))
        .unwrap_or(0);
    let mut axis = cov[widest];
    for _ in 0..AXIS_ITERATIONS {
        let next = [0, 1, 2].map(|i| (0..3).map(|j| cov[i][j] * axis[j]).sum::<f32>());
        let len = next.iter().map(|v| v * v).sum::<f32>().sqrt();
        if len <= f32::EPSILON {
            return None;
        }
        axis = next.map(|v| v / len);
    }
    Some(axis)
}

/// The four palette colours of a block in four-colour mode.
fn palette(a: u16, b: u16) -> [Rgb; 4] {
    let (ca, cb) = (unpack_565(a).map(f32::from), unpack_565(b).map(f32::from));
    let mix = |wa: f32, wb: f32| [0, 1, 2].map(|i| (ca[i] * wa + cb[i] * wb) / 3.0);
    [ca, cb, mix(2.0, 1.0), mix(1.0, 2.0)]
}

/// Encodes 16 RGBA pixels (alpha ignored) as one colour block.
#[must_use]
pub fn encode_colour(rgba: &[[u8; 4]; BLOCK_PIXELS]) -> [u8; COLOUR_BLOCK_BYTES] {
    // Step 1: colours as floats, their mean, and the axis they spread along.
    let pixels = rgba.map(|p| [p[0], p[1], p[2]].map(f32::from));
    let mean = [0, 1, 2].map(|i| pixels.iter().map(|p| p[i]).sum::<f32>() / BLOCK_PIXELS as f32);
    let axis = principal_axis(&pixels, mean).unwrap_or([0.0; 3]);
    // Step 2: the extreme projections, inset, give the two end colours.
    let project = |p: &Rgb| (0..3).map(|i| (p[i] - mean[i]) * axis[i]).sum::<f32>();
    let (lo, hi) = pixels
        .iter()
        .map(project)
        .fold((0.0f32, 0.0f32), |(l, h), t| (l.min(t), h.max(t)));
    let inset = (hi - lo) * INSET_SHARE;
    let end = |t: f32| [0, 1, 2].map(|i| mean[i] + axis[i] * t);
    let (mut a, mut b) = (pack_565(end(hi - inset)), pack_565(end(lo + inset)));
    // Step 3: four-colour mode needs a > b; equal ends mean a flat block (all index 0).
    if a < b {
        (a, b) = (b, a);
    }
    let indices = if a == b {
        0
    } else {
        let colours = palette(a, b);
        pixels.iter().enumerate().fold(0u32, |bits, (n, p)| {
            let dist = |c: &Rgb| (0..3).map(|i| (p[i] - c[i]).powi(2)).sum::<f32>();
            let best = (0..4).min_by(|&x, &y| dist(&colours[x]).total_cmp(&dist(&colours[y])));
            bits | (best.unwrap_or(0) as u32) << (2 * n)
        })
    };
    let mut out = [0; COLOUR_BLOCK_BYTES];
    out[..2].copy_from_slice(&a.to_le_bytes());
    out[2..4].copy_from_slice(&b.to_le_bytes());
    out[4..].copy_from_slice(&indices.to_le_bytes());
    out
}

/// Decodes one colour block into 16 RGBA pixels. A BC1 block whose first end is
/// not greater is in three-colour mode (index 3 is transparent black); BC3's colour
/// half is always four-colour, whatever its ends, so it passes `four_colour_only`.
#[must_use]
pub fn decode_colour(block: &[u8], four_colour_only: bool) -> [[u8; 4]; BLOCK_PIXELS] {
    // Step 1: the end colours and the mode they select.
    let a = u16::from_le_bytes([block[0], block[1]]);
    let b = u16::from_le_bytes([block[2], block[3]]);
    let (ca, cb) = (unpack_565(a).map(u16::from), unpack_565(b).map(u16::from));
    let mix = |wa: u16, wb: u16, d: u16| [0, 1, 2].map(|i| ((ca[i] * wa + cb[i] * wb) / d) as u8);
    let opaque = |c: [u8; 3]| [c[0], c[1], c[2], u8::MAX];
    let colours = if a > b || four_colour_only {
        [
            opaque(unpack_565(a)),
            opaque(unpack_565(b)),
            opaque(mix(2, 1, 3)),
            opaque(mix(1, 2, 3)),
        ]
    } else {
        [
            opaque(unpack_565(a)),
            opaque(unpack_565(b)),
            opaque(mix(1, 1, 2)),
            [0; 4],
        ]
    };
    // Step 2: each pixel's 2-bit index picks its colour.
    let bits = u32::from_le_bytes([block[4], block[5], block[6], block[7]]);
    std::array::from_fn(|n| colours[((bits >> (2 * n)) & 0b11) as usize])
}

#[cfg(test)]
mod tests;
