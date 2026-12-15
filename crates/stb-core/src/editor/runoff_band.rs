//! Verge bands in the document (T-021, SURF-2): adding a band of one surface at an
//! even width along a stretch of road edge, and giving any area one even width.
//! A band is an ordinary drivable area (see [`crate::ground::plan_band`]), so every
//! other area edit works on it too.

use super::document::{Document, EditError};
use super::state::Editor;
use crate::ground::{AreaError, BoundaryPoint, SurfaceKind, even_width, plan_band};
use crate::layout::{Layout, Station, station_at, station_s};
use crate::pit::Side;

/// Merge key prefix for repeated width changes of one area (a slider drag).
const WIDTH_KEY: &str = "runoff-width";

/// An area error as an edit error, with its one-line reason.
fn refused(error: &AreaError) -> EditError {
    EditError::BadField(error.to_string())
}

/// The error for a place that is not on this track.
fn off_track() -> EditError {
    EditError::BadField("that place is not on the track".to_owned())
}

impl Document {
    /// Adds a band of `surface` on `side` of the track from `start` to `end` (in
    /// driving order; on a circuit it may run through the start line), `width_m` out
    /// from the edge, on top of every other area. Returns its id.
    ///
    /// # Errors
    /// [`EditError::BadField`] for a place off the track, a band too short or of a
    /// width out of range, or one that does not build there (with the reason).
    pub fn add_runoff_band(
        &mut self,
        surface: SurfaceKind,
        side: Side,
        (start, end): (Station, Station),
        width_m: f64,
        layout: &Layout,
    ) -> Result<String, EditError> {
        // Step 1: both ends as distances, the end unwrapped ahead of the start on a circuit.
        let ids = self.ids();
        let from = station_s(&start, ids, layout).ok_or_else(off_track)?;
        let mut to = station_s(&end, ids, layout).ok_or_else(off_track)?;
        if layout.closed && to < from {
            to += layout.length_m;
        }
        // Step 2: plan the band, then turn each planned distance back into a station.
        let plan = plan_band(from, to, width_m).map_err(|e| refused(&e))?;
        let at = |s: f64| {
            let s = if layout.closed {
                s.rem_euclid(layout.length_m)
            } else {
                s
            };
            station_at(s, ids, layout).ok_or_else(off_track)
        };
        let points = plan
            .points
            .iter()
            .map(|&(s, offset_m)| {
                Ok(BoundaryPoint {
                    at: at(s)?,
                    offset_m,
                    height_offset_m: 0.0,
                })
            })
            .collect::<Result<Vec<_>, EditError>>()?;
        // Step 3: add it like any other area, which checks that it builds.
        let anchors = (at(plan.start_s)?, at(plan.end_s)?);
        self.add_runoff_area(surface, side, anchors, points, layout)
    }

    /// Sets every boundary point of area `id` to `width_m` out from the edge, so the
    /// area has one even width; places and heights stay.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id, a width out of range, or a width
    /// that stops the area from building.
    pub fn set_runoff_width(
        &mut self,
        id: &str,
        width_m: f64,
        layout: &Layout,
    ) -> Result<(), EditError> {
        self.edit_area(id, layout, |area| {
            even_width(&mut area.points, width_m).map_err(|e| refused(&e))
        })
    }
}

impl Editor {
    /// Adds a verge band and returns its id; one undo step.
    ///
    /// # Errors
    /// See [`Document::add_runoff_band`].
    pub fn add_runoff_band(
        &mut self,
        surface: SurfaceKind,
        side: Side,
        anchors: (Station, Station),
        width_m: f64,
        now_ms: u64,
    ) -> Result<String, EditError> {
        self.apply_surface(None, now_ms, |d, layout| {
            d.add_runoff_band(surface, side, anchors, width_m, layout)
        })
    }

    /// Gives area `id` one even width. Rapid changes (a slider drag) make one undo step.
    ///
    /// # Errors
    /// See [`Document::set_runoff_width`].
    pub fn set_runoff_width(
        &mut self,
        id: &str,
        width_m: f64,
        now_ms: u64,
    ) -> Result<(), EditError> {
        let key = format!("{WIDTH_KEY}:{id}");
        self.apply_surface(Some(&key), now_ms, |d, layout| {
            d.set_runoff_width(id, width_m, layout)
        })
    }
}

#[cfg(test)]
mod tests;
