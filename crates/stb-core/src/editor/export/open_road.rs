//! The road an export is built on: a circuit restarted at its start line, or a
//! point-to-point road (T-071) from its first frame to its last, with its start and
//! finish gates, and the AI line that goes with it.

use super::super::state::Editor;
use crate::details::DEFAULT_TAGS;
use crate::export::{ExportError, ExportSpec, prepare_line};
use crate::line::{ai_centreline_on, ai_open_centreline_on};
use crate::scene::{MarkerLayout, fit_grass_width, open_ends};
use crate::surface::{RoadSurface, lift};
use crate::track::Centreline;

/// The picker tag a point-to-point track gets in place of the default `circuit`.
pub const POINT_TO_POINT_TAG: &str = "point-to-point";
/// Why a point-to-point road could not be measured for its finish run-out.
pub const NO_RUNOUT: &str = "the road is too short to measure its finish run-out";
/// Why a point-to-point track with a pit lane cannot be exported yet.
pub const NO_PIT_LANE: &str = "a pit lane is not supported yet; remove it to export";

impl Editor {
    /// The road to export, raised onto `surface`, and `spec` fitted to it: a circuit
    /// restarted at its start line with its markers and grass fitted, or a
    /// point-to-point road from its start with its start and finish gates.
    ///
    /// # Errors
    /// [`ExportError`] when the road cannot be built or its markers do not fit.
    pub(super) fn prepare_road(
        &self,
        surface: &dyn RoadSurface,
        spec: &ExportSpec,
    ) -> Result<(Centreline, ExportSpec), ExportError> {
        if self.document().is_point_to_point() {
            return self.prepare_open_road(surface, spec);
        }
        let road = lift(&self.layout().centreline()?, surface)?;
        prepare_line(&road, spec, self.export_start()?)
    }

    /// The point-to-point road and `spec` fitted to it: the start gate on the chosen
    /// start line, else as near the start as the grid allows, the finish far enough
    /// before the end for a car at full speed to stop, no lap timing, and the picker's default tag made point-to-point.
    ///
    /// # Errors
    /// [`ExportError::PointToPoint`] for a track with a pit lane or a road too short
    /// to measure, or
    /// [`ExportError::Scene`] when the road is too short for its gates and markers.
    fn prepare_open_road(
        &self,
        surface: &dyn RoadSurface,
        spec: &ExportSpec,
    ) -> Result<(Centreline, ExportSpec), ExportError> {
        if self.document().pit_lane().is_some() {
            return Err(ExportError::PointToPoint(NO_PIT_LANE));
        }
        let road = lift(&self.layout().open_centreline()?, surface)?;
        // A chosen start line keeps the markers that fit on its straight.
        let start = self.export_start()?;
        let markers = start.map_or(
            MarkerLayout {
                grid_slots: spec.scene.grid_slots,
                pit_boxes: spec.scene.pit_boxes,
            },
            |at| at.markers,
        );
        // The finish leaves room for a car at full speed to stop (T-071 review).
        let runout = self
            .finish_runout_m(&spec.ai)
            .ok_or(ExportError::PointToPoint(NO_RUNOUT))?;
        let ends = open_ends(
            road.length(),
            markers,
            &spec.scene.grid,
            start.map(|at| at.distance_m),
            runout,
        )?;
        let mut fitted = spec.clone();
        fitted.scene.grid_slots = markers.grid_slots;
        fitted.scene.pit_boxes = markers.pit_boxes;
        fitted.scene.grass_width_m = fit_grass_width(&road, spec.scene.grass_width_m);
        fitted.scene.ends = Some(ends);
        fitted.scene.sector_fractions.clear();
        fitted.scene.timing_start = 0.0;
        if fitted.tags == DEFAULT_TAGS {
            fitted.tags = vec![POINT_TO_POINT_TAG.to_owned()];
        }
        Ok((road, fitted))
    }

    /// The AI line for the exported `road`: the racing line round the lap from the
    /// road's start line, or along a point-to-point road from its start to its end,
    /// raised onto `surface`.
    ///
    /// # Errors
    /// [`ExportError::Centreline`] if the racing line has too few points.
    pub(in crate::editor) fn export_ai_line(
        &self,
        road: &Centreline,
        surface: &dyn RoadSurface,
    ) -> Result<Centreline, ExportError> {
        if road.is_open() {
            return Ok(ai_open_centreline_on(
                self.layout(),
                self.racing_line(),
                surface,
            )?);
        }
        // The AI drives the racing line, starting where the road's start line now is.
        let start = road.frames()[0].position;
        Ok(ai_centreline_on(
            self.layout(),
            self.racing_line(),
            start,
            surface,
        )?)
    }
}

#[cfg(test)]
mod tests;
