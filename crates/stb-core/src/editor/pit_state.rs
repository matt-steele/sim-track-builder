//! The editor's pit lane edits (T-039): each one an undo step, with drags and
//! repeated changes to one setting merged into a single step. Pit edits never move
//! the main track, so they are placed as edited.

use serde_json::Value;

use super::document::EditError;
use super::element::ElementKind;
use super::pit_points::PitPlace;
use super::state::{Editor, Placement};
use crate::pit::{PitEnd, PitShape, PitShapeError, Side, build_pit, short_straight_warning};

/// The name of a pit end in merge keys.
fn end_name(end: PitEnd) -> &'static str {
    match end {
        PitEnd::Entry => "entry",
        PitEnd::Exit => "exit",
    }
}

/// The name of a pit place in merge keys.
fn place_name(place: PitPlace) -> &'static str {
    match place {
        PitPlace::Body => "body",
        PitPlace::Merge(end) => end_name(end),
    }
}

impl Editor {
    /// The pit lane built on the current layout, or `None` when the track has none.
    /// Built on demand: it takes well under a millisecond for a typical lane. A lane far
    /// longer than its straight carries a [`PitWarning::ShortStraight`] (T-261).
    #[must_use]
    pub fn pit_shape(&self) -> Option<Result<PitShape, PitShapeError>> {
        // Step 1: build the lane.
        let doc = self.document();
        let spec = doc.pit_lane()?;
        let mut built = build_pit(spec, doc.ids(), self.layout());
        // Step 2: flag a lane that does not fit its straight.
        if let Ok(shape) = &mut built {
            let warning =
                short_straight_warning(spec, doc.track(), doc.ids(), self.layout(), shape.length_m);
            shape.warnings.extend(warning);
        }
        Some(built)
    }

    /// Where the merge at `end` joins the track: the main element's index and how far
    /// along it, metres. `None` without a pit lane or when its element is gone.
    #[must_use]
    pub fn pit_merge_place(&self, end: PitEnd) -> Option<(usize, f64)> {
        let at = &self.document().pit_lane()?.merge(end).at.station;
        let index = self
            .document()
            .ids()
            .iter()
            .position(|id| *id == at.element)?;
        Some((index, at.fraction * self.layout().element_length_m(index)))
    }

    /// Adds a pit lane beside main element `index`, sized to the straight it is on.
    ///
    /// # Errors
    /// See [`super::Document::new_pit_lane`].
    pub fn add_pit_lane(&mut self, index: usize, now_ms: u64) -> Result<(), EditError> {
        let spec = self.document().new_pit_lane(index, self.layout())?;
        self.apply_placed(Placement::AsEdited, None, now_ms, |d| {
            d.put_pit_lane(spec).map(|()| None)
        })
    }

    /// Removes the pit lane.
    ///
    /// # Errors
    /// Never in practice; kept for a uniform API.
    pub fn remove_pit_lane(&mut self, now_ms: u64) -> Result<(), EditError> {
        self.apply_placed(Placement::AsEdited, None, now_ms, |d| {
            d.remove_pit_lane();
            Ok(None)
        })
    }

    /// Adds a pit body element of `kind` at `index`.
    ///
    /// # Errors
    /// See [`super::Document::insert_pit_element`].
    pub fn insert_pit_element(
        &mut self,
        kind: ElementKind,
        index: usize,
        now_ms: u64,
    ) -> Result<(), EditError> {
        self.apply_placed(Placement::AsEdited, None, now_ms, |d| {
            d.insert_pit_element(kind, index).map(|_| None)
        })
    }

    /// Removes the pit body element at `index`.
    ///
    /// # Errors
    /// See [`super::Document::remove_pit_element`].
    pub fn remove_pit_element(&mut self, index: usize, now_ms: u64) -> Result<(), EditError> {
        self.apply_placed(Placement::AsEdited, None, now_ms, |d| {
            d.remove_pit_element(index).map(|()| None)
        })
    }

    /// Changes a pit body element's kind.
    ///
    /// # Errors
    /// See [`super::Document::change_pit_kind`].
    pub fn change_pit_kind(
        &mut self,
        index: usize,
        kind: ElementKind,
        now_ms: u64,
    ) -> Result<(), EditError> {
        self.apply_placed(Placement::AsEdited, None, now_ms, |d| {
            d.change_pit_kind(index, kind).map(|()| None)
        })
    }

