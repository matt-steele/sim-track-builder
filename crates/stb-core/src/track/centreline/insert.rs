//! Adding frames at chosen places along a loop, so a later thinning can keep them:
//! the export puts one wherever a kerb's taper starts or ends, the bends in the
//! edge the ground beyond the road meets.

use super::Centreline;

/// Closest a new frame may be to one already there, metres; nearer ones are skipped.
const MIN_FRAME_GAP_M: f64 = 1e-3;

impl Centreline {
    /// The same loop with an interpolated frame added at each of `distances` (metres
    /// along the lap, wrapped into it, or held to an open road), unless a frame is already within
    /// [`MIN_FRAME_GAP_M`]. Existing frames are kept as they are.
    #[must_use]
    pub fn with_frames_at(&self, distances: &[f64]) -> Self {
        // Step 1: the new frames, interpolated on the loop as it is.
        let mut frames = self.frames.clone();
        for &d in distances {
            let at = if self.open {
                d.clamp(0.0, self.length)
            } else {
                d.rem_euclid(self.length)
            };
            let near = |f: &super::Frame| (f.distance - at).abs() < MIN_FRAME_GAP_M;
            // The lap's end is the first frame again (an open road's is its last), so stay clear of it too.
            let by_end = self.length - at < MIN_FRAME_GAP_M;
            if !by_end && !frames.iter().any(near) {
                frames.push(self.sample_at(at));
            }
        }
        // Step 2: back into driving order (a stable sort keeps equal distances in order).
        frames.sort_by(|a, b| a.distance.total_cmp(&b.distance));
        Self {
            frames,
            length: self.length,
            open: self.open,
        }
    }
}

#[cfg(test)]
mod tests;
