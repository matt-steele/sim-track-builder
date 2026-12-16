//! Choosing the start/finish straight (T-073). By default export puts the start
//! line, grid and pit boxes on the straightest stretch of the lap. The user can
//! instead pin them to one straight; export then fits them inside that element.
//!
//! The choice is kept by element id, so it follows the straight through edits. It
//! only counts while that id exists and is still a straight: deleting the element or
//! turning it into a corner falls back to automatic placement, and undo brings it back.
//!
//! On a chosen straight the start line is a draggable part of it: its distance from
//! the straight's start is kept, the grid fits behind it and the pits ahead. The straight
//! is the whole run of consecutive straight elements around the chosen one (see
//! `start_run`), so its length and start are those of the run.

use serde_json::{Map, Value, json};

use super::document::{Document, EditError};
use super::runs::plain_run;
use super::state::{Editor, Placement};
use crate::export::{ExportError, StartAt};
use crate::layout::{ElementSpec, station_at};
use crate::scene::{SceneError, StraightFit, fit_on_straight};

/// Save field holding the start/finish element's id. The web app ignores it.
pub const START_FIELD: &str = "startElement";
/// Save field holding the start line's distance along that straight, metres.
pub const START_LINE_FIELD: &str = "startLineM";
/// Merge key for dragging the start line, so one drag is one undo step.
const START_LINE_KEY: &str = "start-line";

/// Takes the start/finish id out of a save's extra fields, if it is there and a string.
pub(super) fn take_start(extras: &mut Map<String, Value>) -> Option<String> {
    match extras.remove(START_FIELD)? {
        Value::String(id) if !id.is_empty() => Some(id),
        _ => None,
    }
}

/// Takes the start line distance out of a save's extra fields, if it is a finite number.
pub(super) fn take_start_line(extras: &mut Map<String, Value>) -> Option<f64> {
    extras
        .remove(START_LINE_FIELD)?
        .as_f64()
        .filter(|m| m.is_finite())
}

impl Document {
    /// Index of the chosen start/finish straight, or `None` for automatic placement.
    #[must_use]
    pub fn start_element(&self) -> Option<usize> {
        let id = self.start.as_ref()?;
        let index = self.ids.iter().position(|i| i == id)?;
        matches!(self.track.elements[index], ElementSpec::Straight(_)).then_some(index)
    }

    /// Chooses the straight at `index` as the start/finish, or automatic placement with `None`.
    ///
    /// # Errors
    /// [`EditError::NoSuchElement`] past the end; [`EditError::BadField`] for an element
    /// that is not a straight.
    pub fn set_start_element(&mut self, index: Option<usize>) -> Result<(), EditError> {
        let Some(index) = index else {
            self.start = None;
            return Ok(());
        };
        if !matches!(self.element(index)?, ElementSpec::Straight(_)) {
            return Err(EditError::BadField(
                "only a straight can be the start/finish".to_owned(),
            ));
        }
        // The saved line counts from the chosen straight's plain straights (`runs::plain_run`),
        // so it stays right only while those are the same; otherwise the line goes back to
        // the best place. `Editor::set_start_element` re-bases it within one run instead.
        let anchor = |i: usize| *plain_run(&self.track.elements, i).start();
        if self.start_element().map(anchor) != Some(anchor(index)) {
            self.start_line_m = None;
        }
        self.start = Some(self.ids[index].clone());
        Ok(())
    }

    /// Where the user put the start line on the chosen straight, metres from its
    /// start, or `None` when it goes where the most grid slots fit.
    #[must_use]
    pub fn start_line_m(&self) -> Option<f64> {
        self.start_element().and(self.start_line_m)
    }

    /// Writes the start/finish id into a save, when one is chosen and still counts.
    pub(super) fn write_start(&self, save: &mut Map<String, Value>) {
        if let Some(index) = self.start_element() {
            save.insert(START_FIELD.to_owned(), json!(self.ids[index]));
            if let Some(line_m) = self.start_line_m {
                save.insert(START_LINE_FIELD.to_owned(), json!(line_m));
            }
        }
    }
}

impl Editor {
    /// Chooses the straight at `index` as the start/finish, or automatic placement with
    /// `None`. One undo step; the layout does not move.
    ///
    /// # Errors
    /// See [`Document::set_start_element`].
    pub fn set_start_element(
        &mut self,
        index: Option<usize>,
        now_ms: u64,
    ) -> Result<(), EditError> {
        // Another element of the same run keeps the line where it is on the road.
        let kept = index
            .filter(|&i| self.document().in_start_run(i))
            .zip(self.start_line_on_run())
            .map(|(i, along)| self.saved_line_m(self.document().run_around(i), i, along));
        self.apply_placed(Placement::AsEdited, None, now_ms, |d| {
            d.set_start_element(index)?;
            if kept.is_some() {
                d.start_line_m = kept;
            }
            Ok(None)
        })
    }

