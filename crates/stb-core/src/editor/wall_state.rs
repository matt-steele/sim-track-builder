//! The editor's wall edits (T-022): each one an undo step, with a drag of one wall's
//! end, height or gap merged into a single step. Walls never change the layout, so
//! like terrain edits they skip the layout and racing line rebuild.

use super::document::EditError;
use super::state::Editor;
use super::wall::WallEnd;
use crate::layout::{Station, station_at};
use crate::pit::Side;
use crate::wall::{Wall, WallError, WallFit, WallKind, WallSpan, wall_fit, wall_span};

/// Why a distance has no station: the layout has no elements.
const NO_ELEMENTS: &str = "the layout has no elements";
/// Merge key prefix for moves of one wall end.
const END_KEY: &str = "wall-end";
/// Merge key prefix for height changes of one wall.
const HEIGHT_KEY: &str = "wall-height";
/// Merge key prefix for gap changes of one wall.
const OFFSET_KEY: &str = "wall-offset";

impl Editor {
    /// The station at centreline distance `s` on the current layout.
    ///
    /// # Errors
    /// [`EditError::BadField`] when `s` is not a number.
    pub fn station_at_s(&self, s: f64) -> Result<Station, EditError> {
        if !s.is_finite() {
            return Err(EditError::BadField(format!("{s} is not a distance")));
        }
        // The editor keeps its ids and layout in step, so this only fails on an empty layout.
        station_at(s, self.document().ids(), self.layout())
            .ok_or(EditError::BadField(NO_ELEMENTS.to_owned()))
    }

    /// Every wall with where it lies on the current layout, or why it does not fit.
    #[must_use]
    pub fn wall_spans(&self) -> Vec<(&Wall, Result<WallSpan, WallError>)> {
        let doc = self.document();
        doc.walls()
            .iter()
            .map(|w| (w, wall_span(w, doc.ids(), self.layout())))
            .collect()
    }

    /// Every wall with where it lies and its gap along it, or why it does not fit.
    #[must_use]
    pub fn wall_fits(&self) -> Vec<(&Wall, Result<WallFit, WallError>)> {
        let doc = self.document();
        doc.walls()
            .iter()
            .map(|w| (w, wall_fit(w, doc.ids(), self.layout())))
            .collect()
    }

    /// Adds a wall of `kind` on `side` between centreline distances `from_s` and
    /// `to_s`, `offset_m` from the road edge; returns its id.
    ///
    /// # Errors
    /// See [`super::Document::add_wall`].
    pub fn add_wall(
        &mut self,
        (kind, side): (WallKind, Side),
        (from_s, to_s): (f64, f64),
        offset_m: f64,
        now_ms: u64,
    ) -> Result<String, EditError> {
        let ends = (self.station_at_s(from_s)?, self.station_at_s(to_s)?);
        self.apply_surface(None, now_ms, |d, layout| {
            d.add_wall((kind, side), ends, offset_m, layout)
        })
    }

    /// Changes wall `id`'s kind (and so its height to the kind's default).
    ///
    /// # Errors
    /// See [`super::Document::set_wall_kind`].
    pub fn set_wall_kind(
        &mut self,
        id: &str,
        kind: WallKind,
        now_ms: u64,
    ) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, layout| d.set_wall_kind(id, kind, layout))
    }

    /// Sets wall `id`'s energy diffusion layers and advertising surface.
    ///
    /// # Errors
    /// See [`super::Document::set_wall_layers`].
    pub fn set_wall_layers(
        &mut self,
        id: &str,
        layers: (u8, bool),
        now_ms: u64,
    ) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, layout| {
            d.set_wall_layers(id, layers, layout)
        })
    }

    /// Moves wall `id` to `side` of the road.
    ///
    /// # Errors
    /// See [`super::Document::set_wall_side`].
    pub fn set_wall_side(&mut self, id: &str, side: Side, now_ms: u64) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, layout| d.set_wall_side(id, side, layout))
    }

    /// Sets wall `id`'s height. One drag is one undo step.
    ///
    /// # Errors
    /// See [`super::Document::set_wall_height`].
    pub fn set_wall_height(
        &mut self,
        id: &str,
        height_m: f64,
        now_ms: u64,
    ) -> Result<(), EditError> {
        let key = format!("{HEIGHT_KEY}:{id}");
        self.apply_surface(Some(&key), now_ms, |d, layout| {
            d.set_wall_height(id, height_m, layout)
        })
    }

    /// Sets wall `id`'s gap from the road edge. One drag is one undo step.
    ///
    /// # Errors
    /// See [`super::Document::set_wall_offset`].
    pub fn set_wall_offset(
        &mut self,
        id: &str,
        offset_m: f64,
        now_ms: u64,
    ) -> Result<(), EditError> {
        let key = format!("{OFFSET_KEY}:{id}");
        self.apply_surface(Some(&key), now_ms, |d, layout| {
            d.set_wall_offset(id, offset_m, layout)
        })
    }

    /// Moves `end` of wall `id` to centreline distance `s`. One drag is one undo step.
    ///
    /// # Errors
    /// See [`super::Document::move_wall_end`].
    pub fn move_wall_end(
        &mut self,
        id: &str,
        end: WallEnd,
        s: f64,
        now_ms: u64,
    ) -> Result<(), EditError> {
        let at = self.station_at_s(s)?;
        let key = format!("{END_KEY}:{id}:{end:?}");
        self.apply_surface(Some(&key), now_ms, |d, layout| {
            d.move_wall_end(id, end, at, layout)
        })
    }

    /// Removes wall `id`.
    ///
    /// # Errors
    /// See [`super::Document::remove_wall`].
    pub fn remove_wall(&mut self, id: &str, now_ms: u64) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, _| d.remove_wall(id))
    }
}

#[cfg(test)]
mod tests;
