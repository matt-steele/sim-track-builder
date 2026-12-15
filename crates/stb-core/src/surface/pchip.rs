//! Monotone cubic interpolation (PCHIP, Fritsch and Butland's slopes).
//!
//! The curve passes through every knot, is smooth (continuous slope), handles
//! uneven spacing and never overshoots: between two knots it stays between their
//! values, and where the data is level it stays level. Catmull-Rom curves
//! overshoot, so a crest set to 9 m would briefly reach 9.3 m; this one cannot.

use std::fmt;

/// Knots copied from each end of a periodic curve to the other, so slopes near
/// the seam see their true neighbours (each slope needs one neighbour each side,
/// and each segment needs the slopes of both its knots).
const PERIODIC_PADDING: usize = 2;

/// What the curve does past its first and last knots.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Ends {
    /// The curve repeats every `period` (a closed lap). Knots must lie in `0..period`.
    Periodic {
        /// The repeat length, e.g. the lap length in metres.
        period: f64,
    },
    /// The curve holds the end knots' values beyond them, arriving level (an open section).
    Clamped,
    /// Standard PCHIP ends: the end knots take the slope of their segment, so two
    /// knots make a straight line. The curve holds the end values beyond them.
    /// Used across the road, where a two-point camber must stay straight.
    Open,
}

/// Why a [`MonotoneCubic`] could not be built.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CurveError {
    /// No knots were given.
    Empty,
    /// A knot position or value is NaN or infinite.
    NotFinite,
    /// Two knots share a position, so the curve would need two values there.
    Duplicate,
    /// The period is not a positive finite number, or a knot lies outside `0..period`.
    BadPeriod,
}

impl fmt::Display for CurveError {
    /// A one-line description for logs and the UI.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // One message per case.
        match self {
            Self::Empty => write!(f, "a curve needs at least one point"),
            Self::NotFinite => write!(f, "curve points must be finite numbers"),
            Self::Duplicate => write!(f, "two curve points are at the same place"),
            Self::BadPeriod => write!(f, "curve points must lie within one lap"),
        }
    }
}

impl std::error::Error for CurveError {}

/// A smooth curve through `(x, y)` knots that never overshoots them.
#[derive(Debug, Clone, PartialEq)]
pub struct MonotoneCubic {
    /// Knot positions, ascending, including any periodic padding.
    xs: Vec<f64>,
    /// Knot values, matching `xs`.
    ys: Vec<f64>,
    /// The curve's slope at each knot.
    slopes: Vec<f64>,
    /// Behaviour past the ends.
    ends: Ends,
}

impl MonotoneCubic {
    /// A curve through `knots` (`(x, y)` pairs in any order).
    ///
    /// # Errors
    /// [`CurveError`] for no knots, non-finite numbers, two knots at one
    /// position, or (periodic) a bad period or a knot outside `0..period`.
    pub fn new(knots: &[(f64, f64)], ends: Ends) -> Result<Self, CurveError> {
        // Check, sort, and pad the knots, then work out the slopes once.
        let sorted = sorted_knots(knots, ends)?;
        let (xs, ys) = match ends {
            Ends::Periodic { period } => pad_periodic(&sorted, period),
            Ends::Clamped | Ends::Open => sorted.into_iter().unzip(),
        };
        let slopes = knot_slopes(&xs, &ys, ends);
        Ok(Self {
            xs,
            ys,
            slopes,
            ends,
        })
    }

    /// The curve's value at `x`.
    #[must_use]
    pub fn value(&self, x: f64) -> f64 {
        // A single knot is a constant; otherwise evaluate the Hermite segment.
        if self.xs.len() == 1 {
            return self.ys[0];
        }
        let (i, t, h) = self.locate(x);
        let (t2, t3) = (t * t, t * t * t);
        (2.0 * t3 - 3.0 * t2 + 1.0) * self.ys[i]
            + (t3 - 2.0 * t2 + t) * h * self.slopes[i]
            + (-2.0 * t3 + 3.0 * t2) * self.ys[i + 1]
            + (t3 - t2) * h * self.slopes[i + 1]
    }

    /// The curve's slope (dy/dx) at `x`. Zero past the ends of a clamped or open curve.
    #[must_use]
    pub fn slope(&self, x: f64) -> f64 {
        // Past a held end, or with one knot, the curve is level.
        if self.xs.len() == 1 || self.beyond_held_ends(x) {
            return 0.0;
        }
        // Differentiate the Hermite basis with respect to x (hence the 1/h on the values).
        let (i, t, h) = self.locate(x);
        let t2 = t * t;
        (6.0 * t2 - 6.0 * t) / h * self.ys[i]
            + (3.0 * t2 - 4.0 * t + 1.0) * self.slopes[i]
            + (-6.0 * t2 + 6.0 * t) / h * self.ys[i + 1]
            + (3.0 * t2 - 2.0 * t) * self.slopes[i + 1]
    }

