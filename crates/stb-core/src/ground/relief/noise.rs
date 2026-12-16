//! Seeded 2D gradient noise (T-042): the building block of generated relief. Lattice
//! corners get a pseudo-random unit gradient from a hash of their cell and the seed;
//! a point mixes its four corners' ramps with a quintic fade, so the noise and its
//! slope are continuous. The same seed and point always give the same value, on any
//! machine (the gradients and every step are plain arithmetic, no library trigonometry),
//! so a saved track rebuilds the same hills.

use std::f64::consts::FRAC_1_SQRT_2;

/// The largest magnitude [`gradient_noise`] can reach: half the diagonal of a unit cell
/// (a point at a cell's centre with every gradient aimed at it).
pub const NOISE_PEAK: f64 = FRAC_1_SQRT_2;

/// Odd multipliers that spread lattice coordinates and the seed across 64 bits before
/// mixing (the golden-ratio constant and two large primes).
const MIX_X: u64 = 0x9E37_79B9_7F4A_7C15;
/// See [`MIX_X`].
const MIX_Y: u64 = 0xC2B2_AE3D_27D4_EB4F;
/// See [`MIX_X`].
const MIX_SEED: u64 = 0x1656_67B1_9E37_79F9;
/// The finaliser's multipliers (splitmix64's), which make every input bit reach every
/// output bit.
const FINAL_A: u64 = 0xBF58_476D_1CE4_E5B9;
/// See [`FINAL_A`].
const FINAL_B: u64 = 0x94D0_49BB_1331_11EB;
/// The unit gradients a lattice corner picks from: 16 directions 22.5 degrees apart,
/// written out so every machine uses the same bits (a library `sin` or `cos` may differ
/// in the last bit between platforms).
const GRADIENTS: [(f64, f64); 16] = [
    (1.0, 0.0),
    (0.923_879_532_511_286_7, 0.382_683_432_365_089_8),
    (FRAC_1_SQRT_2, FRAC_1_SQRT_2),
    (0.382_683_432_365_089_8, 0.923_879_532_511_286_7),
    (0.0, 1.0),
    (-0.382_683_432_365_089_8, 0.923_879_532_511_286_7),
    (-FRAC_1_SQRT_2, FRAC_1_SQRT_2),
    (-0.923_879_532_511_286_7, 0.382_683_432_365_089_8),
    (-1.0, 0.0),
    (-0.923_879_532_511_286_7, -0.382_683_432_365_089_8),
    (-FRAC_1_SQRT_2, -FRAC_1_SQRT_2),
    (-0.382_683_432_365_089_8, -0.923_879_532_511_286_7),
    (0.0, -1.0),
    (0.382_683_432_365_089_8, -0.923_879_532_511_286_7),
    (FRAC_1_SQRT_2, -FRAC_1_SQRT_2),
    (0.923_879_532_511_286_7, -0.382_683_432_365_089_8),
];

/// A well-mixed 64-bit hash of lattice corner (`ix`, `iy`) under `seed`.
#[must_use]
pub fn corner_hash(ix: i64, iy: i64, seed: u32) -> u64 {
    // Spread each input, then finish with splitmix64's avalanche steps. The casts keep
    // the bits of a negative coordinate (two's complement), which is all a hash needs.
    #[allow(clippy::cast_sign_loss)]
    let mut h = (ix as u64).wrapping_mul(MIX_X)
        ^ (iy as u64).wrapping_mul(MIX_Y)
        ^ u64::from(seed).wrapping_mul(MIX_SEED);
    h ^= h >> 30;
    h = h.wrapping_mul(FINAL_A);
    h ^= h >> 27;
    h = h.wrapping_mul(FINAL_B);
    h ^ (h >> 31)
}

/// The unit gradient at lattice corner (`ix`, `iy`) under `seed`, as (x, y): one of
/// [`GRADIENTS`], picked by the hash's top bits.
#[must_use]
pub fn corner_gradient(ix: i64, iy: i64, seed: u32) -> (f64, f64) {
    // The top four bits pick one of the 16 directions; the shift leaves a value under 16.
    let bits = GRADIENTS.len().trailing_zeros();
    #[allow(clippy::cast_possible_truncation)]
    let index = (corner_hash(ix, iy, seed) >> (64 - bits)) as usize;
    GRADIENTS[index]
}

/// Perlin's quintic fade, 6t^5 - 15t^4 + 10t^3: 0 at 0, 1 at 1, with zero first and
/// second derivatives at both ends, so the noise has no creases at cell edges.
#[must_use]
pub fn fade(t: f64) -> f64 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

/// Gradient noise at (`x`, `y`) (lattice units) under `seed`: within
/// ±[`NOISE_PEAK`], zero on every lattice corner, smooth everywhere.
#[must_use]
pub fn gradient_noise(x: f64, y: f64, seed: u32) -> f64 {
    // Step 1: the cell and the position inside it.
    let (fx, fy) = (x.floor(), y.floor());
    let (tx, ty) = (x - fx, y - fy);
    // Lattice coordinates of usable relief stay far inside i64.
    #[allow(clippy::cast_possible_truncation)]
    let (ix, iy) = (fx as i64, fy as i64);
    // Step 2: each corner's ramp, its gradient dotted with the offset from the corner.
    let ramp = |cx: i64, cy: i64| {
        let (gx, gy) = corner_gradient(ix + cx, iy + cy, seed);
        #[allow(clippy::cast_precision_loss)]
        let (dx, dy) = (tx - cx as f64, ty - cy as f64);
        gx * dx + gy * dy
    };
    // Step 3: mix the four ramps, across then up, with the fade as the weight.
    let (u, v) = (fade(tx), fade(ty));
    let (south_west, north_west) = (ramp(0, 0), ramp(0, 1));
    let low = south_west + (ramp(1, 0) - south_west) * u;
    let high = north_west + (ramp(1, 1) - north_west) * u;
    low + (high - low) * v
}

#[cfg(test)]
mod tests;