    /// Sets one field of a pit body element. Rapid changes to the same field make one undo step.
    ///
    /// # Errors
    /// See [`super::Document::set_pit_field`].
    pub fn set_pit_field(
        &mut self,
        index: usize,
        name: &str,
        value: Value,
        now_ms: u64,
    ) -> Result<(), EditError> {
        let key = format!("pit-field:{index}:{name}");
        self.apply_placed(Placement::AsEdited, Some(&key), now_ms, |d| {
            d.set_pit_field(index, name, value).map(|()| None)
        })
    }

    /// Moves one of the pit lane's places on the track. One drag is one undo step.
    ///
    /// # Errors
    /// See [`super::Document::set_pit_place`].
    pub fn set_pit_place(
        &mut self,
        place: PitPlace,
        index: usize,
        fraction: f64,
        side: Side,
        now_ms: u64,
    ) -> Result<(), EditError> {
        let key = format!("pit-place:{}", place_name(place));
        self.apply_placed(Placement::AsEdited, Some(&key), now_ms, |d| {
            d.set_pit_place(place, index, fraction, side).map(|()| None)
        })
    }

    /// Moves the body's start along the track and away from or toward it. One drag is one undo step.
    ///
    /// # Errors
    /// See [`super::Document::set_pit_anchor`].
    pub fn move_pit_anchor(
        &mut self,
        index: usize,
        fraction: f64,
        side: Side,
        gap_m: f64,
        now_ms: u64,
    ) -> Result<(), EditError> {
        self.apply_placed(Placement::AsEdited, Some("pit-anchor"), now_ms, |d| {
            d.set_pit_anchor(index, fraction, side, gap_m)
                .map(|()| None)
        })
    }

    /// Sets one pit lane setting. Rapid changes to the same setting make one undo step.
    ///
    /// # Errors
    /// See [`super::Document::set_pit_setting`].
    pub fn set_pit_setting(
        &mut self,
        path: &str,
        value: Value,
        now_ms: u64,
    ) -> Result<(), EditError> {
        let key = format!("pit-setting:{path}");
        self.apply_placed(Placement::AsEdited, Some(&key), now_ms, |d| {
            d.set_pit_setting(path, value).map(|()| None)
        })
    }

    /// Adds a blend control point and returns its id.
    ///
    /// # Errors
    /// See [`super::Document::add_blend_point`].
    pub fn add_blend_point(
        &mut self,
        end: PitEnd,
        along: f64,
        offset_m: f64,
        now_ms: u64,
    ) -> Result<String, EditError> {
        let mut id = String::new();
        self.apply_placed(Placement::AsEdited, None, now_ms, |d| {
            id = d.add_blend_point(end, along, offset_m)?;
            Ok(None)
        })?;
        Ok(id)
    }

    /// Moves a blend control point. One drag is one undo step.
    ///
    /// # Errors
    /// See [`super::Document::move_blend_point`].
    pub fn move_blend_point(
        &mut self,
        end: PitEnd,
        id: &str,
        along: f64,
        offset_m: f64,
        now_ms: u64,
    ) -> Result<(), EditError> {
        let key = format!("pit-blend:{}:{id}", end_name(end));
        self.apply_placed(Placement::AsEdited, Some(&key), now_ms, |d| {
            d.move_blend_point(end, id, along, offset_m).map(|()| None)
        })
    }

    /// Removes a blend control point.
    ///
    /// # Errors
    /// See [`super::Document::remove_blend_point`].
    pub fn remove_blend_point(
        &mut self,
        end: PitEnd,
        id: &str,
        now_ms: u64,
    ) -> Result<(), EditError> {
        self.apply_placed(Placement::AsEdited, None, now_ms, |d| {
            d.remove_blend_point(end, id).map(|()| None)
        })
    }

    /// Puts the blend at `end` back to its default curve.
    ///
    /// # Errors
    /// See [`super::Document::reset_blend`].
    pub fn reset_blend(&mut self, end: PitEnd, now_ms: u64) -> Result<(), EditError> {
        self.apply_placed(Placement::AsEdited, None, now_ms, |d| {
            d.reset_blend(end).map(|()| None)
        })
    }
}

#[cfg(test)]
mod tests;
