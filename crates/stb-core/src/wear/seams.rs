//! Pavement seams (T-225): the faint dark lines where one paving pass or one slab
//! meets the next. They are drawn into the road's macro image, whose rows run along
//! the road and whose columns run across it, so every seam is perpendicular to the
//! track edge by construction, wherever it falls (the asphalt photo's own cracks
//! used to be tiled in world space and all ran one way).

/// Seed of the generator that nudges each seam off the even grid, fixed so the
/// export and the 3D preview draw the same seams.
pub const SEAM_SEED: u64 = 0x5EA3;
/// Mean distance between neighbouring seams along the road, metres.
pub const SEAM_SPACING_M: f64 = 24.0;
/// Most a seam sits off its grid place, metres (under half the spacing, so seams
/// keep their order).
pub const SEAM_JITTER_M: f64 = 6.0;
/// Half the width of a seam's darkening, metres: about one texel of the default
/// macro image, so the line stays one soft texel wide.
pub const SEAM_HALF_WIDTH_M: f64 = 0.35;
/// How dark a seam is at its centre, as a share of the road's brightness it takes away.
pub const SEAM_DARKNESS: f64 = 0.22;
/// Multiplier of the 64-bit hash that scatters the seams (a splitmix constant).
const HASH_MULTIPLIER: u64 = 0x9E37_79B9_7F4A_7C15;
/// Shift that keeps a hash's best-mixed top bits.
const HASH_SHIFT: u32 = 40;
/// Number of distinct values the shifted hash takes, for scaling it to 0 to 1.
const HASH_RANGE: f64 = (1u64 << 24) as f64;

/// A deterministic number in -1 to 1 for seam number `index`.
#[must_use]
fn scatter(index: i64) -> f64 {
    // Step 1: mix the index with the seed.
    let mixed = (index as u64 ^ SEAM_SEED).wrapping_mul(HASH_MULTIPLIER);
    let mixed = (mixed ^ (mixed >> 32)).wrapping_mul(HASH_MULTIPLIER);
    // Step 2: keep the top bits and scale them to -1 to 1.
    let unit = (mixed >> HASH_SHIFT) as f64 / HASH_RANGE;
    unit * 2.0 - 1.0
}

/// Where seam number `index` lies along the road, metres.
#[must_use]
pub fn seam_at(index: i64) -> f64 {
    index as f64 * SEAM_SPACING_M + scatter(index) * SEAM_JITTER_M
}

/// How dark the pavement is from seams, 0 to [`SEAM_DARKNESS`], `along_m` metres
/// from the start of the lap: the nearest seam's soft line, the same at every place
/// across the road.
#[must_use]
pub fn seam_darkness(along_m: f64) -> f64 {
    // Step 1: the grid seam nearest the point and its two neighbours (a seam can have
    // drifted past its grid place by less than half the spacing).
    let nearest = (along_m / SEAM_SPACING_M).round() as i64;
    // Step 2: the closest seam's distance, and a triangle falloff over the half width.
    let gap = (nearest - 1..=nearest + 1)
        .map(|k| (along_m - seam_at(k)).abs())
        .fold(f64::INFINITY, f64::min);
    SEAM_DARKNESS * (1.0 - gap / SEAM_HALF_WIDTH_M).max(0.0)
}

#[cfg(test)]
mod tests;
