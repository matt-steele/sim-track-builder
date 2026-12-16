//! Adaptive spacing for a road's cross-sections (T-025, MESH-1): a finely sampled
//! loop is thinned so frames sit close together only where the road needs them
//! (tight turns, crests and dips, changes in width, banking or profile) and up to
//! [`DEFAULT_MAX_STEP_M`] apart where it is plain.
//!
//! A frame is dropped when the mesh drawn straight between its neighbours would
//! pass within the tolerance of every point across the road at that frame. The
//! road mesh joins frames with straight edges, so that is exactly the error the
//! thinning adds. [`Centreline::thinned_with`] measures across a wider strip than
//! the road (the export passes the kerbs' outer edges), so frames stay wherever the
//! edge of that strip bends too. The first frame (the start line) is always kept, and the loop
//! is measured across its closing seam like any other stretch, so nothing opens a gap.

use super::Centreline;
use super::Frame;
use crate::math::Vec3;
use crate::surface::PROFILE_COLUMNS;

/// Default most a thinned road may stray from the fine road, metres.
pub const DEFAULT_TOLERANCE_M: f64 = 0.01;
/// Default widest gap between thinned frames, metres: the top of MESH-1's 0.5 to 2 m.
pub const DEFAULT_MAX_STEP_M: f64 = 2.0;
/// Slack on the widest gap, metres, so float noise in sample distances does not
/// drop a frame that sits exactly one gap along.
const STEP_SLACK_M: f64 = 1e-9;
/// Points compared across the road at each frame: one per profile column, so a
/// crown or camber's shape is followed as finely as it is defined.
const ACROSS_POINTS: usize = PROFILE_COLUMNS;

/// How far a thinned road may stray from the fine one, and how far apart its frames may be.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThinSpec {
    /// Most any point across the road may move, metres.
    tolerance_m: f64,
    /// Widest gap between kept frames along the lap, metres.
    max_step_m: f64,
}

impl ThinSpec {
    /// The export's settings: [`DEFAULT_TOLERANCE_M`] and [`DEFAULT_MAX_STEP_M`].
    pub const DEFAULT: Self = Self {
        tolerance_m: DEFAULT_TOLERANCE_M,
        max_step_m: DEFAULT_MAX_STEP_M,
    };

    /// Settings with the given tolerance and widest gap, both metres, or `None`
    /// unless both are positive finite numbers.
    #[must_use]
    pub fn new(tolerance_m: f64, max_step_m: f64) -> Option<Self> {
        // Zero, negative or non-finite values would keep every frame or none.
        let positive = |v: f64| v.is_finite() && v > 0.0;
        (positive(tolerance_m) && positive(max_step_m)).then_some(Self {
            tolerance_m,
            max_step_m,
        })
    }

    /// Most any point across the road may move, metres.
    #[must_use]
    pub fn tolerance_m(&self) -> f64 {
        self.tolerance_m
    }

    /// Widest gap between kept frames, metres.
    #[must_use]
    pub fn max_step_m(&self) -> f64 {
        self.max_step_m
    }
}

/// The lateral range a thinning compares across at a frame, `(low, high)` metres.
type Edges<'a> = &'a dyn Fn(&Frame) -> (f64, f64);

/// The road's own edges at `frame`: what [`Centreline::thinned`] compares across.
fn road_edges(frame: &Frame) -> (f64, f64) {
    (-frame.half_width_right, frame.half_width_left)
}

impl Centreline {
    /// The same loop with only the frames the road's shape needs, as `spec` allows.
    /// Frames are kept, never moved, so every kept frame is exactly a fine one; the
    /// first frame always stays, so the start line does not move.
    #[must_use]
    pub fn thinned(&self, spec: ThinSpec) -> Self {
        self.thinned_with(spec, &road_edges)
    }

    /// As [`Self::thinned`], comparing points across `edges` at each frame instead of
    /// the road alone (for example out to the kerbs' outer edges).
    #[must_use]
    pub fn thinned_with(&self, spec: ThinSpec, edges: Edges) -> Self {
        // Walk the loop, each time jumping as far ahead as the shape allows. An open
        // road ends on its last frame, which always stays.
        let (count, end) = (self.frames.len(), self.steps());
        let mut kept = vec![self.frames[0]];
        let mut from = 0;
        while from < end {
            from = self.furthest_reach(from, spec, edges);
            if from < count {
                kept.push(self.frames[from]);
            }
        }
        Self {
            frames: kept,
            ..*self
        }
    }

    /// The furthest frame index after `from` that a straight span from `from` can
    /// reach while every frame it skips stays within the tolerance. Index `len()`
    /// stands for the first frame again, one lap on; an open road reaches its last
    /// frame at most. Always at least `from + 1`.
    fn furthest_reach(&self, from: usize, spec: ThinSpec, edges: Edges) -> usize {
        // Grow the span one frame at a time until it is too long or too far off.
        let end = self.steps();
        let start = self.frames[from].distance;
        let mut reach = from + 1;
        while reach < end {
            let next = reach + 1;
            let too_long = self.lap_distance(next) - start > spec.max_step_m + STEP_SLACK_M;
            if too_long || !self.span_fits(from, next, spec.tolerance_m, edges) {
                break;
            }
            reach = next;
        }
        reach
    }

    /// Lap distance of frame `index`, where index `len()` is the first frame one lap on.
    fn lap_distance(&self, index: usize) -> f64 {
        // Only the wrapped first frame lies past the list.
        if index >= self.frames.len() {
            self.length
        } else {
            self.frames[index].distance
        }
    }

    /// True when every frame strictly between `from` and `to` lies within
    /// `tolerance_m` of the straight span joining them, at every point across `edges`.
    fn span_fits(&self, from: usize, to: usize, tolerance_m: f64, edges: Edges) -> bool {
        // Compare each skipped frame with the blend of the span's two ends.
        let (a, b) = (self.wrapped(from), self.wrapped(to));
        let (start, end) = (self.lap_distance(from), self.lap_distance(to));
        (from + 1..to).all(|k| {
            let blend = (self.lap_distance(k) - start) / (end - start);
            span_error(a, b, self.wrapped(k), blend, edges) <= tolerance_m
        })
    }
}

/// The largest gap, metres, between frame `mid` and the straight mesh from `a` to
/// `b` at `blend` (0 at `a`, 1 at `b`), over points spread evenly across `edges`
/// from the low (right) one to the high (left) one, as the road mesh's columns are.
fn span_error(a: &Frame, b: &Frame, mid: &Frame, blend: f64, edges: Edges) -> f64 {
    // The same share across each frame's own width, so a change in width counts too.
    (0..ACROSS_POINTS)
        .map(|j| j as f64 / (ACROSS_POINTS - 1) as f64)
        .map(|u| {
            let straight = across(a, u, edges).lerp(across(b, u, edges), blend);
            (across(mid, u, edges) - straight).length()
        })
        .fold(0.0, f64::max)
}

/// The ground point a share `u` of the way across `edges` at `frame`, 0 at the low
/// (right) edge and 1 at the high (left) one.
fn across(frame: &Frame, u: f64, edges: Edges) -> Vec3 {
    // Lateral offsets are positive to the left, so the right edge is negative.
    let (low, high) = edges(frame);
    let lateral = low + u * (high - low);
    frame.ground_point(lateral)
}

#[cfg(test)]
mod tests;
