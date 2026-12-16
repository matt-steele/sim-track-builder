//! The land's falling edge (T-217): past the playable box (the seams' box plus the
//! margin, where the boundary wall stands) the land runs on for a skirt and sinks by
//! at least the wall's height, so the world seems to fall away beyond the wall and
//! the wall itself never needs to be seen.

use super::LandSpec;
use crate::layout::PlanPoint;

/// The share of the skirt over which the drop completes. The grid's staggered outer
/// rows can stand a little short of the skirt's full width, so the last tenth is level
/// and every edge point reaches the full drop.
pub(super) const DROP_COMPLETE_SHARE: f64 = 0.9;

/// The playable box and how the land falls away beyond it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Edge {
    /// The box's south-west corner, metres.
    pub(super) lo: PlanPoint,
    /// The box's north-east corner, metres.
    pub(super) hi: PlanPoint,
    /// Width of the falling skirt past the box, metres; zero means no skirt.
    pub(super) skirt_m: f64,
    /// How far the land has sunk by the skirt's end, metres.
    pub(super) drop_m: f64,
}

impl Edge {
    /// The edge of the land round seams whose box is `lo`..`hi`, under `spec`.
    pub(super) fn new(lo: PlanPoint, hi: PlanPoint, spec: &LandSpec) -> Self {
        // Step 1: the playable box is the seams' box widened by the margin.
        Self {
            lo: (lo.0 - spec.margin_m, lo.1 - spec.margin_m),
            hi: (hi.0 + spec.margin_m, hi.1 + spec.margin_m),
            skirt_m: spec.skirt_m,
            drop_m: spec.skirt_drop_m,
        }
    }

    /// How far `p` lies outside the playable box, metres (zero inside it).
    pub(super) fn outside_m(&self, p: PlanPoint) -> f64 {
        // Step 1: the gap past each side, the largest wins (a square falloff).
        let dx = (self.lo.0 - p.0).max(p.0 - self.hi.0).max(0.0);
        let dy = (self.lo.1 - p.1).max(p.1 - self.hi.1).max(0.0);
        dx.max(dy)
    }

    /// How far the land sinks at `p`, metres: nothing inside the box, then a smooth
    /// fall to `drop_m` over the skirt.
    pub(super) fn drop_at(&self, p: PlanPoint) -> f64 {
        if self.skirt_m <= 0.0 {
            return 0.0;
        }
        // Step 1: how far along the fall, then ease it (flat at both ends).
        let t = (self.outside_m(p) / (self.skirt_m * DROP_COMPLETE_SHARE)).clamp(0.0, 1.0);
        self.drop_m * t * t * (3.0 - 2.0 * t)
    }
}

#[cfg(test)]
mod tests;
