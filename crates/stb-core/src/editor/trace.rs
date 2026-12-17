//! Tracing the layout from the background photo in the editor (T-147): the points the
//! user clicked along the road become a new layout of straights and corners, fitted by
//! [`fit_trace`]. It is one undo step.
//!
//! The new layout replaces the old one, so what was placed on the old elements goes with
//! them: kerbs, drivable areas, walls, elevation points, profile slices, racing line
//! edits, the chosen start straight, the pit lane, and sector and timing lines. What is
//! not tied to an element stays: the photo, land terrain, how the land falls away, the
//! default road profile, the grid design, the track details and the file.
//!
//! A pit lane is the exception to "goes with the elements" (T-199): if the old layout had
//! one, the new layout gets a fresh one on the straight the start line and grid go on
//! (see `trace_pit`), so the start, grid and pits stay together on one straight.

use super::document::{Document, EditError, MIN_ELEMENTS};
use super::state::{Editor, Placement};
use super::trace_pit::TRACE_KEY;
use crate::layout::{PlanPoint, TraceFit, TrackSpec, fit_trace};

/// Why a trace that fitted to a single element was refused.
pub const TRACE_TOO_SIMPLE: &str =
    "the trace fitted to a single element; click round at least one corner";

/// What a trace made, for the message under the card.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TraceReport {
    /// Elements in the new layout.
    pub elements: usize,
    /// True when the new layout is a closed circuit.
    pub closed: bool,
    /// The furthest any clicked point is from the new centreline, metres.
    pub max_error_m: f64,
    /// The mean distance of the clicked points from it, metres.
    pub mean_error_m: f64,
    /// What happened to the pit lane the old layout had.
    pub pit: PitOutcome,
}

/// What a trace did about the pit lane (T-199).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PitOutcome {
    /// The old layout had no pit lane, so there is none to place.
    None,
    /// A new pit lane stands beside the start line and grid.
    Replaced,
    /// The old layout had a pit lane but no straight in the new one can hold it.
    Dropped,
}

impl TraceReport {
    /// One line saying what was made, in metres (the app converts units).
    #[must_use]
    pub fn summary(&self) -> String {
        let open = if self.closed {
            ""
        } else {
            " It is open: Auto-close joins the ends."
        };
        let pit = match self.pit {
            PitOutcome::None => "",
            PitOutcome::Replaced => " The pit lane was rebuilt beside the start line.",
            PitOutcome::Dropped => {
                " No straight is long enough for the pit lane, so it was removed."
            }
        };
        format!(
            "Traced {} elements, every point within {:.1} m of the road ({:.1} m on average). Undo puts the old layout back.{pit}{open}",
            self.elements, self.max_error_m, self.mean_error_m
        )
    }
}

impl Document {
    /// Replaces the layout with `track`, giving its elements fresh ids. Everything placed
    /// on the old elements goes; the photo, terrain, land blend, relief, imported ground,
    /// default profile, grid
    /// design, details and file stay.
    pub(super) fn replace_layout(&mut self, track: TrackSpec) {
        // Step 1: a fresh document for the new layout, keeping the file's details.
        let fresh = Document::from_track(track, Vec::new(), self.meta.clone());
        let old = std::mem::replace(self, fresh);
        // Step 2: what is not tied to an element moves across.
        self.photo = old.photo;
        self.terrain = old.terrain;
        self.land_blend = old.land_blend;
        self.land_shape = old.land_shape;
        self.relief = old.relief;
        self.imported = old.imported;
        self.default_profile = old.default_profile;
        self.grid = old.grid;
        self.details = old.details;
    }
}

impl Editor {
    /// Replaces the layout with one fitted to `clicks` (plan metres, in driving order),
    /// at the width of the current first element. A `closed` trace becomes a circuit
    /// when it can be shut. Clears the selection. One undo step.
    ///
    /// # Errors
    /// [`EditError::BadField`] with the reason when the clicks cannot be fitted or fit
    /// to a single element; [`EditError::Layout`] if the result does not build.
    pub fn fit_trace(
        &mut self,
        clicks: &[PlanPoint],
        closed: bool,
        now_ms: u64,
    ) -> Result<TraceReport, EditError> {
        // Step 1: fit the clicks at the track's current width.
        let width_m = self.doc.track().elements[0].width_m();
        let fit: TraceFit =
            fit_trace(clicks, closed, width_m).map_err(|e| EditError::BadField(e.to_string()))?;
        if fit.track.elements.len() < MIN_ELEMENTS {
            return Err(EditError::BadField(TRACE_TOO_SIMPLE.to_owned()));
        }
        // Step 2: put it in place of the old layout, exactly where it was fitted.
        let elements = fit.track.elements.len();
        let track = fit.track;
        let had_pit = self.doc.pit_lane().is_some();
        self.apply_placed(Placement::AsEdited, Some(TRACE_KEY), now_ms, move |doc| {
            doc.replace_layout(track);
            Ok(None)
        })?;
        self.selected = None;
        // Step 3: a lane the old layout had is rebuilt beside the new start line.
        let pit = if had_pit {
            self.rebuild_pit_at_start(now_ms)
        } else {
            PitOutcome::None
        };
        Ok(TraceReport {
            pit,
            elements,
            closed: self.layout.closed,
            max_error_m: fit.max_error_m,
            mean_error_m: fit.mean_error_m,
        })
    }
}

#[cfg(test)]
mod tests;
