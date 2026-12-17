//! Guards for layouts read from files, and the width fade across a closed lap's seam.

use super::blend::WIDTH_BLEND_M;
use super::build::{LayoutError, LayoutSample, MAX_ELEMENTS};
use super::limits::effective_length_m;
use super::shapes::smootherstep;
use super::spec::{ElementSpec, TrackSpec};
use super::table::{MAX_WIDTH_M, MIN_WIDTH_M};

/// Longest layout accepted, metres, which bounds memory use (the fine tables hold 50 entries per metre).
pub const MAX_LAYOUT_LENGTH_M: f64 = 50_000.0;

/// Whether every number an element is built from is usable: finite, and a width the editor can set.
fn numbers_ok(element: &ElementSpec) -> bool {
    let width = element.width_m();
    let numbers: &[f64] = match element {
        ElementSpec::Straight(_) => &[width],
        ElementSpec::Corner(c) => &[
            width,
            c.tightness,
            c.turn_deg,
            c.radius_change,
            c.width_change,
        ],
    };
    // The width stays in the range the editor offers: the road is clamped to it already, but
    // grass, areas and default lengths read the raw width, so a huge one sized memory without bound.
    (MIN_WIDTH_M..=MAX_WIDTH_M).contains(&width) && numbers.iter().all(|n| n.is_finite())
}

/// Checks a layout before any memory is sized from it.
///
/// # Errors
/// [`LayoutError`] for a bad element count, a non-finite or non-positive number,
/// or a total length over [`MAX_LAYOUT_LENGTH_M`].
pub(super) fn validate(spec: &TrackSpec) -> Result<(), LayoutError> {
    let n = spec.elements.len();
    if n == 0 || n > MAX_ELEMENTS {
        return Err(LayoutError::BadElementCount(n));
    }
    if let Some(i) = spec.elements.iter().position(|e| !numbers_ok(e)) {
        return Err(LayoutError::BadNumber(i));
    }
    let start = spec.start.unwrap_or_default();
    let placement = [
        start.x,
        start.y,
        start.heading,
        spec.rotation_rad.unwrap_or(0.0),
    ];
    if !placement.iter().all(|n| n.is_finite()) {
        return Err(LayoutError::BadPlacement);
    }
    let total: f64 = spec.elements.iter().map(effective_length_m).sum();
    if !(total.is_finite() && total <= MAX_LAYOUT_LENGTH_M) {
        return Err(LayoutError::TooLong(total));
    }
    Ok(())
}

/// Fades the width step between the lap's end and its start into the first metres of the lap,
/// so a closed layout has no notch where it was joined. The last sample matches the new first.
pub(super) fn fade_seam(samples: &mut [LayoutSample]) {
    let last = samples.len() - 1;
    let jump = samples[last].half_width - samples[0].half_width;
    if jump == 0.0 {
        return;
    }
    for p in samples[..last]
        .iter_mut()
        .take_while(|p| p.s < WIDTH_BLEND_M)
    {
        p.half_width += jump * (1.0 - smootherstep(p.s / WIDTH_BLEND_M));
    }
    samples[last].half_width = samples[0].half_width;
}

#[cfg(test)]
mod tests;
