//! Which edges of the areas run along a road's seam (T-212): the road's own seam is
//! already in the land, so the areas' edge there must not be added a second time.

use crate::ground::GroundVertex;
use crate::ground::pslg::MERGE_M;

/// How far from the line of a ring's edge a point may be, to count as on it, metres.
const ON_EDGE_M: f64 = MERGE_M;

/// Whether `p` lies on the segment from `a` to `b`, within [`ON_EDGE_M`].
fn on_segment(p: GroundVertex, a: GroundVertex, b: GroundVertex) -> bool {
    // The foot of the perpendicular, kept on the segment, and how far `p` is from it.
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let length2 = dx * dx + dy * dy;
    let t = if length2 > 0.0 {
        (((p.x - a.x) * dx + (p.y - a.y) * dy) / length2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (a.x + dx * t - p.x).hypot(a.y + dy * t - p.y) <= ON_EDGE_M
}

/// Whether the edge from `a` to `b` runs along an edge of one of the `chains`: both
/// its ends lie on the same chain edge.
pub(super) fn along_any_chain(
    a: GroundVertex,
    b: GroundVertex,
    chains: &[Vec<GroundVertex>],
) -> bool {
    chains.iter().any(|chain| {
        chain
            .windows(2)
            .any(|w| on_segment(a, w[0], w[1]) && on_segment(b, w[0], w[1]))
    })
}

#[cfg(test)]
mod tests;
