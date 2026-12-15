//! Best-fit placement: the turn and shift that move one set of plan points as
//! close as possible onto another (a weighted 2D Kabsch fit). The editor uses it
//! to keep a layout's overall position and heading steady while one element
//! changes, instead of swinging everything after it (VIZ-12).

use super::build::Layout;
use super::place::rotate_pose;
use super::spec::Pose;

/// A point in the plan view, metres `(x east, y north)`.
pub type PlanPoint = (f64, f64);

/// A turn about the origin, counter-clockwise, followed by a shift, in the plan view.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RigidMotion {
    /// Turn, radians counter-clockwise.
    pub angle: f64,
    /// Shift east after the turn, metres.
    pub dx: f64,
    /// Shift north after the turn, metres.
    pub dy: f64,
}

impl RigidMotion {
    /// The motion that leaves everything where it is.
    pub const IDENTITY: Self = Self {
        angle: 0.0,
        dx: 0.0,
        dy: 0.0,
    };

    /// Moves a pose: turns it about the origin (heading included), then shifts it.
    #[must_use]
    pub fn apply(&self, pose: Pose) -> Pose {
        let turned = rotate_pose(pose, self.angle);
        Pose {
            x: turned.x + self.dx,
            y: turned.y + self.dy,
            heading: turned.heading,
        }
    }
}

/// One point to be moved onto another, with how much it counts in the fit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PointPair {
    /// Where the point is now.
    pub from: PlanPoint,
    /// Where it should end up.
    pub to: PlanPoint,
    /// How much this pair counts; pairs with no weight are ignored.
    pub weight: f64,
}

/// Weighted mean of `pick` over `pairs`, with the total weight already known.
fn weighted_mean(pairs: &[PointPair], total: f64, pick: fn(&PointPair) -> PlanPoint) -> PlanPoint {
    let (x, y) = pairs.iter().fold((0.0, 0.0), |(x, y), p| {
        let (px, py) = pick(p);
        (x + p.weight * px, y + p.weight * py)
    });
    (x / total, y / total)
}

/// The rigid motion that moves every `from` point as close as it can get to its
/// `to` point, by weighted least squares. `None` when there is nothing to fit
/// (no pairs, no positive total weight) or the numbers are not usable.
#[must_use]
pub fn best_fit(pairs: &[PointPair]) -> Option<RigidMotion> {
    let total: f64 = pairs.iter().map(|p| p.weight).sum();
    if !total.is_finite() || total <= 0.0 {
        return None;
    }
    let (from_c, to_c) = (
        weighted_mean(pairs, total, |p| p.from),
        weighted_mean(pairs, total, |p| p.to),
    );
    // Cross-covariance of the centred sets: its dot and cross parts give the best turn.
    let (dot, cross) = pairs.iter().fold((0.0, 0.0), |(dot, cross), p| {
        let (ax, ay) = (p.from.0 - from_c.0, p.from.1 - from_c.1);
        let (bx, by) = (p.to.0 - to_c.0, p.to.1 - to_c.1);
        (
            dot + p.weight * (ax * bx + ay * by),
            cross + p.weight * (ax * by - ay * bx),
        )
    });
    let angle = cross.atan2(dot);
    // Shift so the turned centre of `from` lands on the centre of `to`.
    let (sin, cos) = angle.sin_cos();
    let motion = RigidMotion {
        angle,
        dx: to_c.0 - (from_c.0 * cos - from_c.1 * sin),
        dy: to_c.1 - (from_c.0 * sin + from_c.1 * cos),
    };
    let usable = motion.angle.is_finite() && motion.dx.is_finite() && motion.dy.is_finite();
    usable.then_some(motion)
}

impl Layout {
    /// The plan point `s` metres from the start, between the two nearest samples
    /// (clamped to the ends). Interpolating keeps points still when an edit elsewhere
    /// changes the sample spacing.
    #[must_use]
    pub fn point_at(&self, s: f64) -> PlanPoint {
        let last = self.samples.len() - 1;
        if last == 0 || self.length_m <= 0.0 {
            let pose = self.samples[0].pose;
            return (pose.x, pose.y);
        }
        // Samples are evenly spaced, so the fractional index is a plain ratio.
        let at = (s / self.length_m * last as f64).clamp(0.0, last as f64);
        let lower = (at.floor() as usize).min(last - 1);
        let blend = at - lower as f64;
        let (a, b) = (self.samples[lower].pose, self.samples[lower + 1].pose);
        (a.x + (b.x - a.x) * blend, a.y + (b.y - a.y) * blend)
    }

    /// Length of element `index`, metres; 0 past the end.
    #[must_use]
    pub fn element_length_m(&self, index: usize) -> f64 {
        let Some(&start) = self.element_starts.get(index) else {
            return 0.0;
        };
        let end = self
            .element_starts
            .get(index + 1)
            .copied()
            .unwrap_or(self.length_m);
        end - start
    }

    /// `count` points spread evenly along element `index`, each in the middle of
    /// its share. Empty past the end.
    #[must_use]
    pub fn element_points(&self, index: usize, count: usize) -> Vec<PlanPoint> {
        let Some(&start) = self.element_starts.get(index) else {
            return Vec::new();
        };
        let length = self.element_length_m(index);
        (0..count)
            .map(|k| self.point_at(start + length * (k as f64 + 0.5) / count as f64))
            .collect()
    }
}

#[cfg(test)]
mod tests;
