//! How far before a corner the widest arc starts turning in, and how far after it
//! reaches the outside again (LINE-1).
//!
//! The widest arc through a constant-radius corner is the largest circle that touches
//! the outside edge on the way in, the inside edge at the apex, and the outside edge on
//! the way out. Its tangent points sit some distance before and after the corner itself;
//! that distance is the "lead". A port of the web app's `core/line/widest-arc.ts`.

use crate::layout::CornerFeature;

/// Turns sharper than this, in degrees, use this angle for the lead, so the tangent stays finite.
const MAX_LEAD_TURN_DEG: f64 = 170.0;

/// Distance the widest arc's tangent point lies outside the corner, along the centreline, metres.
///
/// `turn` is the corner's turn in radians, `radius_m` its mean centreline radius and
/// `usable_half_width_m` the half width less the edge margin. 0 for a corner that does not turn.
pub(super) fn widest_arc_lead(turn: f64, radius_m: f64, usable_half_width_m: f64) -> f64 {
    // Step 1: a corner that does not turn needs no lead.
    let theta = turn.abs().min(MAX_LEAD_TURN_DEG.to_radians());
    if theta <= 0.0 || usable_half_width_m <= 0.0 {
        return 0.0;
    }
    // Step 2: the outside edge lines meet at a vertex; the widest circle tangent to both
    // must also reach the inside edge on the bisector. Solve for its radius rho.
    let c = (theta / 2.0).cos();
    let outer = radius_m + usable_half_width_m;
    let inner = radius_m - usable_half_width_m;
    let rho = (outer / c - inner) / (1.0 / c - 1.0);
    // Step 3: tangent points are rho·tan(θ/2) from the vertex; the corner starts outer·tan(θ/2) from it.
    ((rho - outer) * (theta / 2.0).tan()).max(0.0)
}

/// The lead for a corner turning `turn` radians (absolute), using its mean radius.
pub(super) fn corner_lead(corner: &CornerFeature, turn: f64, usable_half_width_m: f64) -> f64 {
    // Mean radius = length / turn; a non-turning corner has no lead.
    let length = corner.end_s - corner.start_s;
    if turn > 0.0 {
        widest_arc_lead(turn, length / turn, usable_half_width_m)
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests;
