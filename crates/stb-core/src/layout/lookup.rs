//! Reads a layout at any centreline distance by interpolating its even samples,
//! as the web app's `core/geometry/lookup.ts` does.

use super::build::{Layout, LayoutSample, to_world};
use super::spec::Pose;
use crate::math::Vec3;
use crate::track::Frame;

impl LayoutSample {
    /// The sample as a level centreline frame in the AC1 world (Y up): its centre,
    /// heading, distance `s` and half-width either side, each edge with its trim.
    #[must_use]
    pub fn frame(&self) -> Frame {
        // The plan heading turns into a world direction the way positions do.
        let (sin, cos) = self.pose.heading.sin_cos();
        Frame::flat(
            to_world(self.pose.x, self.pose.y),
            Vec3::new(cos, 0.0, -sin),
            self.s,
            self.half_width + self.trim_left,
            self.half_width + self.trim_right,
        )
    }
}

impl LayoutSample {
    /// How far the road's edge on `side` is from the centreline here, metres: the half
    /// width with that edge's trim.
    #[must_use]
    pub fn edge_m(&self, side: crate::pit::Side) -> f64 {
        self.half_width + self.trim_for(side)
    }

    /// The trim of the edge on `side` here, metres.
    #[must_use]
    pub fn trim_for(&self, side: crate::pit::Side) -> f64 {
        match side {
            crate::pit::Side::Left => self.trim_left,
            crate::pit::Side::Right => self.trim_right,
        }
    }
}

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
            trim_left: mix(a.trim_left, b.trim_left),
            trim_right: mix(a.trim_right, b.trim_right),
            element: if t < 1.0 { a.element } else { b.element },
        }
    }
}

impl Layout {
    /// The track position of plan point `(x, y)`: its centreline distance and its signed offset
    /// (positive left), metres. `range`, `(from_s, to_s)` in metres, limits the search to one
    /// stretch, so a drag stays on its own leg of a hairpin. A port of the web app's `trackPositionOf`.
    #[must_use]
    pub fn position_of(&self, x: f64, y: f64, range: Option<(f64, f64)>) -> (f64, f64) {
        // Step 1: the nearest sample in the range; the whole lap goes through the grid.
        let step = self.sample_step_m();
        let near = &self.samples[self.nearest_sample(x, y, range)];
        // Step 2: slide along the tangent by the point's forward distance, at most one sample step either way.
        let (sin, cos) = near.pose.heading.sin_cos();
        let along = (x - near.pose.x) * cos + (y - near.pose.y) * sin;
        let s = (near.s + along.clamp(-step, step)).clamp(0.0, self.length_m);
        // Step 3: the sideways offset from the refined centreline point along its left normal.
        let pose = self.track_at(s).pose;
        let (sin, cos) = pose.heading.sin_cos();
        (s, -(x - pose.x) * sin + (y - pose.y) * cos)
    }
}

impl Layout {
    /// Like [`Layout::position_of`], but only looks within `window_m` metres of
    /// centreline distance `around_s`, so a drag stays on the road it started on and
    /// never jumps to another part of the track that passes close by (T-153). On a
    /// circuit the window wraps over the start line.
    #[must_use]
    pub fn position_near(&self, x: f64, y: f64, around_s: f64, window_m: f64) -> (f64, f64) {
        // Step 1: the window as ranges on the lap; a circuit's window wraps at either end.
        let (low, high) = (around_s - window_m, around_s + window_m);
        let mut ranges = vec![(low.max(0.0), high.min(self.length_m))];
        if self.closed && low < 0.0 {
            ranges.push(((low + self.length_m).max(0.0), self.length_m));
        }
        if self.closed && high > self.length_m {
            ranges.push((0.0, (high - self.length_m).min(self.length_m)));
        }
        // Step 2: the closest point of any range to the pointer (the first range always exists).
        let mut ranges = ranges.into_iter();
        let mut best = self.position_of(x, y, ranges.next());
        for range in ranges {
            let found = self.position_of(x, y, Some(range));
            if found.1.abs() < best.1.abs() {
                best = found;
            }
        }
        best
    }
}

impl Layout {
    /// The index of the sample nearest plan point `(x, y)`, the lowest of equally
    /// near ones, searched within `range` (metres) when given. A whole-lap search
    /// uses the layout's [`SampleGrid`](super::nearest::SampleGrid) (T-029); a range,
    /// a drag's short window, is scanned.
    fn nearest_sample(&self, x: f64, y: f64, range: Option<(f64, f64)>) -> usize {
        if range.is_none()
            && let Some(index) = self
                .nearest
                .grid(&self.samples)
                .and_then(|grid| grid.nearest(&self.samples, x, y))
        {
            return index;
        }
        // A straight scan of the range: the first sample at the smallest distance.
        let (step, last) = (self.sample_step_m(), self.samples.len() - 1);
        let (from, to) = range.map_or((0, last), |(a, b)| {
            (
                (a / step).floor().max(0.0) as usize,
                ((b / step).ceil().max(0.0) as usize).min(last),
            )
        });
        let distance = |i: &usize| {
            let p = self.samples[*i].pose;
            (x - p.x).powi(2) + (y - p.y).powi(2)
        };
        (from.min(last)..=to.max(from.min(last)))
            .min_by(|a, b| distance(a).total_cmp(&distance(b)))
            .unwrap_or(0)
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
