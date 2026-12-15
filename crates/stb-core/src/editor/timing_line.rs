//! A separate timing and scoring line (T-140). Most tracks have one start/finish line:
//! the grid forms up behind it and laps are timed across it. Some, like Circuit of the
//! Americas, start the race on one line and time laps on another. The grid and pits stay
//! with the start line (see `editor::start`); this module places AC's timing gate 0,
//! and the sector lines are counted from it.
//!
//! The line is anchored by a [`Station`] like sector lines and kerbs, so it follows
//! layout edits and reversal. `None`, the default, means the timing line is the start
//! line; saves then leave the field out, so older files read and export as before.
//! When its element is removed the track goes back to one start/finish line.

use serde_json::{Map, Value, json};

use super::document::{Document, EditError};
use super::elevation::lap_s;
use super::state::Editor;
use crate::layout::Station;
use crate::timing::lap_fraction;

/// Save field holding the separate timing line's station. The web app keeps it as an
/// unknown field.
pub const TIMING_LINE_FIELD: &str = "timingLine";
/// Merge key for dragging the timing line, so one drag is one undo step.
const TIMING_LINE_KEY: &str = "timing-line";

/// Whether `at` is a fraction 0 to 1 along one of the elements `ids`.
fn fits(at: &Station, ids: &[String]) -> bool {
    (0.0..=1.0).contains(&at.fraction) && ids.contains(&at.element)
}

/// Takes the timing line out of a save's extra fields when it reads and sits on one
/// of `ids`. Otherwise the field stays in the extras untouched, so saving writes it
/// back as read, and the start line is the timing line.
pub(super) fn take_timing_line(extras: &mut Map<String, Value>, ids: &[String]) -> Option<Station> {
    // Read the field; any problem leaves it as an extra.
    let value = extras.get(TIMING_LINE_FIELD)?;
    let at = serde_json::from_value::<Station>(value.clone()).ok()?;
    fits(&at, ids).then(|| extras.remove(TIMING_LINE_FIELD))?;
    Some(at)
}

impl Document {
    /// Where the separate timing line crosses the track, or `None` when the start line
    /// is also the timing line.
    #[must_use]
    pub fn timing_line(&self) -> Option<&Station> {
        self.timing_line.as_ref()
    }

    /// Sets the separate timing line; `None` makes the start line the timing line.
    ///
    /// # Errors
    /// [`EditError::BadField`] for a station that is not on this track.
    pub fn set_timing_line(&mut self, at: Option<Station>) -> Result<(), EditError> {
        if at.as_ref().is_some_and(|s| !fits(s, &self.ids)) {
            return Err(EditError::BadField(
                "the timing line must lie on this track's elements".to_owned(),
            ));
        }
        self.timing_line = at;
        Ok(())
    }

    /// Writes the timing line into a save, when there is a separate one.
    pub(super) fn write_timing_line(&self, save: &mut Map<String, Value>) {
        if let Some(at) = &self.timing_line {
            save.insert(TIMING_LINE_FIELD.to_owned(), json!(at));
        }
    }

    /// Drops the timing line when its element at `index` is being removed. Undo brings
    /// it back with the element.
    pub(super) fn drop_timing_line_on(&mut self, index: usize) {
        if self
            .timing_line
            .as_ref()
            .is_some_and(|s| s.element == self.ids[index])
        {
            self.timing_line = None;
        }
    }

    /// After the elements were reversed: the line stays where it is on the ground.
    pub(super) fn reverse_timing_line(&mut self) {
        if let Some(at) = &mut self.timing_line {
            *at = Station::new(&at.element, 1.0 - at.fraction);
        }
    }
}

impl Editor {
    /// Plan distance of the separate timing line along the current layout (wrapped
    /// onto one lap on a circuit), or `None` when the start line is the timing line.
    #[must_use]
    pub fn timing_line_s(&self) -> Option<f64> {
        let doc = self.document();
        lap_s(doc.timing_line()?, doc.ids(), self.layout())
    }

    /// Plan distance of the start line: the chosen straight's line, else where export
    /// will put it on a closed circuit, else the layout's start.
    #[must_use]
    pub fn start_line_s(&self) -> f64 {
        self.start_marks().map_or(0.0, |marks| marks.line_s)
    }

    /// Plan distance of the line that sector distances count from: the separate timing
    /// line, or the start line when there is none.
    #[must_use]
    pub fn timing_origin_s(&self) -> f64 {
        self.timing_line_s().unwrap_or_else(|| self.start_line_s())
    }

    /// How far past the timing line (the start/finish line unless there is a separate
    /// one) plan distance `s` is, metres, round the lap.
    #[must_use]
    pub fn distance_from_timing(&self, s: f64) -> f64 {
        let lap_m = self.layout().length_m;
        lap_fraction(s, self.timing_origin_s(), lap_m) * lap_m
    }

    /// Puts the timing line at `at`, apart from the start line; one drag of it is one
    /// undo step.
    ///
    /// # Errors
    /// See [`Document::set_timing_line`].
    pub fn set_timing_line(&mut self, at: Station, now_ms: u64) -> Result<(), EditError> {
        self.apply_surface(Some(TIMING_LINE_KEY), now_ms, |d, _| {
            d.set_timing_line(Some(at))
        })
    }

    /// Makes the start line the timing line again. One undo step; nothing is recorded
    /// when there was no separate line.
    ///
    /// # Errors
    /// Never in practice; the signature matches the other edits.
    pub fn clear_timing_line(&mut self, now_ms: u64) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, _| d.set_timing_line(None))
    }
}

#[cfg(test)]
mod tests;
