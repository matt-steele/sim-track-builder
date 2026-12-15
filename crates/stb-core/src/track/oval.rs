//! A flat oval: two straights joined by two half-circle turns. The M2 spike's
//! one hard-coded track, chosen because its geometry is exact and easy to check.

use std::f64::consts::PI;
use std::fmt;

use super::{Centreline, CentrelineError, CentrelineSource, Frame};
use crate::math::{UP, Vec3};

/// Default straight length, metres.
pub const DEFAULT_STRAIGHT_M: f64 = 500.0;
/// Default turn radius to the centreline, metres.
pub const DEFAULT_RADIUS_M: f64 = 150.0;
/// Default road width, metres (Mugello's is about 14).
pub const DEFAULT_WIDTH_M: f64 = 14.0;
/// Default distance between samples, metres.
pub const DEFAULT_SPACING_M: f64 = 5.0;
/// Fewest samples an oval may be cut into, so the turns still look round.
pub const MIN_SAMPLES: usize = 16;
/// Most samples an oval may be cut into, which bounds memory use.
pub const MAX_SAMPLES: usize = 200_000;

/// Which way the turns go, as seen along the direction of travel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Turn {
    /// Turns go towards [`Frame::side`] (the "left" of the track frame).
    Left,
    /// Turns go away from [`Frame::side`].
    Right,
}

/// A description of a flat oval. All lengths are metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OvalSpec {
    /// Length of each straight.
    pub straight_m: f64,
    /// Radius of each turn, to the centreline.
    pub radius_m: f64,
    /// Road width, centred on the centreline.
    pub width_m: f64,
    /// Largest distance between neighbouring samples.
    pub spacing_m: f64,
    /// Direction of the turns.
    pub turn: Turn,
}

impl Default for OvalSpec {
    /// A 500 m by 300 m oval, 14 m wide, sampled every 5 m.
    fn default() -> Self {
        Self {
            straight_m: DEFAULT_STRAIGHT_M,
            radius_m: DEFAULT_RADIUS_M,
            width_m: DEFAULT_WIDTH_M,
            spacing_m: DEFAULT_SPACING_M,
            turn: Turn::Left,
        }
    }
}

/// Why an [`OvalSpec`] is not usable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OvalError {
    /// A dimension is zero, negative, NaN or infinite; holds its name.
    NotPositive(&'static str),
    /// The road is wider than the turn: the inner edge would fold over itself.
    TooWide,
    /// The spacing would need more than [`MAX_SAMPLES`] samples.
    TooManySamples,
    /// The spacing is so coarse that fewer than [`MIN_SAMPLES`] samples result.
    SpacingTooCoarse,
    /// The sampled loop was rejected as a centreline.
    Centreline(CentrelineError),
}

