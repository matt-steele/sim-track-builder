//! A small seeded random number generator (`SplitMix64`) for the tree scatter: the
//! same seed always gives the same numbers on every machine, with no dependency.

/// Added to the state on every draw: the 64-bit golden ratio, as `SplitMix64` uses.
const GOLDEN_GAMMA: u64 = 0x9E37_79B9_7F4A_7C15;
/// First multiplier of the output mix.
const MIX_1: u64 = 0xBF58_476D_1CE4_E5B9;
/// Second multiplier of the output mix.
const MIX_2: u64 = 0x94D0_49BB_1331_11EB;
/// Bits of a draw kept for a float in `[0, 1)`: an `f64` mantissa's worth.
const FLOAT_BITS: u32 = 53;

/// Scrambles `z` so that nearby inputs give unrelated outputs.
fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(MIX_1);
    z = (z ^ (z >> 27)).wrapping_mul(MIX_2);
    z ^ (z >> 31)
}

/// A stable id for the tree drawn at attempt `index` of a band seeded `seed`: the
/// same seed and attempt always give the same id, so later edits to single trees
/// can find them again after a regenerate.
#[must_use]
pub fn tree_id(seed: u32, index: u64) -> u64 {
    mix(u64::from(seed).wrapping_mul(GOLDEN_GAMMA) ^ mix(index.wrapping_add(GOLDEN_GAMMA)))
}

/// A seeded stream of random numbers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeededRng {
    /// The generator's state, advanced on every draw.
    state: u64,
}

impl SeededRng {
    /// A stream that starts from `seed`.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self { state: mix(seed) }
    }

    /// The next 64 random bits.
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(GOLDEN_GAMMA);
        mix(self.state)
    }

    /// The next number in `[0, 1)`, evenly spread.
    pub fn next_f64(&mut self) -> f64 {
        // The top bits are the best mixed; scale them to a fraction.
        (self.next_u64() >> (u64::BITS - FLOAT_BITS)) as f64 / (1u64 << FLOAT_BITS) as f64
    }

    /// The next number in `[low, high)`.
    pub fn range(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.next_f64()
    }
}

#[cfg(test)]
mod tests;
