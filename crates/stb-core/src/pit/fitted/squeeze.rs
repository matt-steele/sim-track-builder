//! A new pit lane on a short straight (T-263): when the usual gentle blends and the
//! default boxes do not fit the straight, the lane is squeezed to the room there is. The
//! edge tapers go, the gap to the road narrows a little, the blends take the tightest
//! bend that does not warn, and only as many boxes as the body holds are kept.

use super::MIN_BLEND_RADIUS_M;
use crate::pit::spec::PitLaneSpec;

/// The narrowest gap to the road a squeezed lane is given, metres.
pub const MIN_SQUEEZED_GAP_M: f64 = 1.0;
/// The shortest body worth building when squeezed, metres.
pub const MIN_SQUEEZED_BODY_M: f64 = 6.0;
/// The shortest blend a squeezed lane is given, metres.
const MIN_SQUEEZED_BLEND_M: f64 = 10.0;
/// How a squeezed blend's tightest radius follows its length and sideways step, measured
/// on built lanes: `L² / (SQUEEZED_SHAPE · step)`, a little looser than the 6 the gentle
/// blends are sized with.
const SQUEEZED_SHAPE: f64 = 5.0;
/// A squeezed blend's radius as a multiple of the one under which it warns: just clear of it.
const SQUEEZED_RADIUS_SHARE: f64 = 1.1;
/// The gaps tried, widest first, as shares of the way from the asked gap to the narrowest.
const GAP_STEPS: [f64; 3] = [0.0, 0.5, 1.0];
/// The first box sits this share of a box spacing from the body's end when squeezed.
const SQUEEZED_FIRST_SHARE: f64 = 0.5;

/// A lane tuned to a straight, and the room each merge takes beside the body, metres.
#[derive(Debug, Clone, PartialEq)]
pub struct Squeezed {
    /// The lane with its gap, tapers, flares and boxes set for the room.
    pub spec: PitLaneSpec,
    /// How far along the road each merge sits from the body's end.
    pub room_m: f64,
}

/// The length of the blend that steps `step_m` sideways with no bend tighter than the
/// squeezed radius, metres.
fn blend_length_m(step_m: f64) -> f64 {
    let radius = SQUEEZED_RADIUS_SHARE * MIN_BLEND_RADIUS_M;
    (SQUEEZED_SHAPE * step_m * radius)
        .sqrt()
        .max(MIN_SQUEEZED_BLEND_M)
}

/// How many boxes a body `body_m` long holds with the first `first_m` from each end and
/// `spacing_m` between, at least one.
pub(super) fn boxes_that_fit(body_m: f64, first_m: f64, spacing_m: f64) -> usize {
    let room = (body_m - 2.0 * first_m).max(0.0);
    // Truncation is the point: whole boxes only.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let more = (room / spacing_m).floor() as usize;
    more + 1
}

/// `base` fitted to a straight `straight_m` long: the widest gap whose blends leave a
/// body of at least [`MIN_SQUEEZED_BODY_M`], with the tapers dropped, the flares and area
/// tapers held to half a blend, and the boxes counted to the body. `None` when even the
/// narrowest gap leaves no such body (the lane then keeps its element-only default).
#[must_use]
pub fn squeezed(base: &PitLaneSpec, straight_m: f64) -> Option<Squeezed> {
    let body_half = base.elements[0].spec.width_m() / 2.0;
    for share in GAP_STEPS {
        // Step 1: the gap tried, and the blend that steps across it.
        let gap = base.anchor.gap_m - share * (base.anchor.gap_m - MIN_SQUEEZED_GAP_M).max(0.0);
        let step = gap + body_half - crate::pit::build::MOUTH_TIP_HALF_M;
        let room_m = blend_length_m(step);
        let body_m = straight_m - 2.0 * room_m;
        if body_m < MIN_SQUEEZED_BODY_M {
            continue;
        }
        // Step 2: no edge taper; the flare and area taper no longer than half a blend.
        let mut spec = base.clone();
        spec.anchor.gap_m = gap;
        for merge in [&mut spec.entry, &mut spec.exit] {
            merge.taper_m = 0.0;
            merge.flare_m = merge.flare_m.min(room_m / 2.0);
            merge.area_taper_m = merge.area_taper_m.min(room_m / 2.0).max(1.0);
        }
        // Step 3: the boxes the body holds, the first a half spacing in.
        let first = (spec.boxes.spacing_m * SQUEEZED_FIRST_SHARE)
            .min(spec.boxes.first_m)
            .min(body_m / 2.0);
        spec.boxes.first_m = first;
        spec.boxes.count =
            spec.boxes
                .count
                .min(boxes_that_fit(body_m, first, spec.boxes.spacing_m));
        return Some(Squeezed { spec, room_m });
    }
    None
}

#[cfg(test)]
mod tests;