impl fmt::Display for OvalError {
    /// A one-line description for logs and the UI.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // One message per case.
        match self {
            Self::NotPositive(what) => write!(f, "oval {what} must be a positive number"),
            Self::TooWide => write!(f, "oval road is wider than its turn radius allows"),
            Self::TooManySamples => write!(f, "oval spacing needs more than {MAX_SAMPLES} samples"),
            Self::SpacingTooCoarse => {
                write!(f, "oval spacing leaves fewer than {MIN_SAMPLES} samples")
            }
            Self::Centreline(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for OvalError {}

impl OvalSpec {
    /// Checks the dimensions and returns the number of samples the loop needs.
    ///
    /// # Errors
    /// [`OvalError`] for a non-positive dimension, a road too wide for its
    /// turn, or too many samples.
    pub fn sample_count(&self) -> Result<usize, OvalError> {
        // Every dimension must be a positive finite number.
        let dims = [
            ("straight length", self.straight_m),
            ("radius", self.radius_m),
            ("width", self.width_m),
            ("spacing", self.spacing_m),
        ];
        for (name, value) in dims {
            if !(value.is_finite() && value > 0.0) {
                return Err(OvalError::NotPositive(name));
            }
        }
        // The inner edge radius must stay positive.
        if self.width_m >= 2.0 * self.radius_m {
            return Err(OvalError::TooWide);
        }
        // Enough samples that none is further apart than the spacing.
        let n = (self.lap_length() / self.spacing_m).ceil();
        if n > MAX_SAMPLES as f64 {
            return Err(OvalError::TooManySamples);
        }
        if n < MIN_SAMPLES as f64 {
            return Err(OvalError::SpacingTooCoarse);
        }
        Ok(n as usize)
    }

    /// Lap length along the centreline, metres.
    #[must_use]
    pub fn lap_length(&self) -> f64 {
        2.0 * self.straight_m + 2.0 * PI * self.radius_m
    }

    /// The unit vector the turns bend towards, for travel along +X.
    fn turn_side(&self) -> Vec3 {
        // UP × X is the frame's side (-Z); a right turn goes the other way.
        let side = UP.cross(Vec3::new(1.0, 0.0, 0.0));
        match self.turn {
            Turn::Left => side,
            Turn::Right => -side,
        }
    }

    /// Position and direction of travel `s` metres along the lap (0 <= s < lap length).
    ///
    /// The lap is four pieces: straight, half turn, straight, half turn,
    /// starting at the origin heading +X.
    #[must_use]
    pub fn locate(&self, s: f64) -> (Vec3, Vec3) {
        let (len, radius) = (self.straight_m, self.radius_m);
        let turn = self.turn_side();
        let east = Vec3::new(1.0, 0.0, 0.0);
        let arc = PI * radius;
        // Walk the pieces: each has a start point, a start heading (0 or PI) and a length.
        let across = turn * (2.0 * radius);
        let pieces = [
            (Vec3::default(), 0.0, len, false),
            (east * len, 0.0, arc, true),
            (east * len + across, PI, len, false),
            (across, PI, arc, true),
        ];
        let mut rest = s;
        for (base, phi0, piece_len, is_arc) in pieces {
            if rest < piece_len {
                return if is_arc {
                    arc_point(base, phi0, turn, radius, rest)
                } else {
                    let dir = heading(phi0, turn);
                    (base + dir * rest, dir)
                };
            }
            rest -= piece_len;
        }
        // Rounding put us at the very end of the lap, which is the start.
        (Vec3::default(), east)
    }
}

/// Unit heading when rotated `phi` radians from +X towards the turn side `t`.
fn heading(phi: f64, t: Vec3) -> Vec3 {
    Vec3::new(1.0, 0.0, 0.0) * phi.cos() + t * phi.sin()
}

/// A point `along` metres into a half turn of radius `r` that starts at `base`
/// heading `phi0` and bends towards `t`. Returns the position and heading.
fn arc_point(base: Vec3, phi0: f64, t: Vec3, r: f64, along: f64) -> (Vec3, Vec3) {
    // Inward normal for a heading phi: the heading's derivative, -sin(phi) X + cos(phi) t.
    let x = Vec3::new(1.0, 0.0, 0.0);
    let normal = |phi: f64| x * -phi.sin() + t * phi.cos();
    // The centre sits one radius inward of the start; the point is one radius back from it.
    let centre = base + normal(phi0) * r;
    let phi = phi0 + along / r;
    (centre - normal(phi) * r, heading(phi, t))
}

impl CentrelineSource for OvalSpec {
    type Error = OvalError;

    /// Samples the oval at equal distances. The start line is the middle of the
    /// first straight, at `(straight / 2, 0, 0)` heading +X, so the grid and
    /// hotlap start behind it sit on straight road.
    fn centreline(&self) -> Result<Centreline, OvalError> {
        // Validate, then place `n` samples at equal steps round the lap.
        let n = self.sample_count()?;
        let length = self.lap_length();
        let step = length / n as f64;
        let half = self.width_m / 2.0;
        let start_offset = self.straight_m / 2.0;
        let frames = (0..n)
            .map(|i| {
                let s = i as f64 * step;
                let (position, forward) = self.locate((s + start_offset) % length);
                Frame::flat(position, forward, s, half, half)
            })
            .collect();
        Centreline::new(frames, length).map_err(OvalError::Centreline)
    }
}

#[cfg(test)]
mod tests;
