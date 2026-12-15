//! Where the land meets the road and the areas: every seam segment, bucketed into
//! square cells, so the land can find the seams near a point and their heights without
//! testing them all. The land holds a seam's height out to a shoulder, then blends
//! back to its own height; every seam in reach counts, so the height stays continuous
//! where the nearest seam changes ([`crate::terrain::BlendAccumulator`], T-127).

use std::collections::HashMap;

use crate::ground::GroundVertex;
use crate::layout::PlanPoint;
use crate::terrain::{BlendAccumulator, BlendSpec};

/// The closest point of one seam segment to a point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NearestSeam {
    /// Plan distance to the seam, metres.
    pub distance_m: f64,
    /// The seam's height at its closest point, metres.
    pub height_m: f64,
}

/// Seam segments bucketed for nearest lookups within a fixed reach.
#[derive(Debug, Clone)]
pub struct SeamIndex {
    /// Farthest a lookup searches, metres; also the cell size.
    reach_m: f64,
    /// Every segment's two ends.
    segments: Vec<[GroundVertex; 2]>,
    /// Per cell, the segments that come within the reach of it.
    cells: HashMap<(i64, i64), Vec<usize>>,
}

impl SeamIndex {
    /// An index of `segments` for lookups up to `reach_m` (positive) away.
    #[must_use]
    pub fn new(segments: Vec<[GroundVertex; 2]>, reach_m: f64) -> Self {
        let mut index = Self {
            reach_m,
            segments,
            cells: HashMap::new(),
        };
        // A segment joins every cell its box, widened by the reach, touches.
        for (i, [a, b]) in index.segments.iter().enumerate() {
            let (lo, hi) = (
                index.key((a.x.min(b.x) - reach_m, a.y.min(b.y) - reach_m)),
                index.key((a.x.max(b.x) + reach_m, a.y.max(b.y) + reach_m)),
            );
            for cx in lo.0..=hi.0 {
                for cy in lo.1..=hi.1 {
                    index.cells.entry((cx, cy)).or_default().push(i);
                }
            }
        }
        index
    }

    /// The cell holding `p`.
    fn key(&self, p: PlanPoint) -> (i64, i64) {
        (
            (p.0 / self.reach_m).floor() as i64,
            (p.1 / self.reach_m).floor() as i64,
        )
    }

    /// Every seam segment within the reach of `p`, each as its closest point to `p`.
    pub fn near(&self, p: PlanPoint) -> impl Iterator<Item = NearestSeam> + '_ {
        self.cells
            .get(&self.key(p))
            .into_iter()
            .flatten()
            .map(move |&i| closest_on(&self.segments[i], p))
            .filter(|n| n.distance_m <= self.reach_m)
    }
}

/// The closest point to `p` on segment `[a, b]`: its distance and height.
fn closest_on([from, to]: &[GroundVertex; 2], p: PlanPoint) -> NearestSeam {
    // Project onto the segment in plan, clamped to its ends.
    let (dx, dy) = (to.x - from.x, to.y - from.y);
    let length2 = dx * dx + dy * dy;
    let along = if length2 > 0.0 {
        (((p.0 - from.x) * dx + (p.1 - from.y) * dy) / length2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let closest = (from.x + dx * along, from.y + dy * along);
    NearestSeam {
        distance_m: (p.0 - closest.0).hypot(p.1 - closest.1),
        height_m: from.height_m + (to.height_m - from.height_m) * along,
    }
}

/// The land's height at `p` where its natural height is `natural_m`: the natural
/// height blended into every seam of `index` in reach (see [`BlendSpec`]), which it
/// keeps with no seam in reach.
#[must_use]
pub fn conform(index: &SeamIndex, p: PlanPoint, natural_m: f64, spec: &BlendSpec) -> f64 {
    let mut blend = BlendAccumulator::default();
    for seam in index.near(p) {
        blend.add(spec, seam.distance_m, seam.height_m, natural_m);
    }
    blend.height(natural_m)
}

#[cfg(test)]
mod tests;
