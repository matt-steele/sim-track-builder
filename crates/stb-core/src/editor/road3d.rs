//! The road in 3D for the editor's preview (T-018): the layout's centreline raised
//! onto the road surface (elevation and profile), open or closed, and the road at any one place.
//! Positions are AC1 world metres (Y up), as the export uses, and distances are
//! layout plan metres, as stations resolve to.

use super::state::Editor;
use crate::export::lap_start;
use crate::layout::LayoutSample;
use crate::scene::{MarkerLayout, start_sample_distance};
use crate::surface::{CurveError, RoadSurface, lift, lift_frames};
use crate::track::Frame;

/// Spacing of the preview road's frames, metres: fine enough for smooth curves
/// and crests, coarse enough to rebuild on every drag.
pub const PREVIEW_STEP_M: f64 = 2.0;

/// Where the exported lap starts on the layout, and how long it is (T-175). The
/// export restarts the loop at its start line, and lays out the road's texture atlas
/// from there; the preview measures its road from the same place so its atlas, and
/// the wear painted into it, match the export's.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LapSpan {
    /// Layout plan distance of the exported lap's first sample, metres.
    pub start_m: f64,
    /// The lap's length, metres.
    pub length_m: f64,
}

impl Editor {
    /// The road's frames every [`PREVIEW_STEP_M`] or so, raised onto the road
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
        Ok(lift_frames(&flat, &self.road_surface()?))
    }

    /// The road's frame at plan distance `s`, raised onto the road surface.
    ///
    /// # Errors
    /// [`CurveError`] only for a layout too degenerate to hold distinct points.
    pub fn road_frame_at(&self, s: f64) -> Result<Frame, CurveError> {
        // One frame through the same lift as the whole road, so they always agree.
        let flat = self.layout().track_at(s).frame();
        let surface = self.road_surface()?;
        Ok(lift_frames(&[flat], &surface as &dyn RoadSurface)[0])
    }
}

impl Editor {
    /// Where the export would start the lap, as [`Editor::build_export`] chooses it:
    /// the chosen or automatic start line, else the straightest stretch, moved on to
    /// the next sample as the export's restart does. `None` for an open section, or
    /// when no start fits (the export says why).
    #[must_use]
    pub fn export_lap(&self) -> Option<LapSpan> {
        // Step 1: the road's samples; raising it onto the surface keeps their distances.
        let road = self.layout().centreline().ok()?;
        // Step 2: the chosen or automatic start line, else the straightest stretch of the
        // raised road, judged as the export judges it.
        let distance = if let Some(at) = self.export_start().ok()? {
            at.distance_m
        } else {
            let raised = lift(&road, &self.road_surface().ok()?).ok()?;
            let design = self.document().grid();
            let wanted = MarkerLayout {
                grid_slots: design.slots,
                pit_boxes: design.boxes,
            };
            lap_start(&raised, wanted, &design.shape, None).ok()?.0
        };
        // Step 3: the lap restarts on the sample at or after the line.
        Some(LapSpan {
            start_m: start_sample_distance(&road, distance),
            length_m: road.length(),
        })
    }
}

#[cfg(test)]
mod tests;
