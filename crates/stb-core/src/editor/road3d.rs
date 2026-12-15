//! The road in 3D for the editor's preview (T-018): the layout's centreline raised
//! onto the elevation surface, open or closed, and the road at any one place.
//! Positions are AC1 world metres (Y up), as the export uses, and distances are
//! layout plan metres, as stations resolve to.

use super::state::Editor;
use crate::layout::LayoutSample;
use crate::surface::{CurveError, RoadSurface, lift_frames};
use crate::track::Frame;

/// Spacing of the preview road's frames, metres: fine enough for smooth curves
/// and crests, coarse enough to rebuild on every drag.
pub const PREVIEW_STEP_M: f64 = 2.0;

impl Editor {
    /// The road's frames every [`PREVIEW_STEP_M`] or so, raised onto the elevation
    /// surface. A circuit's repeated closing sample is left out; an open section
    /// keeps its last sample, so the road reaches its end.
    ///
    /// # Errors
    /// [`CurveError`] only for a layout too degenerate to hold distinct points.
    pub fn road_frames(&self) -> Result<Vec<Frame>, CurveError> {
        // Thin the layout's samples, keep or drop the end, then lift them.
        let layout = self.layout();
        let stride = (PREVIEW_STEP_M / layout.sample_step_m()).round().max(1.0) as usize;
        let last = layout.samples.len() - 1;
        let mut picked: Vec<&LayoutSample> =
            layout.samples[..last].iter().step_by(stride).collect();
        if !layout.closed {
            picked.push(&layout.samples[last]);
        }
        let flat: Vec<Frame> = picked.into_iter().map(LayoutSample::frame).collect();
        Ok(lift_frames(&flat, &self.elevation_baseline()?))
    }

    /// The road's frame at plan distance `s`, raised onto the elevation surface.
    ///
    /// # Errors
    /// [`CurveError`] only for a layout too degenerate to hold distinct points.
    pub fn road_frame_at(&self, s: f64) -> Result<Frame, CurveError> {
        // One frame through the same lift as the whole road, so they always agree.
        let flat = self.layout().track_at(s).frame();
        let surface = self.elevation_baseline()?;
        Ok(lift_frames(&[flat], &surface as &dyn RoadSurface)[0])
    }
}

#[cfg(test)]
mod tests;
