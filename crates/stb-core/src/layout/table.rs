//! Integrates one element into a fine table of poses, curvature and width.
//! Heading is the integral of curvature and position the integral of heading;
//! corners are normalised so their heading change is exact (TRK-4).

use super::limits::effective_length_m;
use super::shapes::{Shape, width_multiplier};
use super::spec::{ElementSpec, Pose};

/// Narrowest track allowed, metres (TRK-2).
pub const MIN_WIDTH_M: f64 = 5.0;
/// Widest track allowed, metres (TRK-2).
pub const MAX_WIDTH_M: f64 = 20.0;
/// A corner's width profile never completes in less than this distance, metres.
const PROFILE_MIN_M: f64 = 10.0;
/// Target spacing of the fine table, metres.
const FINE_STEP_M: f64 = 0.02;
/// Fewest intervals in a table, so short elements stay smooth.
const MIN_STEPS: usize = 200;

/// Clamps a width into the allowed range.
#[must_use]
pub fn clamp_width(width_m: f64) -> f64 {
    width_m.clamp(MIN_WIDTH_M, MAX_WIDTH_M)
}

/// The width an element ends at, metres: only corners change width along their length (TRK-8).
#[must_use]
pub fn exit_width_m(element: &ElementSpec) -> f64 {
    let multiplier = match element {
        ElementSpec::Corner(c) => width_multiplier(c.width_change, 1.0),
        _ => 1.0,
    };
    clamp_width(element.width_m() * multiplier)
}

/// Fine samples through one element at evenly spaced `u`; every vector has `steps + 1` entries.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Table {
    /// Element length along the centreline, metres.
    pub length_m: f64,
    /// Number of intervals.
    pub steps: usize,
    /// East positions, metres.
    pub x: Vec<f64>,
    /// North positions, metres.
    pub y: Vec<f64>,
    /// Headings, radians, continuous (not wrapped).
    pub heading: Vec<f64>,
    /// Signed curvature, 1/m, positive left.
    pub curvature: Vec<f64>,
    /// Half track width, metres.
    pub half_width: Vec<f64>,
}

impl Table {
    /// The pose at entry `index`.
    pub(super) fn pose(&self, index: usize) -> Pose {
        Pose {
            x: self.x[index],
            y: self.y[index],
            heading: self.heading[index],
        }
    }

    /// The pose at the element's end.
    pub(super) fn end(&self) -> Pose {
        self.pose(self.steps)
    }

    /// Headings and curvature for a corner, scaled so the total turn is exact.
    fn fill_corner(&mut self, shape: &Shape, total_turn: f64) {
        // Cumulative weight at interval midpoints, then scale to the total turn.
        let n = self.steps as f64;
        let mut cumulative = vec![0.0; self.steps + 1];
        for i in 0..self.steps {
            cumulative[i + 1] = cumulative[i] + shape.weight((i as f64 + 0.5) / n);
        }
        let total = cumulative[self.steps];
        let start = self.heading[0];
        for (i, &sum) in cumulative.iter().enumerate() {
            let fraction = if total > 0.0 { sum / total } else { 0.0 };
            self.heading[i] = start + total_turn * fraction;
            self.curvature[i] = if total > 0.0 {
                total_turn * shape.weight(i as f64 / n) * n / (self.length_m * total)
            } else {
                0.0
            };
        }
    }

    /// Headings and curvature for a chicane: two equal opposite arcs, net turn exactly zero.
    fn fill_chicane(&mut self, shape: &Shape, first: f64, lobe_turn: f64, lobe_fraction: f64) {
        let start = self.heading[0];
        let lobe_curvature = lobe_turn / (lobe_fraction * self.length_m);
        for i in 0..=self.steps {
            let u = i as f64 / self.steps as f64;
            // Rises through the first arc, holds through the link, returns by u = 1.
            let progress = (u / lobe_fraction).min(1.0).min((1.0 - u) / lobe_fraction);
            self.heading[i] = start + first * lobe_turn * progress;
            self.curvature[i] = shape.weight(u) * lobe_curvature;
        }
    }

    /// Positions from headings, using each interval's mid heading.
    fn fill_positions(&mut self) {
        let ds = self.length_m / self.steps as f64;
        for i in 0..self.steps {
            let mid = f64::midpoint(self.heading[i], self.heading[i + 1]);
            self.x[i + 1] = self.x[i] + ds * mid.cos();
            self.y[i + 1] = self.y[i] + ds * mid.sin();
        }
    }

    /// The element's own half widths; joins are blended later across the track.
    fn fill_widths(&mut self, element: &ElementSpec) {
        let change = match element {
            ElementSpec::Corner(c) => c.width_change,
            _ => 0.0,
        };
        // The profile spans at least PROFILE_MIN_M so a short corner cannot pinch abruptly.
        let span = self.length_m.max(PROFILE_MIN_M);
        for i in 0..=self.steps {
            let u = i as f64 / self.steps as f64 * self.length_m / span;
            self.half_width[i] = clamp_width(element.width_m() * width_multiplier(change, u)) / 2.0;
        }
    }
}

/// Builds the fine table for one element starting at `start`.
pub(super) fn build_table(element: &ElementSpec, start: Pose) -> Table {
    let length_m = effective_length_m(element);
    let steps = ((length_m / FINE_STEP_M).ceil() as usize).max(MIN_STEPS);
    let zeros = || vec![0.0; steps + 1];
    let mut table = Table {
        length_m,
        steps,
        x: zeros(),
        y: zeros(),
        heading: zeros(),
        curvature: zeros(),
        half_width: zeros(),
    };
    (table.x[0], table.y[0], table.heading[0]) = (start.x, start.y, start.heading);
    let shape = Shape::of(element);
    match shape {
        Shape::Chicane {
            first,
            lobe_turn,
            lobe_fraction,
        } => {
            table.fill_chicane(&shape, first, lobe_turn, lobe_fraction);
        }
        Shape::Corner { total_turn, .. } => table.fill_corner(&shape, total_turn),
        Shape::Straight => table.fill_corner(&shape, 0.0),
    }
    table.fill_positions();
    table.fill_widths(element);
    table
}

#[cfg(test)]
mod tests;
