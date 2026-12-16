//! Pavement seams (T-225): the faint dark lines where one paving pass or one slab
//! meets the next. They are drawn into the road's macro image, whose rows run along
//! the road and whose columns run across it, so every seam is perpendicular to the
//! track edge by construction, wherever it falls (the asphalt photo's own cracks
//! used to be tiled in world space and all ran one way).

/// Seed of the generator that nudges each seam off the even grid, fixed so the
/// export and the 3D preview draw the same seams.
pub const SEAM_SEED: u64 = 0x5EA3;
/// Wanted distance between neighbouring seams along the road, metres. A lap
/// stretches it a little so a whole number of seams fills the lap exactly.
pub const SEAM_SPACING_M: f64 = 24.0;
/// Most a seam sits off its grid place, as a share of the spacing (under half, so
/// seams keep their order).
pub const SEAM_JITTER_SHARE: f64 = 0.25;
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

/// Where the seams of one road lie along it: on an open road (a point-to-point
/// road or the pit lane) at the wanted spacing from its start, round a lap at a
/// spacing stretched to fit a whole number of seams, wrapping at the start line so
/// the gap across it is no shorter than any other.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SeamPlan {
    /// Distance between neighbouring grid places, metres.
    spacing_m: f64,
    /// The lap's length, metres, and the seams in it; `None` on an open road.
    lap: Option<(f64, i64)>,
}

impl SeamPlan {
    /// The seams of an open road: the wanted spacing, no wrap.
    #[must_use]
    pub fn open() -> Self {
        Self {
            spacing_m: SEAM_SPACING_M,
            lap: None,
        }
    }

    /// The seams of a lap `length_m` long: the whole number of seams (at least one)
    /// nearest the wanted spacing, evenly spread. A length that is not positive and
    /// finite gives an open plan, since there is no lap to wrap.
    #[must_use]
    pub fn closed(length_m: f64) -> Self {
        // Step 1: no usable lap, no wrap.
        if !(length_m.is_finite() && length_m > 0.0) {
            return Self::open();
        }
        // Step 2: a whole number of seams, and the spacing that fills the lap with them.
        let count = ((length_m / SEAM_SPACING_M).round() as i64).max(1);
        Self {
            spacing_m: length_m / count as f64,
            lap: Some((length_m, count)),
        }
    }

    /// Where seam number `index` lies along the road, metres. Round a lap the index
    /// wraps, so the seam after the last is the first one a lap on.
    #[must_use]
    pub fn at(&self, index: i64) -> f64 {
        // Step 1: the seam whose nudge this one takes (the same one a lap on).
        let key = self.lap.map_or(index, |(_, count)| index.rem_euclid(count));
        // Step 2: its grid place plus its nudge.
        index as f64 * self.spacing_m + scatter(key) * SEAM_JITTER_SHARE * self.spacing_m
    }

    /// How dark the pavement is from seams, 0 to [`SEAM_DARKNESS`], `along_m` metres
    /// from the start of the road: the nearest seam's soft line, the same at every
    /// place across the road.
    #[must_use]
    pub fn darkness(&self, along_m: f64) -> f64 {
        // Step 1: round a lap, any distance counts from the start line.
        let along = self
            .lap
            .map_or(along_m, |(length, _)| along_m.rem_euclid(length));
        // Step 2: the grid seam nearest the point and its two neighbours (a seam can
        // have drifted past its grid place by less than half the spacing).
        let nearest = (along / self.spacing_m).round() as i64;
        // Step 3: the closest seam's distance, and a triangle falloff over the half width.
        let gap = (nearest - 1..=nearest + 1)
            .map(|k| (along - self.at(k)).abs())
            .fold(f64::INFINITY, f64::min);
        SEAM_DARKNESS * (1.0 - gap / SEAM_HALF_WIDTH_M).max(0.0)
    }
}

#[cfg(test)]
mod tests;
