//! Where the land meets the road and the areas: every seam segment, bucketed into
//! square cells, so the land can find the seams near a point and their heights without
//! testing them all. The land holds a seam's height out to a shoulder, then blends
//! back to its own height; every seam in reach counts, so the height stays continuous
//! where the nearest seam changes ([`crate::terrain::BlendAccumulator`], T-127).

use std::collections::HashMap;

use crate::ground::GroundVertex;
use crate::layout::PlanPoint;
use crate::terrain::{BlendAccumulator, BlendSpec, SeamHit, SeamShape, facing};

/// The closest point of one seam segment to a point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NearestSeam {
    /// Plan distance to the seam, metres.
    pub distance_m: f64,
    /// The seam's height at its closest point, metres.
    pub height_m: f64,
    /// Unit plan vector from the point towards the closest point (zero when on it).
    pub toward: (f64, f64),
    /// Plan length of the seam segment, metres.
    pub length_m: f64,
    /// How squarely the segment faces the point (see [`facing`]).
    pub facing: f64,
    /// The seam's hold and falloff, when it has its own (T-228).
    pub shape: Option<SeamShape>,
    /// The rise per metre outward from the seam that the land carries over its hold (T-228).
    pub slope: f64,
}

impl NearestSeam {
    /// The seam as the blend sees it.
    #[must_use]
    pub fn hit(&self) -> SeamHit {
        SeamHit {
            distance_m: self.distance_m,
            height_m: self.height_m,
            toward: self.toward,
            length_m: self.length_m,
            facing: self.facing,
            shape: self.shape,
            slope: self.slope,
        }
    }
}

/// Seam segments bucketed for lookups within each segment's own reach.
#[derive(Debug, Clone)]
pub struct SeamIndex {
    /// Cell size, metres.
    cell_m: f64,
    /// Every segment's two ends.
    segments: Vec<[GroundVertex; 2]>,
    /// How far each segment reaches, metres.
    reaches: Vec<f64>,
    /// Each segment's own hold and falloff, if it has one (T-228).
    shapes: Vec<Option<SeamShape>>,
    /// The rise per metre outward beside each segment, held over its shape's hold (T-228).
    slopes: Vec<f64>,
    /// Per cell, the segments that come within their reach of it.
    cells: HashMap<(i64, i64), Vec<usize>>,
}

impl SeamIndex {
    /// An index of `segments` in cells `cell_m` (positive) wide, where `reach_of` says
    /// how far each segment reaches (a segment far above the ground reaches further).
    #[must_use]
    pub fn new(
        segments: Vec<[GroundVertex; 2]>,
        cell_m: f64,
        reach_of: impl Fn(&[GroundVertex; 2]) -> f64,
    ) -> Self {
        Self::with_shapes(segments, cell_m, |_| None, |segment, _| reach_of(segment))
    }

    /// [`Self::new`] where `shape_of` gives each segment its own hold and falloff (or
    /// none), and `reach_of` says how far a segment with that shape reaches (T-228).
    #[must_use]
    pub fn with_shapes(
        segments: Vec<[GroundVertex; 2]>,
        cell_m: f64,
        shape_of: impl Fn(&[GroundVertex; 2]) -> Option<(SeamShape, f64)>,
        reach_of: impl Fn(&[GroundVertex; 2], Option<SeamShape>) -> f64,
    ) -> Self {
        // Split each segment's (shape, outward slope) pair into the two parallel lists.
        let edges: Vec<Option<(SeamShape, f64)>> = segments.iter().map(shape_of).collect();
        let shapes: Vec<Option<SeamShape>> = edges.iter().map(|e| e.map(|(s, _)| s)).collect();
        let slopes: Vec<f64> = edges.iter().map(|e| e.map_or(0.0, |(_, k)| k)).collect();
        let reaches: Vec<f64> = segments
            .iter()
            .zip(&shapes)
            .map(|(segment, shape)| reach_of(segment, *shape))
            .collect();
        let mut index = Self {
            cell_m,
            segments,
            reaches,
            shapes,
            slopes,
            cells: HashMap::new(),
        };
        // A segment joins every cell its box, widened by its reach, touches.
        for (i, [a, b]) in index.segments.iter().enumerate() {
            let reach = index.reaches[i];
            let (lo, hi) = (
                index.key((a.x.min(b.x) - reach, a.y.min(b.y) - reach)),
                index.key((a.x.max(b.x) + reach, a.y.max(b.y) + reach)),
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
            (p.0 / self.cell_m).floor() as i64,
            (p.1 / self.cell_m).floor() as i64,
        )
    }

    /// Every seam segment within the reach of `p`, each as its closest point to `p`.
    pub fn near(&self, p: PlanPoint) -> impl Iterator<Item = NearestSeam> + '_ {
        self.cells
            .get(&self.key(p))
            .into_iter()
            .flatten()
            .map(move |&i| {
                let seam = NearestSeam {
                    shape: self.shapes[i],
                    slope: self.slopes[i],
                    ..closest_on(&self.segments[i], p)
                };
                (seam, self.reaches[i])
            })
            .filter(|(n, reach)| n.distance_m <= *reach)
            .map(|(n, _)| n)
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
    let distance_m = (p.0 - closest.0).hypot(p.1 - closest.1);
    let toward = if distance_m > 0.0 {
        (
            (closest.0 - p.0) / distance_m,
            (closest.1 - p.1) / distance_m,
        )
    } else {
        (0.0, 0.0)
    };
    NearestSeam {
        distance_m,
        height_m: from.height_m + (to.height_m - from.height_m) * along,
        toward,
        length_m: length2.sqrt(),
        facing: facing((dx, dy), toward),
        shape: None,
        slope: 0.0,
    }
}

/// The land's height at `p` where its natural height is `natural_m`: the natural
/// height blended into every seam of `index` in reach (see [`BlendSpec`]), which it
/// keeps with no seam in reach.
#[must_use]
pub fn conform(index: &SeamIndex, p: PlanPoint, natural_m: f64, spec: &BlendSpec) -> f64 {
    let mut blend = BlendAccumulator::default();
    for seam in index.near(p) {
        blend.add(spec, &seam.hit(), natural_m);
    }
    blend.height(spec, natural_m)
}

#[cfg(test)]
mod tests;