    /// The start line and the markers that fit around it on the chosen straight, as the
    /// grid design asks for them (T-023), or `None` for automatic placement.
    ///
    /// # Errors
    /// [`SceneError::StartTooShort`] when the straight cannot hold one slot and one box.
    #[must_use]
    pub fn start_fit(&self) -> Option<Result<StraightFit, SceneError>> {
        let (_, length) = self.start_straight()?;
        let doc = self.document();
        Some(fit_on_straight(
            length,
            self.start_line_on_run(),
            self.start_wanted(),
            &doc.grid().shape,
        ))
    }

    /// Lap distance of the start line on the chosen straight, metres, or `None` for
    /// automatic placement or a straight too short for it.
    #[must_use]
    pub fn start_line_distance(&self) -> Option<f64> {
        let fit = self.start_fit()?.ok()?;
        Some(self.on_run(self.document().start_run()?, fit.line_m))
    }

    /// The start line export should use: the chosen one, else the automatic one on the
    /// longest run (T-157), or `None` to leave it to the straightest stretch of the lap.
    ///
    /// # Errors
    /// [`ExportError::Scene`] when the chosen straight is too short.
    pub fn export_start(&self) -> Result<Option<StartAt>, ExportError> {
        let Some(fit) = self.start_fit().transpose()? else {
            return Ok(self.auto_start_fit().map(|(distance_m, fit)| StartAt {
                distance_m,
                markers: fit.markers,
            }));
        };
        let distance_m = self.start_line_distance().unwrap_or(fit.line_m);
        Ok(Some(StartAt {
            distance_m,
            markers: fit.markers,
        }))
    }

    /// Makes the straight at `index` (and its run of straights and kinks) the start/finish
    /// and puts the start line `line_m` metres along that run, clamped to it, in one undo
    /// step (T-139: a click on the map). A kink inside a run picks the run's first
    /// straight (T-156).
    ///
    /// # Errors
    /// [`EditError::NoSuchElement`] past the end; [`EditError::BadField`] for a corner
    /// outside any run or a distance that is not finite.
    pub fn place_start(&mut self, index: usize, line_m: f64, now_ms: u64) -> Result<(), EditError> {
        if !line_m.is_finite() {
            return Err(EditError::BadField(
                "the start line position must be a number".to_owned(),
            ));
        }
        // The run's length bounds the line; a corner outside a run is refused by the edit below.
        let run = self.document().run_around(index);
        let (_, length) = self.run_span(run).ok_or(EditError::NoSuchElement(index))?;
        let chosen = if self
            .document()
            .element(index)
            .is_ok_and(|e| matches!(e, ElementSpec::Straight(_)))
        {
            index
        } else {
            run.first
        };
        let at = self.saved_line_m(run, chosen, line_m.clamp(0.0, length));
        self.apply_placed(Placement::AsEdited, None, now_ms, |d| {
            d.set_start_element(Some(chosen))?;
            d.start_line_m = Some(at);
            Ok(None)
        })
    }

    /// Makes the straight at lap distance `s` the start/finish and puts the start line
    /// there, in one undo step: what a click on the map does (T-139).
    ///
    /// # Errors
    /// [`EditError::BadField`] for a place on a corner or off the track, or a distance
    /// that is not finite.
    pub fn place_start_at(&mut self, s: f64, now_ms: u64) -> Result<(), EditError> {
        // Which element holds the place, and where its run of straights begins.
        let doc = self.document();
        let layout = self.layout();
        let index = s
            .is_finite()
            .then(|| station_at(s, doc.ids(), layout))
            .flatten()
            .and_then(|st| doc.ids().iter().position(|id| *id == st.element))
            .ok_or_else(|| EditError::BadField("pick a place on the track".to_owned()))?;
        let along = self.along_run(doc.run_around(index), s.clamp(0.0, layout.length_m));
        self.place_start(index, along, now_ms)
    }

    /// Drags the start line to `line_m` metres along the chosen straight (clamped to it).
    /// One drag is one undo step; the layout does not move.
    ///
    /// # Errors
    /// [`EditError::BadField`] with no straight chosen or a value that is not finite.
    pub fn set_start_line(&mut self, line_m: f64, now_ms: u64) -> Result<(), EditError> {
        let doc = self.document();
        let (run, chosen) = doc.start_run().zip(doc.start_element()).ok_or_else(|| {
            EditError::BadField("choose a start/finish straight first".to_owned())
        })?;
        if !line_m.is_finite() {
            return Err(EditError::BadField(
                "the start line position must be a number".to_owned(),
            ));
        }
        let (_, length) = self.run_span(run).unwrap_or_default();
        let at = self.saved_line_m(run, chosen, line_m.clamp(0.0, length));
        self.apply_placed(Placement::AsEdited, Some(START_LINE_KEY), now_ms, |d| {
            d.start_line_m = Some(at);
            Ok(None)
        })
    }
}

#[cfg(test)]
mod tests;
