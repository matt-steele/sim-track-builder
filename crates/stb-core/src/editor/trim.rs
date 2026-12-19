//! Edge trims in the document: their save field, what happens to them when elements
//! are removed or the track is reversed, and the checked edits (add, place, remove).
//! A trim point is named by its index in the list. A refused edit changes nothing.

use serde_json::{Map, Value, json};

use super::document::{Document, EditError};
use crate::layout::{Layout, Station};
use crate::pit::Side;
use crate::trim::{EdgeTrim, check_trims};

/// The save field holding the trims.
pub const EDGE_TRIM_FIELD: &str = "edgeTrims";

/// Takes the trims out of a save's extra fields when they are all good and on `ids`;
/// otherwise none, with the field left in the extras so saving writes it back as read.
pub(super) fn take_edge_trims(extras: &mut Map<String, Value>, ids: &[String]) -> Vec<EdgeTrim> {
    // Step 1: read the field; any problem leaves it as an extra.
    let Some(value) = extras.get(EDGE_TRIM_FIELD) else {
        return Vec::new();
    };
    let Ok(trims) = serde_json::from_value::<Vec<EdgeTrim>>(value.clone()) else {
        return Vec::new();
    };
    // Step 2: every one must sit on an element of this track and hold sane values.
    let fits = trims.iter().all(|t| {
        ids.contains(&t.station.element)
            && t.trim_m.is_finite()
            && t.trim_m.abs() <= crate::trim::MAX_TRIM_M
            && (0.0..=1.0).contains(&t.station.fraction)
    });
    if !fits || trims.len() > crate::trim::MAX_EDGE_TRIMS {
        return Vec::new();
    }
    extras.remove(EDGE_TRIM_FIELD);
    trims
}

/// The error for an index the track has no trim point at.
fn no_trim(index: usize) -> EditError {
    EditError::BadField(format!("there is no edge trim point {index}"))
}

impl Document {
    /// The edge trim points, in the order added.
    #[must_use]
    pub fn edge_trims(&self) -> &[EdgeTrim] {
        &self.edge_trims
    }

    /// Writes the trims to `save`, leaving the field out when there are none.
    pub(super) fn write_edge_trims(&self, save: &mut Map<String, Value>) {
        if !self.edge_trims.is_empty() {
            save.insert(EDGE_TRIM_FIELD.to_owned(), json!(self.edge_trims));
        }
    }

    /// After an element was removed: its trim points go.
    pub(super) fn drop_edge_trims_on(&mut self, index: usize) {
        let gone = &self.ids[index];
        self.edge_trims.retain(|t| &t.station.element != gone);
    }

    /// After the elements were reversed: each point stays where it is on the ground.
    pub(super) fn reverse_edge_trims(&mut self) {
        for trim in &mut self.edge_trims {
            *trim = trim.reversed();
        }
    }

    /// Keeps `trims` as the document's when they check against `layout`.
    fn keep_trims(&mut self, trims: Vec<EdgeTrim>, layout: &Layout) -> Result<(), EditError> {
        check_trims(&trims, &self.ids, layout).map_err(|e| EditError::BadField(e.to_string()))?;
        self.edge_trims = trims;
        Ok(())
    }

    /// Adds a trim of `trim_m` on `side` at `station`; returns its index.
    ///
    /// # Errors
    /// [`EditError::BadField`] for a trim out of range, off the track, or too close to
    /// another on the same edge.
    pub fn add_edge_trim(
        &mut self,
        (side, station): (Side, Station),
        trim_m: f64,
        layout: &Layout,
    ) -> Result<usize, EditError> {
        let mut trims = self.edge_trims.clone();
        trims.push(EdgeTrim::new(side, station, trim_m));
        self.keep_trims(trims, layout)?;
        Ok(self.edge_trims.len() - 1)
    }

    /// Moves trim point `index` to `station` with trim `trim_m` (its edge stays).
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown index or a trim that would not fit.
    pub fn place_edge_trim(
        &mut self,
        index: usize,
        (station, trim_m): (Station, f64),
        layout: &Layout,
    ) -> Result<(), EditError> {
        let mut trims = self.edge_trims.clone();
        let point = trims.get_mut(index).ok_or_else(|| no_trim(index))?;
        (point.station, point.trim_m) = (station, trim_m);
        self.keep_trims(trims, layout)
    }

    /// Removes trim point `index`.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown index.
    pub fn remove_edge_trim(&mut self, index: usize) -> Result<(), EditError> {
        if index >= self.edge_trims.len() {
            return Err(no_trim(index));
        }
        self.edge_trims.remove(index);
        Ok(())
    }
}

#[cfg(test)]
mod tests;
