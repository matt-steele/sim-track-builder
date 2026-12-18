//! Default element sizes derived from width and attributes (TRK-3 to TRK-5).
//! Wider track and faster corners give longer elements.

use super::spec::{CornerSpec, ElementSpec};

/// Inside-edge radius of a hairpin, metres (TRK-4).
pub const HAIRPIN_INSIDE_RADIUS_M: f64 = 1.0;
/// Tightest inside-edge radius a corner may be given, metres: one foot, past the hairpin
/// end of the slider. Tightness above 1 reaches it; 0 to 1 is unchanged, so saves keep
/// their geometry.
pub const MIN_INSIDE_EDGE_RADIUS_M: f64 = 0.3048;
/// Corner speed used when a value is not a number: medium.
pub const DEFAULT_TIGHTNESS: f64 = 0.5;
/// A straight is this many track widths long by default.
const STRAIGHT_WIDTHS: f64 = 6.0;
/// No element's default length is shorter than this, metres.
pub const MIN_ELEMENT_LENGTH_M: f64 = 2.0;
/// Shortest a straight may be set to, metres.
pub const MIN_STRAIGHT_LENGTH_M: f64 = 1.0;
/// The midpoint of every 0-to-1 slider, where the medium anchor sits.
const SLIDER_MID: f64 = 0.5;

/// Widest centreline radius a corner may be typed to, metres. The radius slider stops at
/// its fast end; a fast sweeper past it is typed, and saved as a tightness below 0 (T-147).
pub const MAX_CORNER_RADIUS_M: f64 = 2000.0;

/// Radius = factor × width + offset, at the fast, medium and hairpin slider points.
const RADIUS_ANCHORS: [(f64, f64); 3] = [(5.0, 10.0), (2.5, 5.0), (0.5, HAIRPIN_INSIDE_RADIUS_M)];

/// The two anchors either side of slider value `t` (clamped to 0..1, `fallback` if not a number)
/// and how far between them it sits.
pub(super) fn between<T: Copy>(anchors: &[T; 3], t: f64, fallback: f64) -> (T, T, f64) {
    // Below the midpoint blend the first two anchors, above it the last two.
    let t = if t.is_finite() {
        t.clamp(0.0, 1.0)
    } else {
        fallback
    };
    if t <= SLIDER_MID {
        (anchors[0], anchors[1], t / SLIDER_MID)
    } else {
        (anchors[1], anchors[2], (t - SLIDER_MID) / SLIDER_MID)
    }
}

/// Linear blend from `a` to `b` by `f`.
pub(super) fn mix(a: f64, b: f64, f: f64) -> f64 {
    a + (b - a) * f
}

/// Centreline radius of the tightest corner of `width_m`: its inside edge is
/// [`MIN_INSIDE_EDGE_RADIUS_M`], metres.
fn tightest_radius(width_m: f64) -> f64 {
    width_m / 2.0 + MIN_INSIDE_EDGE_RADIUS_M
}

/// The centreline radius at one anchor for track `width_m` wide, metres.
fn radius_at(anchor: (f64, f64), width_m: f64) -> f64 {
    anchor.0 * width_m + anchor.1
}

/// Default centreline radius of a corner, metres. A tightness below 0 is past the
/// slider's fast end: the fast half's straight line carries on, up to
/// [`MAX_CORNER_RADIUS_M`] (T-147).
#[must_use]
pub fn default_corner_radius(corner: &CornerSpec) -> f64 {
    // Step 1: past the fast end, extend the line from medium through fast.
    if corner.tightness < 0.0 {
        let fast = radius_at(RADIUS_ANCHORS[0], corner.width_m);
        let medium = radius_at(RADIUS_ANCHORS[1], corner.width_m);
        return mix(fast, medium, corner.tightness / SLIDER_MID).min(MAX_CORNER_RADIUS_M);
    }
    // Step 2: past the hairpin end, extend the line from medium through hairpin, down to
    // the tightest radius.
    if corner.tightness > 1.0 {
        let medium = radius_at(RADIUS_ANCHORS[1], corner.width_m);
        let hairpin = radius_at(RADIUS_ANCHORS[2], corner.width_m);
        let f = (corner.tightness - SLIDER_MID) / SLIDER_MID;
        return mix(medium, hairpin, f).max(tightest_radius(corner.width_m));
    }
    // Step 3: on the slider, blend the two anchors either side.
    let (from, to, f) = between(&RADIUS_ANCHORS, corner.tightness, DEFAULT_TIGHTNESS);
    mix(from.0, to.0, f) * corner.width_m + mix(from.1, to.1, f)
}

/// The radii a corner of `width_m` can have, `(tightest, widest)` in metres: a one-foot
/// inside edge and the fast end of the slider (U-04).
#[must_use]
pub fn corner_radius_range(width_m: f64) -> (f64, f64) {
    (
        tightest_radius(width_m),
        radius_at(RADIUS_ANCHORS[0], width_m),
    )
}

/// The slider value (0 fast to 1 hairpin) that gives a corner of `width_m` a centreline
/// radius of `radius_m`. A radius tighter than the hairpin gives a tightness above 1, down
/// to the tightest in [`corner_radius_range`]; one wider than the fast end gives a tightness below 0, up to
/// [`MAX_CORNER_RADIUS_M`] (T-147). The inverse of [`default_corner_radius`] (U-04).
#[must_use]
pub fn tightness_for_radius(width_m: f64, radius_m: f64) -> f64 {
    let (tightest, fast) = corner_radius_range(width_m);
    let hairpin = radius_at(RADIUS_ANCHORS[2], width_m);
    let medium = radius_at(RADIUS_ANCHORS[1], width_m);
    // Step 1: not a number counts as the medium radius; nothing is wider than the cap.
    let radius = if radius_m.is_finite() {
        radius_m.min(MAX_CORNER_RADIUS_M).max(tightest)
    } else {
        medium
    };
    // Step 2: find which half of the slider holds it, then how far along that half.
    let tightness = if radius >= medium {
        SLIDER_MID * (fast - radius) / (fast - medium)
    } else {
        SLIDER_MID + SLIDER_MID * (medium - radius) / (medium - hairpin)
    };
    // Step 3: wider than fast stays below 0; tighter than a hairpin goes above 1.
    tightness
}

/// The default length of any element, metres, never below [`MIN_ELEMENT_LENGTH_M`] (TRK-3).
#[must_use]
pub fn default_length_m(element: &ElementSpec) -> f64 {
    let length = match element {
        ElementSpec::Straight(s) => STRAIGHT_WIDTHS * s.width_m,
        ElementSpec::Corner(c) => default_corner_radius(c) * c.turn_deg.to_radians(),
    };
    length.max(MIN_ELEMENT_LENGTH_M)
}

#[cfg(test)]
mod tests;
