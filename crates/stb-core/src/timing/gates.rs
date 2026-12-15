//! Where the sector gates go on an exported lap: each sector line's share of the lap
//! from the start line, checked so that no two gates (the start/finish included) are
//! too close for AC to time a sector between them.

use std::fmt;

use super::model::MAX_SECTOR_LINES;

/// Where the sector lines go on a track that has never placed any: a third and two
/// thirds of the lap from the start line, as every export did before T-024.
pub const AUTOMATIC_SECTOR_FRACTIONS: [f64; MAX_SECTOR_LINES] = [1.0 / 3.0, 2.0 / 3.0];
/// Shortest sector allowed, metres: the least distance between two timing gates,
/// the start/finish line included. Long enough that a car is never across two
/// gates at once.
pub const MIN_GATE_GAP_M: f64 = 20.0;

/// Why the sector gates cannot be placed.
#[derive(Debug, Clone, PartialEq)]
pub enum TimingError {
    /// More sector lines than AC reads; holds how many were given.
    TooMany(usize),
    /// A share of the lap that is not a number between 0 and 1.
    OffLap,
    /// Two gates are closer than [`MIN_GATE_GAP_M`]; holds the shorter sector's
    /// length, metres.
    TooClose(f64),
}

impl fmt::Display for TimingError {
    /// A one-line description for logs and the UI.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // One message per case.
        match self {
            Self::TooMany(n) => write!(
                f,
                "{n} sector lines given; AC reads at most {MAX_SECTOR_LINES}"
            ),
            Self::OffLap => write!(f, "a sector line is not on the lap"),
            Self::TooClose(gap_m) => write!(
                f,
                "a sector is only {gap_m:.1} m long; keep sector lines at least {MIN_GATE_GAP_M:.0} m from each other and from the start line"
            ),
        }
    }
}

impl std::error::Error for TimingError {}

/// The share of a lap of `lap_m` metres from the start line at `start_s` to the place
/// at `s`, both measured on the same loop: 0 at the start line, rising to just under
/// 1 just before it. A lap that is not a positive length gives 0.
#[must_use]
pub fn lap_fraction(s: f64, start_s: f64, lap_m: f64) -> f64 {
    // Wrap the distance past the start line onto one lap, then scale it.
    if !(lap_m.is_finite() && lap_m > 0.0) {
        return 0.0;
    }
    (s - start_s).rem_euclid(lap_m) / lap_m
}

/// The distances of the sector gates along a lap of `lap_m` metres, in lap order,
/// from their shares of the lap (`fractions`, in any order).
///
/// # Errors
/// [`TimingError`] for more than [`MAX_SECTOR_LINES`] lines, a share outside 0 to 1,
/// or a sector (from the start line, between lines, or back to the start line)
/// shorter than [`MIN_GATE_GAP_M`].
pub fn sector_distances(fractions: &[f64], lap_m: f64) -> Result<Vec<f64>, TimingError> {
    // Count and range first, so the sort below only sees real numbers.
    if fractions.len() > MAX_SECTOR_LINES {
        return Err(TimingError::TooMany(fractions.len()));
    }
    if fractions.iter().any(|f| !(0.0..=1.0).contains(f)) {
        return Err(TimingError::OffLap);
    }
    let mut distances: Vec<f64> = fractions.iter().map(|f| f * lap_m).collect();
    distances.sort_by(f64::total_cmp);
    // Every sector, the first from the start line and the last back to it.
    let mut gates = vec![0.0];
    gates.extend(&distances);
    gates.push(lap_m);
    let shortest = gates
        .windows(2)
        .map(|w| w[1] - w[0])
        .fold(f64::INFINITY, f64::min);
    if shortest < MIN_GATE_GAP_M {
        return Err(TimingError::TooClose(shortest));
    }
    Ok(distances)
}

#[cfg(test)]
mod tests;