    /// Whether `x` lies outside the knots of a curve that holds its end values.
    fn beyond_held_ends(&self, x: f64) -> bool {
        // Periodic curves have no ends.
        !matches!(self.ends, Ends::Periodic { .. })
            && (x < self.xs[0] || x > self.xs[self.xs.len() - 1])
    }

    /// The segment index, the position within it (0 to 1) and its length for `x`.
    fn locate(&self, x: f64) -> (usize, f64, f64) {
        // Bring x into the knots' range: wrap a periodic curve, hold a clamped one.
        let last = self.xs.len() - 1;
        let x = match self.ends {
            Ends::Periodic { period } => x.rem_euclid(period),
            Ends::Clamped | Ends::Open => x.clamp(self.xs[0], self.xs[last]),
        };
        // The segment starts at the last knot at or before x, never the final knot.
        let i = self
            .xs
            .partition_point(|&k| k <= x)
            .saturating_sub(1)
            .min(last - 1);
        let h = self.xs[i + 1] - self.xs[i];
        (i, ((x - self.xs[i]) / h).clamp(0.0, 1.0), h)
    }
}

/// The knots checked and sorted by position.
fn sorted_knots(knots: &[(f64, f64)], ends: Ends) -> Result<Vec<(f64, f64)>, CurveError> {
    // Refuse anything that would divide by zero or poison the maths.
    if knots.is_empty() {
        return Err(CurveError::Empty);
    }
    if knots.iter().any(|(x, y)| !(x.is_finite() && y.is_finite())) {
        return Err(CurveError::NotFinite);
    }
    if let Ends::Periodic { period } = ends {
        let in_lap = knots.iter().all(|&(x, _)| (0.0..period).contains(&x));
        if !(period.is_finite() && period > 0.0 && in_lap) {
            return Err(CurveError::BadPeriod);
        }
    }
    let mut sorted = knots.to_vec();
    sorted.sort_by(|a, b| a.0.total_cmp(&b.0));
    if sorted
        .windows(2)
        .any(|pair| pair[0].0.total_cmp(&pair[1].0).is_eq())
    {
        return Err(CurveError::Duplicate);
    }
    Ok(sorted)
}

/// Copies up to two knots from each end to the other, one period away.
fn pad_periodic(sorted: &[(f64, f64)], period: f64) -> (Vec<f64>, Vec<f64>) {
    // Before: the last knots a period earlier; after: the first knots a period later.
    let n = sorted.len();
    let pad = PERIODIC_PADDING.min(n);
    let before = sorted[n - pad..].iter().map(|&(x, y)| (x - period, y));
    let after = sorted[..pad].iter().map(|&(x, y)| (x + period, y));
    before.chain(sorted.iter().copied()).chain(after).unzip()
}

/// Fritsch-Butland slopes: a weighted harmonic mean of the neighbouring secants,
/// zero at a peak, a dip or a level stretch, which is what prevents overshoot.
fn knot_slopes(xs: &[f64], ys: &[f64], ends: Ends) -> Vec<f64> {
    // Widths and secant slopes of each segment.
    let count = xs.len();
    let mut slopes = vec![0.0; count];
    if count < 2 {
        return slopes;
    }
    let widths: Vec<f64> = xs.windows(2).map(|p| p[1] - p[0]).collect();
    let secants: Vec<f64> = (0..count - 1)
        .map(|i| (ys[i + 1] - ys[i]) / widths[i])
        .collect();
    // Interior knots: only where the curve keeps going the same way.
    for i in 1..count - 1 {
        let (before, after) = (secants[i - 1], secants[i]);
        if before * after > 0.0 {
            let w_before = 2.0 * widths[i] + widths[i - 1];
            let w_after = widths[i] + 2.0 * widths[i - 1];
            slopes[i] = (w_before + w_after) / (w_before / before + w_after / after);
        }
    }
    // Periodic padding knots and open ends borrow the nearest secant; clamped ends arrive level.
    if matches!(ends, Ends::Periodic { .. } | Ends::Open) {
        slopes[0] = secants[0];
        slopes[count - 1] = secants[count - 2];
    }
    slopes
}

#[cfg(test)]
mod tests;
