//! Point-to-point (A-to-B) tracks in the document (T-071): a hillclimb or sprint
//! road that starts at one end and finishes at the other, with no lap. The setting
//! keeps the layout open, so its ends never join, and export writes the AC A-to-B
//! gates instead of a lap gate. Saved as `pointToPoint` (left out when off).

use serde_json::{Map, Value};

use super::document::{Document, EditError};
use super::state::{Editor, Placement};
use crate::acdata::{AiParams, run_out_m};
use crate::scene::MIN_FINISH_RUNOUT_M;

/// Save field marking a point-to-point track. Only this app reads it: the legacy web
/// app does not know it and drops it when it saves.
pub const POINT_TO_POINT_FIELD: &str = "pointToPoint";

/// Takes the point-to-point setting out of a save's extra fields: true only for the
/// value `true`. A field that is not a true or false value stays in the extras, so
/// saving writes it back as read.
pub(super) fn take_point_to_point(extras: &mut Map<String, Value>) -> bool {
    // Only a boolean is ours to take; anything else is kept as read.
    match extras.get(POINT_TO_POINT_FIELD) {
        Some(Value::Bool(on)) => {
            let on = *on;
            extras.remove(POINT_TO_POINT_FIELD);
            on
        }
        _ => false,
    }
}

impl Document {
    /// Whether the track runs from A to B rather than round a lap.
    #[must_use]
    pub fn is_point_to_point(&self) -> bool {
        self.point_to_point
    }

    /// Makes the track point-to-point, or a lap again. Point-to-point opens a closed
    /// layout, since a track cannot be both; turning it off leaves the layout open
    /// for the user to close.
    pub fn set_point_to_point(&mut self, on: bool) {
        // Opening first: `set_closed` clears the flag when it closes, never when it opens.
        if on {
            self.set_closed(false);
        }
        self.point_to_point = on;
    }

    /// Writes the setting into a save when it is on (so lap tracks stay as they were).
    pub(super) fn write_point_to_point(&self, save: &mut Map<String, Value>) {
        if self.point_to_point {
            save.insert(POINT_TO_POINT_FIELD.to_owned(), Value::Bool(true));
        }
    }
}

impl Editor {
    /// Makes the track point-to-point, or a lap again (see
    /// [`Document::set_point_to_point`]). One undo step.
    ///
    /// # Errors
    /// [`EditError::Layout`] only if the opened layout would not build, which an
    /// already built layout always does.
    pub fn set_point_to_point(&mut self, on: bool, now_ms: u64) -> Result<(), EditError> {
        self.apply_placed(Placement::HoldStill, None, now_ms, |d| {
            d.set_point_to_point(on);
            Ok(None)
        })
    }

    /// The road kept past a point-to-point track's finish gate with the AI settings
    /// `params`, metres: enough for a car at the speed the road allows there to stop
    /// before the end ([`run_out_m`]), at least [`MIN_FINISH_RUNOUT_M`]. Measured on
    /// the layout's own road, so the map and the export put the finish in one place.
    /// `None` on a circuit or a road too short to measure.
    #[must_use]
    pub fn finish_runout_m(&self, params: &AiParams) -> Option<f64> {
        if !self.document().is_point_to_point() {
            return None;
        }
        let road = self.layout().open_centreline().ok()?;
        run_out_m(road.frames(), params, MIN_FINISH_RUNOUT_M).ok()
    }
}

#[cfg(test)]
mod tests;
