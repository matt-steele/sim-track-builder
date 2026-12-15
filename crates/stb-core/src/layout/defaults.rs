//! Default element sizes derived from width and attributes (TRK-3 to TRK-5).
//! Wider track and faster corners give longer elements.

use super::spec::{ChicaneSpec, CornerSpec, ElementSpec};

/// Inside-edge radius of a hairpin, metres (TRK-4).
pub const HAIRPIN_INSIDE_RADIUS_M: f64 = 1.0;
/// Corner speed used when a value is not a number: medium.
pub const DEFAULT_TIGHTNESS: f64 = 0.5;
/// Chicane restriction used when a value is not a number: medium.
pub const DEFAULT_RESTRICTION: f64 = 0.5;
/// A straight is this many track widths long by default.
const STRAIGHT_WIDTHS: f64 = 6.0;
/// No element's default length is shorter than this, metres.
pub const MIN_ELEMENT_LENGTH_M: f64 = 2.0;
/// Shortest a straight may be set to, metres.
pub const MIN_STRAIGHT_LENGTH_M: f64 = 1.0;
/// The midpoint of every 0-to-1 slider, where the medium anchor sits.
const SLIDER_MID: f64 = 0.5;

/// Radius = factor × width + offset, at the fast, medium and hairpin slider points.
const RADIUS_ANCHORS: [(f64, f64); 3] = [(5.0, 10.0), (2.5, 5.0), (0.5, HAIRPIN_INSIDE_RADIUS_M)];

/// One chicane layout in track widths.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct ChicaneRule {
    /// Turn of each corner, degrees.
    pub turn_deg: f64,
    /// Radius of each corner, in track widths.
    pub radius_widths: f64,
    /// Straight link between the corners, in track widths.
    pub link_widths: f64,
}

/// Chicane layouts at the open, medium and tight slider points (TRK-5).
const CHICANE_ANCHORS: [ChicaneRule; 3] = [
    ChicaneRule {
        turn_deg: 25.0,
        radius_widths: 4.5,
        link_widths: 0.0,
    },
    ChicaneRule {
        turn_deg: 45.0,
        radius_widths: 2.4,
        link_widths: 0.0,
    },
    ChicaneRule {
        turn_deg: 65.0,
        radius_widths: 1.5,
        link_widths: 0.63,
    },
];

/// The two anchors either side of slider value `t` (clamped to 0..1, `fallback` if not a number)
/// and how far between them it sits.
fn between<T: Copy>(anchors: &[T; 3], t: f64, fallback: f64) -> (T, T, f64) {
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
fn mix(a: f64, b: f64, f: f64) -> f64 {
    a + (b - a) * f
}

/// The chicane layout at any restriction, blended between the anchors.
pub(super) fn chicane_rule(restriction: f64) -> ChicaneRule {
    let (from, to, f) = between(&CHICANE_ANCHORS, restriction, DEFAULT_RESTRICTION);
    ChicaneRule {
        turn_deg: mix(from.turn_deg, to.turn_deg, f),
        radius_widths: mix(from.radius_widths, to.radius_widths, f),
        link_widths: mix(from.link_widths, to.link_widths, f),
    }
}

/// How a chicane's length is shared: each lobe's turn (radians) and length fraction.
pub(super) fn chicane_layout(restriction: f64) -> (f64, f64) {
    // Arc length is radius × angle; both arcs and the link scale with width, so the fraction does not.
    let rule = chicane_rule(restriction);
    let lobe_turn = rule.turn_deg.to_radians();
    let arc = rule.radius_widths * lobe_turn;
    (lobe_turn, arc / (2.0 * arc + rule.link_widths))
}

/// Default centreline radius of a corner, metres.
#[must_use]
pub fn default_corner_radius(corner: &CornerSpec) -> f64 {
    let (from, to, f) = between(&RADIUS_ANCHORS, corner.tightness, DEFAULT_TIGHTNESS);
    mix(from.0, to.0, f) * corner.width_m + mix(from.1, to.1, f)
}

/// The radii a corner of `width_m` can have, `(tightest, widest)` in metres: the hairpin
/// end and the fast end of the slider (U-04).
#[must_use]
pub fn corner_radius_range(width_m: f64) -> (f64, f64) {
    let radius_at = |anchor: (f64, f64)| anchor.0 * width_m + anchor.1;
    (radius_at(RADIUS_ANCHORS[2]), radius_at(RADIUS_ANCHORS[0]))
}

/// The slider value (0 fast to 1 hairpin) that gives a corner of `width_m` a centreline
/// radius of `radius_m`; radii outside [`corner_radius_range`] give its nearest end.
/// The inverse of [`default_corner_radius`] (U-04).
#[must_use]
pub fn tightness_for_radius(width_m: f64, radius_m: f64) -> f64 {
    let (hairpin, fast) = corner_radius_range(width_m);
    let medium = RADIUS_ANCHORS[1].0 * width_m + RADIUS_ANCHORS[1].1;
    // Step 1: not a number counts as the medium radius.
    let radius = if radius_m.is_finite() {
        radius_m
    } else {
        medium
    };
    // Step 2: find which half of the slider holds it, then how far along that half.
    let tightness = if radius >= medium {
        SLIDER_MID * (fast - radius) / (fast - medium)
    } else {
        SLIDER_MID + SLIDER_MID * (medium - radius) / (medium - hairpin)
    };
    tightness.clamp(0.0, 1.0)
}

/// Default length of a chicane: two arcs and the link, metres.
fn default_chicane_length(chicane: &ChicaneSpec) -> f64 {
    let rule = chicane_rule(chicane.restriction);
    (2.0 * rule.radius_widths * rule.turn_deg.to_radians() + rule.link_widths) * chicane.width_m
}

/// The default length of any element, metres, never below [`MIN_ELEMENT_LENGTH_M`] (TRK-3).
#[must_use]
pub fn default_length_m(element: &ElementSpec) -> f64 {
    let length = match element {
        ElementSpec::Straight(s) => STRAIGHT_WIDTHS * s.width_m,
        ElementSpec::Chicane(c) => default_chicane_length(c),
        ElementSpec::Corner(c) => default_corner_radius(c) * c.turn_deg.to_radians(),
    };
    length.max(MIN_ELEMENT_LENGTH_M)
}

#[cfg(test)]
mod tests;
