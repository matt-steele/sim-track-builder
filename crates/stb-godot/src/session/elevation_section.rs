//! The side-on elevation view's data (T-052, VIZ-13): the road's centre and edge
//! heights along the lap, where each element starts and ends, the start line, and
//! elevation edits placed by plan distance instead of by a click in 3D.
//!
//! Distances are plan metres from the layout's start, the same `s` the elevation
//! points and their stations use, so the side view and the map always agree.

use super::{Session, describe_error};

/// One sample of the side view: plan distance and the road's heights there, metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SectionSample {
    /// Plan distance along the layout, metres.
    pub s: f64,
    /// Height of the road's left edge on the surface.
    pub left_m: f64,
    /// Height of the road's centre.
    pub centre_m: f64,
    /// Height of the road's right edge on the surface.
    pub right_m: f64,
}

/// One element's stretch of the lap, in plan metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ElementSpan {
    /// The element's index in the track.
    pub index: usize,
    /// Where it starts along the layout, metres.
    pub start_s: f64,
    /// Where it ends, metres.
    pub end_s: f64,
}

impl Session {
    /// The road's centre and edge heights at `count` (at least 2) even steps along the
    /// layout, start and end included.
    #[must_use]
    pub fn elevation_section(&self, count: usize) -> Vec<SectionSample> {
        // Sample the 3D road surface directly: the same heights the export lifts to.
        let length = self.editor.layout().length_m;
        let steps = count.max(2) - 1;
        (0..=steps)
            .filter_map(|k| {
                let s = length * k as f64 / steps as f64;
                let f = self.editor.road_frame_at(s).ok()?;
                Some(SectionSample {
                    s,
                    left_m: f.ground_point(f.half_width_left).y,
                    centre_m: f.position.y,
                    right_m: f.ground_point(-f.half_width_right).y,
                })
            })
            .collect()
    }

    /// Each element's stretch of the lap, in track order.
    #[must_use]
    pub fn element_spans(&self) -> Vec<ElementSpan> {
        // An element ends where the next starts; the last ends at the layout's length.
        let layout = self.editor.layout();
        let starts = &layout.element_starts;
        starts
            .iter()
            .enumerate()
            .map(|(index, &start_s)| ElementSpan {
                index,
                start_s,
                end_s: starts.get(index + 1).copied().unwrap_or(layout.length_m),
            })
            .collect()
    }

    /// The start line's plan distance, chosen or automatic, or `None` when the track
    /// has none yet (an open layout, or no straight long enough).
    #[must_use]
    pub fn start_line_s(&self) -> Option<f64> {
        Some(self.editor.start_marks()?.line_s)
    }

    /// `s` brought onto the layout: wrapped round a circuit, clamped to an open track's ends.
    #[must_use]
    pub fn lap_distance(&self, s: f64) -> f64 {
        let layout = self.editor.layout();
        if layout.closed && layout.length_m > 0.0 {
            s.rem_euclid(layout.length_m)
        } else {
            s.clamp(0.0, layout.length_m)
        }
    }

    /// Adds an elevation point at plan distance `s` (wrapped or clamped onto the lap),
    /// at the road's current height there, so adding changes nothing until it moves.
    /// Returns its id.
    ///
    /// # Errors
    /// A distance that is not a number, or a refused edit, as text.
    pub fn add_elevation_at_s(&mut self, s: f64) -> Result<String, String> {
        let s = self.finite_lap_distance(s)?;
        let station = self.station_at(s)?;
        let height = self
            .editor
            .road_frame_at(s)
            .map_err(describe_error)?
            .position
            .y;
        let now = self.now();
        self.editor
            .add_elevation_point(station, height, now)
            .map_err(describe_error)
    }

    /// Slides elevation point `id` to plan distance `s` (wrapped or clamped onto the lap).
    ///
    /// # Errors
    /// A distance that is not a number, or a refused edit (too close to another
    /// point, unknown id), as text.
    pub fn slide_elevation_to_s(&mut self, id: &str, s: f64) -> Result<(), String> {
        let s = self.finite_lap_distance(s)?;
        let station = self.station_at(s)?;
        let now = self.now();
        self.editor
            .move_elevation_point(id, station, now)
            .map_err(describe_error)
    }

    /// [`Session::lap_distance`] of a finite `s`.
    fn finite_lap_distance(&self, s: f64) -> Result<f64, String> {
        if s.is_finite() {
            Ok(self.lap_distance(s))
        } else {
            Err(format!("{s} is not a distance along the track"))
        }
    }
}

#[cfg(test)]
mod tests;
