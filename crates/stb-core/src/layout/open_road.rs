//! A layout as an open road from its start to its end (T-071), for point-to-point
//! tracks: the same export spacing as a circuit's centreline, but the last sample
//! is the road's end rather than a repeat of its start.

use super::build::{EXPORT_STEP_M, Layout, LayoutError, LayoutSample};
use crate::track::Centreline;

impl Layout {
    /// The layout as an open world-space road, its first frame at the layout's start
    /// and its last at its end, thinned to the export spacing like
    /// [`Layout::centreline`]. A closed layout is opened at its start.
    ///
    /// # Errors
    /// [`LayoutError::Centreline`] for a layout too short to have two samples.
    pub fn open_centreline(&self) -> Result<Centreline, LayoutError> {
        // Every stride-th sample, then the end itself unless the stride landed on it.
        let stride = (EXPORT_STEP_M / self.sample_step_m()).round().max(1.0) as usize;
        let last = self.samples.len() - 1;
        let mut frames: Vec<_> = self
            .samples
            .iter()
            .step_by(stride)
            .map(LayoutSample::frame)
            .collect();
        if !last.is_multiple_of(stride) {
            frames.push(self.samples[last].frame());
        }
        Centreline::open(frames).map_err(LayoutError::Centreline)
    }
}

#[cfg(test)]
mod tests;
