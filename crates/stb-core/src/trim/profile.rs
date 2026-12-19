//! The trim of one edge along the road: a smooth curve through its points that fades
//! to nothing beyond them.

use super::spec::FADE_M;
use crate::surface::{Ends, MonotoneCubic};

/// Knots closer than this are one knot, metres (so a curve is never asked for two
/// values at one place).
const MERGE_M: f64 = 1e-6;

/// One edge's trim along the road.
#[derive(Debug, Clone, PartialEq)]
pub struct TrimProfile {
    /// The curve; `None` when the edge has no points (no trim anywhere).
    curve: Option<MonotoneCubic>,
}

impl TrimProfile {
    /// The profile through `points` (`(distance along the road, trim)` pairs) on a road
    /// `length_m` long; on a circuit the points repeat each lap.
    #[must_use]
    pub fn new(points: &[(f64, f64)], length_m: f64, closed: bool) -> Self {
        if points.is_empty() {
            return Self { curve: None };
        }
        // Step 1: the points, with copies a lap either side on a circuit so the fade
        // across the start line sees its neighbours.
        let shifts: &[f64] = if closed {
            &[-length_m, 0.0, length_m]
        } else {
            &[0.0]
        };
        let mut all: Vec<(f64, f64)> = shifts
            .iter()
            .flat_map(|d| points.iter().map(move |p| (p.0 + d, p.1)))
            .collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        all.dedup_by(|b, a| (b.0 - a.0).abs() < MERGE_M);
        // Step 2: zero knots where the points are too far apart to reach each other.
        let curve = MonotoneCubic::new(&with_fades(&all), Ends::Clamped).ok();
        Self { curve }
    }

    /// The trim at distance `s`, metres.
    #[must_use]
    pub fn at(&self, s: f64) -> f64 {
        self.curve.as_ref().map_or(0.0, |c| c.value(s))
    }
}

/// `knots` with a zero knot [`FADE_M`] before the first and after the last, and in any
/// gap wider than twice [`FADE_M`] a zero knot [`FADE_M`] in from each side.
fn with_fades(knots: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut out = vec![(knots[0].0 - FADE_M, 0.0)];
    for (i, knot) in knots.iter().enumerate() {
        out.push(*knot);
        let reach = knots.get(i + 1).map_or(f64::INFINITY, |next| next.0);
        if reach - knot.0 > 2.0 * FADE_M {
            out.push((knot.0 + FADE_M, 0.0));
            if reach.is_finite() {
                out.push((reach - FADE_M, 0.0));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests;
