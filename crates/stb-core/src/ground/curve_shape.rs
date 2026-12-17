//! The shape a [`TerrainCurve`] gives the land, ready to be sampled many times: the
//! line through the curve's points as a centripetal Catmull-Rom (the same curve as the
//! drivable areas' boundaries), its heights eased along it by a monotone cubic over
//! the distance along the line (so a height never overshoots the points'), and boxes
//! round runs of its segments, indexed on a grid ([`index`]), so a ground node only
//! looks at the few runs that can reach it.
//!
//! At a plan point the bump is the line's height there times the cross profile of the
//! distance to the line: full height within half the flat top, then the terrain points'
//! smooth falloff over the falloff width. The line's height there is the segments'
//! heights at their nearest places, weighted by `1 / (d² + s²)²` with a softening `s`
//! of one land grid cell (and faded out with the profile). That is the line's height on
//! an even grade, within a few centimetres of it elsewhere on the line, and it keeps the
//! land continuous where a curve passes close to itself: a nearest-segment rule would
//! leave a step halfway between two legs of different heights, a highest-segment rule
//! would lift a sloping crest, and with no softening a curve meeting itself at two
//! heights would change height within a few centimetres there.

mod index;

use index::RunIndex;

use super::curve::smooth_curve;
use super::landform::falloff;
use super::terrain_curve::{CurvePoint, TerrainCurve};
use crate::layout::PlanPoint;
use crate::surface::{Ends, MonotoneCubic};

/// Spacing of the samples along a terrain curve, metres: half the land grid's spacing,
/// so the line is smooth wherever the land can show it.
pub const CURVE_STEP_M: f64 = 2.0;
/// Segments per box when skipping far parts of a curve.
const SEGMENTS_PER_BOX: usize = 16;
/// Added to each squared distance when weighting the line's heights, square metres: one
/// land grid cell (4 m) squared, so where a curve meets itself at two heights the land
/// changes between them over a few grid cells, not within one.
const WEIGHT_SOFTENING_M2: f64 = 16.0;

/// An axis-aligned box in the plan: (min east, min north, max east, max north).
#[derive(Debug, Clone, Copy, PartialEq)]
struct PlanBox([f64; 4]);

impl PlanBox {
    /// The smallest box holding every point of `points`, grown by `margin_m` all round.
    fn round(points: &[PlanPoint], margin_m: f64) -> Self {
        let start = [
            f64::INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NEG_INFINITY,
        ];
        let [x0, y0, x1, y1] = points.iter().fold(start, |b, p| {
            [b[0].min(p.0), b[1].min(p.1), b[2].max(p.0), b[3].max(p.1)]
        });
        Self([x0 - margin_m, y0 - margin_m, x1 + margin_m, y1 + margin_m])
    }

    /// Whether `p` is inside or on the box.
    fn contains(&self, p: PlanPoint) -> bool {
        let [x0, y0, x1, y1] = self.0;
        (x0..=x1).contains(&p.0) && (y0..=y1).contains(&p.1)
    }
}

/// A terrain curve sampled for the land.
#[derive(Debug, Clone, PartialEq)]
pub struct CurveShape {
    /// Plan positions along the line, about [`CURVE_STEP_M`] apart (at least two).
    line: Vec<PlanPoint>,
    /// The height at each of `line`'s samples, metres.
    heights: Vec<f64>,
    /// Boxes round each run of [`SEGMENTS_PER_BOX`] segments, grown by the reach.
    boxes: Vec<PlanBox>,
    /// The runs' boxes on a grid, for finding those near a ground node.
    index: RunIndex,
    /// The box round the whole line, grown by the reach.
    whole: PlanBox,
    /// Half the flat top, metres.
    half_top_m: f64,
    /// The falloff width, metres.
    falloff_m: f64,
}

