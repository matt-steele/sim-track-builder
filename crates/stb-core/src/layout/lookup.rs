//! Reads a layout at any centreline distance by interpolating its even samples,
//! as the web app's `core/geometry/lookup.ts` does.

use super::build::{Layout, LayoutSample};
use super::spec::Pose;

impl Layout {
    /// Spacing of the layout's samples, metres: the length divided evenly.
    #[must_use]
    pub fn sample_step_m(&self) -> f64 {
        // The samples include both ends, so there is one fewer step than samples.
        self.length_m / (self.samples.len().max(2) - 1) as f64
    }

    /// The track at centreline distance `s`, metres, clamped to the layout's ends.
    ///
    /// Every channel is blended linearly between the two samples either side.
    #[must_use]
    pub fn track_at(&self, s: f64) -> LayoutSample {
        // Step 1: find the two samples either side of s.
        let last = self.samples.len() - 1;
        let position = (s / self.sample_step_m()).clamp(0.0, last as f64);
        let index = (position.floor() as usize).min(last.saturating_sub(1));
        let a = &self.samples[index];
        let b = self.samples.get(index + 1).unwrap_or(a);
        let t = position - index as f64;
        // Step 2: blend every channel; the element is the lower sample's until the upper is reached.
        let mix = |p: f64, q: f64| p + (q - p) * t;
        LayoutSample {
            s: mix(a.s, b.s),
            pose: Pose {
                x: mix(a.pose.x, b.pose.x),
                y: mix(a.pose.y, b.pose.y),
                heading: mix(a.pose.heading, b.pose.heading),
            },
            curvature: mix(a.curvature, b.curvature),
            half_width: mix(a.half_width, b.half_width),
            element: if t < 1.0 { a.element } else { b.element },
        }
    }
}

/// The point `offset_m` metres to the left of `pose` (negative is right).
#[must_use]
pub fn offset_point(pose: &Pose, offset_m: f64) -> (f64, f64) {
    // The left normal is the heading turned 90° counter-clockwise: (-sin, cos).
    (
        pose.x - offset_m * pose.heading.sin(),
        pose.y + offset_m * pose.heading.cos(),
    )
}

#[cfg(test)]
mod tests;
