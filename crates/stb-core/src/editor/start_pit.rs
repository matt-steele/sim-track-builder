//! How far the pit lane is from the start line (B-08). Moving "Start/finish here" moves
//! the grid with it but not the pit lane, which can be left a kilometre away. This
//! measures that gap for a warning and moves the pit lane to the start line on request.
//!
//! Only a start line the user chose counts: with automatic placement the pit lane and
//! the start are not tied together by the user, so there is nothing to warn about.
//!
//! The pit lane's own places are its entry, its exit and the start of its body, each a
//! station on the main track. Moving the lane shifts all three by the same distance, so
//! the lane keeps its shape and its length along the track.

use super::document::{Document, EditError};
use super::elevation::lap_s;
use super::state::Editor;
use crate::layout::{Layout, station_at};

/// A pit lane farther than this from the start line gets a warning, metres.
pub const PIT_FAR_M: f64 = 500.0;
/// Merge key for moving the pit lane to the start (a single undo step each time).
const MOVE_KEY: &str = "pit-to-start";

/// Plan distance from the start line at `start_s` to the stretch of track the pit lane
/// covers from `entry_s` to `exit_s`, metres along the shorter way round a circuit
/// (`closed`) or along the track. Zero when the start line lies within that stretch.
fn gap_to_span(start_s: f64, entry_s: f64, exit_s: f64, length_m: f64, closed: bool) -> f64 {
    if !closed {
        // An open section: the stretch is between the two merges, whichever comes first.
        let (low, high) = (entry_s.min(exit_s), entry_s.max(exit_s));
        return if start_s < low {
            low - start_s
        } else {
            (start_s - high).max(0.0)
        };
    }
    // On a circuit the pit lane runs forward from its entry to its exit.
    let span = (exit_s - entry_s).rem_euclid(length_m);
    let from_entry = (start_s - entry_s).rem_euclid(length_m);
    if from_entry <= span {
        0.0
    } else {
        // Past the exit or before the entry: whichever is nearer the short way round.
        (from_entry - span).min(length_m - from_entry)
    }
}

/// The signed distance to move something at `from_s` so it sits at `to_s`: the shorter
/// way round a circuit, plainly on an open section.
fn shift_between(from_s: f64, to_s: f64, length_m: f64, closed: bool) -> f64 {
    let plain = to_s - from_s;
    if !closed {
        return plain;
    }
    // Fold into (-length/2, length/2].
    let folded = plain.rem_euclid(length_m);
    if folded > length_m / 2.0 {
        folded - length_m
    } else {
        folded
    }
}

impl Document {
    /// Moves the pit lane's three places along the track by `shift_m`, wrapping on a circuit.
    ///
    /// # Errors
    /// [`EditError::BadField`] when there is no pit lane, or on an open section when the
    /// lane would run off an end of the track; the pit lane's own checks otherwise.
    fn shift_pit(&mut self, shift_m: f64, layout: &Layout) -> Result<(), EditError> {
        let ids = self.ids.clone();
        self.edit_pit(|pit| {
            for point in [&mut pit.anchor.at, &mut pit.entry.at, &mut pit.exit.at] {
                let here = lap_s(&point.station, &ids, layout).ok_or_else(|| {
                    EditError::BadField("the pit lane is off the track".to_owned())
                })?;
                let to = here + shift_m;
                if !layout.closed && !(0.0..=layout.length_m).contains(&to) {
                    return Err(EditError::BadField(
                        "the pit lane would run off the end of the track".to_owned(),
                    ));
                }
                let wrapped = if layout.closed {
                    to.rem_euclid(layout.length_m)
                } else {
                    to
                };
                point.station = station_at(wrapped, &ids, layout).ok_or_else(|| {
                    EditError::BadField("the pit lane is off the track".to_owned())
                })?;
            }
            Ok(())
        })
    }
}

impl Editor {
    /// The places that matter for the pit lane: the chosen start line's plan distance, the
    /// pit lane's entry and exit distances. `None` without a pit lane or a chosen start.
    fn pit_and_start(&self) -> Option<(f64, f64, f64)> {
        let doc = self.document();
        let pit = doc.pit_lane()?;
        let start = self.start_line_distance()?;
        let entry = lap_s(&pit.entry.at.station, doc.ids(), self.layout())?;
        let exit = lap_s(&pit.exit.at.station, doc.ids(), self.layout())?;
        Some((start, entry, exit))
    }

    /// How far the pit lane is from the chosen start line, metres along the track (zero
    /// when the start line is between its entry and exit). `None` without a pit lane or
    /// without a start line the user chose.
    #[must_use]
    pub fn pit_distance_from_start(&self) -> Option<f64> {
        let (start, entry, exit) = self.pit_and_start()?;
        let layout = self.layout();
        Some(gap_to_span(
            start,
            entry,
            exit,
            layout.length_m,
            layout.closed,
        ))
    }

    /// Moves the whole pit lane along the track so its middle (between entry and exit) sits
    /// at the chosen start line. One undo step.
    ///
    /// # Errors
    /// [`EditError::BadField`] with no pit lane or no chosen start line, or when the lane
    /// would run off an open section's end; the pit lane's own checks otherwise.
    pub fn move_pit_to_start(&mut self, now_ms: u64) -> Result<(), EditError> {
        let (start, entry, exit) = self.pit_and_start().ok_or_else(|| {
            EditError::BadField("choose a start/finish and add a pit lane first".to_owned())
        })?;
        let layout = self.layout();
        let (length, closed) = (layout.length_m, layout.closed);
        // The middle of the stretch the lane covers.
        let span = if closed {
            (exit - entry).rem_euclid(length)
        } else {
            exit - entry
        };
        let middle = entry + span / 2.0;
        let shift = shift_between(middle, start, length, closed);
        self.apply_surface(Some(MOVE_KEY), now_ms, |d, layout| {
            d.shift_pit(shift, layout)
        })
    }
}

#[cfg(test)]
mod tests;
