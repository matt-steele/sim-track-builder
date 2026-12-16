//! How a centreline turns: the largest heading change over a stretch and the
//! tightest turn radius.

use super::{Centreline, Frame};

impl Centreline {
    /// The largest angle, radians, between the heading at `from` and the heading
    /// anywhere up to `to` (both metres along the lap, `from <= to`, wrapping).
    /// Zero means the stretch is perfectly straight.
    #[must_use]
    pub fn max_heading_change(&self, from: f64, to: f64) -> f64 {
        // Compare each sample in the stretch, and its two ends, with the heading at `from`.
        let start = self.sample_at(from).heading();
        let span = to - from;
        // Frames are in distance order, so the stretch is one run starting at the
        // first frame at or past `from`: walk it instead of scanning the whole lap.
        let count = self.frames.len();
        let first = self
            .frames
            .partition_point(|f| f.distance < from.rem_euclid(self.length));
        let inside = (0..count)
            .map(|k| &self.frames[(first + k) % count])
            .take_while(|f| (f.distance - from).rem_euclid(self.length) <= span)
            .map(Frame::heading);
        inside
            .chain([self.sample_at(to).heading()])
            .map(|dir| start.dot(dir).clamp(-1.0, 1.0).acos())
            .fold(0.0, f64::max)
    }

    /// The tightest turn radius along the lap, metres: sample spacing divided by
    /// the heading change to the next sample. [`f64::INFINITY`] if perfectly straight.
    #[must_use]
    pub fn min_turn_radius(&self) -> f64 {
        // For each sample, compare its heading with the next one's.
        (0..self.steps())
            .map(|i| {
                let (here, next) = (self.wrapped(i), self.wrapped(i + 1));
                let turn = here.heading().dot(next.heading()).clamp(-1.0, 1.0).acos();
                if turn < 1e-12 {
                    f64::INFINITY
                } else {
                    (self.next_distance(i) - here.distance) / turn
                }
            })
            .fold(f64::INFINITY, f64::min)
    }
}