impl CurveShape {
    /// The shape of `curve` (which should pass [`TerrainCurve::check`]).
    #[must_use]
    pub fn new(curve: &TerrainCurve) -> Self {
        // Step 1: the line through the points, with the sample index of each point.
        let knots: Vec<PlanPoint> = curve.points.iter().map(CurvePoint::plan).collect();
        let (mut line, at_knot) = smooth_curve(&knots, CURVE_STEP_M);
        // Step 2: heights eased along the distance travelled.
        let mut heights = sample_heights(curve, &line, &at_knot);
        // A single point is a segment of no length, so it still shapes the land.
        if line.len() == 1 {
            line.push(line[0]);
            heights.push(heights[0]);
        }
        // Step 3: boxes for skipping, grown by how far the shape reaches.
        let half_top_m = curve.top_width_m / 2.0;
        let reach = half_top_m + curve.falloff_m;
        let segments = line.len() - 1;
        let boxes: Vec<PlanBox> = (0..segments.div_ceil(SEGMENTS_PER_BOX))
            .map(|run| {
                let first = run * SEGMENTS_PER_BOX;
                let last = (first + SEGMENTS_PER_BOX).min(segments);
                PlanBox::round(&line[first..=last], reach)
            })
            .collect();
        Self {
            index: RunIndex::new(&boxes, reach),
            whole: PlanBox::round(&line, reach),
            line,
            heights,
            boxes,
            half_top_m,
            falloff_m: curve.falloff_m,
        }
    }

    /// The lowest and highest this curve can move the land, metres: its deepest sink
    /// (at most 0) and its highest raise (at least 0).
    #[must_use]
    pub fn height_range(&self) -> (f64, f64) {
        let low = self.heights.iter().copied().fold(0.0, f64::min);
        let high = self.heights.iter().copied().fold(0.0, f64::max);
        (low, high)
    }

    /// Share of the height left `d` metres from the line: full across the flat top,
    /// then the terrain points' falloff over the falloff width.
    fn profile(&self, d: f64) -> f64 {
        if d <= self.half_top_m {
            return 1.0;
        }
        falloff((d - self.half_top_m) / self.falloff_m)
    }
    /// How far the curve moves the land at plan point `p`, metres.
    #[must_use]
    pub fn bump_at(&self, p: PlanPoint) -> f64 {
        // Nothing reaches past the whole line's box.
        if !self.whole.contains(p) {
            return 0.0;
        }
        // The distance to the line, and its heights weighted towards the nearest places.
        let (mut nearest, mut weighted, mut weights) = (f64::INFINITY, 0.0, 0.0);
        for &run in self.index.runs_at(p) {
            if !self.boxes[run].contains(p) {
                continue;
            }
            let first = run * SEGMENTS_PER_BOX;
            let last = (first + SEGMENTS_PER_BOX).min(self.line.len() - 1);
            for i in first..last {
                let (d, t) = nearest_on(self.line[i], self.line[i + 1], p);
                let height = self.heights[i] + (self.heights[i + 1] - self.heights[i]) * t;
                let weight = self.profile(d) / (d * d + WEIGHT_SOFTENING_M2).powi(2);
                nearest = nearest.min(d);
                weighted += weight * height;
                weights += weight;
            }
        }
        // Out of reach of every segment: nothing.
        if weights <= 0.0 {
            return 0.0;
        }
        weighted / weights * self.profile(nearest)
    }
}

/// The height at each of `line`'s samples: a monotone cubic over the distance along the
/// line through each point's height (straight between two points, level past the ends).
fn sample_heights(curve: &TerrainCurve, line: &[PlanPoint], at_knot: &[usize]) -> Vec<f64> {
    // Step 1: distance travelled at each sample.
    let mut along = Vec::with_capacity(line.len());
    let mut travelled = 0.0;
    for (i, p) in line.iter().enumerate() {
        if i > 0 {
            travelled += (p.0 - line[i - 1].0).hypot(p.1 - line[i - 1].1);
        }
        along.push(travelled);
    }
    // Step 2: the heights through the points; points that share a place (an unchecked
    // curve) fall back to the first point's height.
    let knots: Vec<(f64, f64)> = at_knot
        .iter()
        .zip(&curve.points)
        .map(|(&i, p)| (along[i], p.height_m))
        .collect();
    let first = curve.points.first().map_or(0.0, |p| p.height_m);
    let eased = MonotoneCubic::new(&knots, Ends::Open).ok();
    along
        .iter()
        .map(|&s| eased.as_ref().map_or(first, |c| c.value(s)))
        .collect()
}

/// The distance from `p` to the segment `a`..`b`, and how far along it (0 to 1) the
/// nearest place is. A segment of no length is its start.
fn nearest_on(a: PlanPoint, b: PlanPoint, p: PlanPoint) -> (f64, f64) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let length_sq = dx * dx + dy * dy;
    let t = if length_sq > 0.0 {
        (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / length_sq).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let (nx, ny) = (a.0 + dx * t, a.1 + dy * t);
    ((p.0 - nx).hypot(p.1 - ny), t)
}

#[cfg(test)]
mod tests;
