//! Length limits that keep every element drawable (TRK-3): a corner squeezed
//! into too short a length would fold its inside edge over itself.

use super::defaults::{
    MIN_ELEMENT_LENGTH_M, MIN_INSIDE_EDGE_RADIUS_M, MIN_STRAIGHT_LENGTH_M, default_length_m,
};
use super::shapes::{Shape, width_multiplier};
use super::spec::ElementSpec;
use super::table::clamp_width;

/// Saved corners up to the hairpin (tightness 0 to 1) keep this older limit, so their
/// geometry never changes: the centreline radius is at least this many half widths.
const LEGACY_MIN_RADIUS_IN_HALF_WIDTHS: f64 = 1.5;
/// Slices used to find a shape's peak-to-mean curvature ratio.
const PEAK_SLICES: u32 = 200;
/// The length slider runs from a third of the default ...
const RANGE_MIN_FRACTION: f64 = 1.0 / 3.0;
/// ... to three times the default ...
const RANGE_MAX_FACTOR: f64 = 3.0;
/// ... and never tops out below this many metres.
const RANGE_MAX_FLOOR_M: f64 = 20.0;
/// A straight's length slider always ends here, metres, whatever its width, so the thumb
/// shows how long it is (U-03). Longer straights may still be typed.
pub const STRAIGHT_RANGE_MAX_M: f64 = 1000.0;

/// Ratio of a shape's peak curvature weight to its mean weight (1 for a flat shape).
fn peak_to_mean(shape: &Shape) -> f64 {
    let (mut peak, mut sum) = (0.0_f64, 0.0);
    for i in 0..=PEAK_SLICES {
        let w = shape.weight(f64::from(i) / f64::from(PEAK_SLICES)).abs();
        peak = peak.max(w);
        sum += w;
    }
    let mean = sum / f64::from(PEAK_SLICES + 1);
    if mean > 0.0 { peak / mean } else { 1.0 }
}

/// Shortest length at which an element's inside edge does not fold over, metres.
#[must_use]
pub fn minimum_length_m(element: &ElementSpec) -> f64 {
    // Widest half width reached, the turn it must make, and how peaky its curvature is.
    let (growth, past_hairpin) = match element {
        ElementSpec::Straight(_) => return MIN_STRAIGHT_LENGTH_M,
        ElementSpec::Corner(c) => (
            width_multiplier(c.width_change, 1.0).max(1.0),
            c.tightness > 1.0,
        ),
    };
    // Step 1: the widest half width reached.
    let half_width = clamp_width(element.width_m() * growth) / 2.0;
    // Step 2: tighter than a hairpin, the inside edge need only keep the minimum radius;
    // anything older keeps the original limit.
    let min_radius = if past_hairpin {
        half_width + MIN_INSIDE_EDGE_RADIUS_M
    } else {
        LEGACY_MIN_RADIUS_IN_HALF_WIDTHS * half_width
    };
    let shape = Shape::of(element);
    let turn = match shape {
        Shape::Corner { total_turn, .. } => total_turn.abs(),
        Shape::Straight => 0.0,
    };
    (turn * peak_to_mean(&shape) * min_radius).max(MIN_ELEMENT_LENGTH_M)
}

/// The length an element is built at: the set length or the default, never below the minimum.
#[must_use]
pub fn effective_length_m(element: &ElementSpec) -> f64 {
    // Corners always use radius × degrees.
    let set = match element {
        ElementSpec::Straight(s) => s.length_m,
        ElementSpec::Corner(_) => None,
    };
    let wanted = set
        .filter(|l| l.is_finite())
        .unwrap_or_else(|| default_length_m(element));
    wanted.max(minimum_length_m(element))
}

/// The range the length slider offers, `(min, max)` in metres. A straight's is fixed;
/// the others follow their size.
#[must_use]
pub fn length_range_m(element: &ElementSpec) -> (f64, f64) {
    if matches!(element, ElementSpec::Straight(_)) {
        return (MIN_STRAIGHT_LENGTH_M, STRAIGHT_RANGE_MAX_M);
    }
    let minimum = minimum_length_m(element);
    let base = default_length_m(element).max(minimum);
    let min = minimum.max(base * RANGE_MIN_FRACTION);
    (min, (base * RANGE_MAX_FACTOR).max(RANGE_MAX_FLOOR_M))
}

#[cfg(test)]
mod tests;
