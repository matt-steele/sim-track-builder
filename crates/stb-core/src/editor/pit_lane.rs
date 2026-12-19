//! The pit lane in the document (T-039): adding and removing it, editing its body
//! elements, keeping it valid when main-track elements go, and its save field.
//!
//! Every pit edit runs on a copy that must pass [`PitLaneSpec::check`] before it
//! is kept, so the document never holds a pit lane that cannot be built.

use serde_json::{Map, Value, json};

use super::document::{Document, EditError};
use super::element::{ElementKind, kind_of, new_element};
use super::patch::patched;
use crate::layout::Layout;
use crate::pit::{PIT_ELEMENT_ID_PREFIX as PIT_ID_PREFIX, PitElement, PitLaneSpec, inside_side};

/// Save field holding the pit lane. The web app keeps it as an unknown field.
pub const PIT_LANE_FIELD: &str = "pitLane";

/// The error for a pit edit on a track with no pit lane.
fn no_pit_lane() -> EditError {
    EditError::BadField("this track has no pit lane".to_owned())
}

/// The error for adding a pit lane to a track that has one.
fn already_has_pit() -> EditError {
    EditError::BadField("this track already has a pit lane".to_owned())
}

/// Takes the pit lane out of a save's extra fields when it reads and passes its
/// checks against `main_ids`. Otherwise the field stays in the extras untouched,
/// so saving writes it back exactly as it was read.
pub(super) fn take_pit_lane(
    extras: &mut Map<String, Value>,
    main_ids: &[String],
) -> Option<PitLaneSpec> {
    let value = extras.get(PIT_LANE_FIELD)?;
    let mut spec: PitLaneSpec = serde_json::from_value(value.clone()).ok()?;
    // Saves from before box size was checked still load, with the size fitted to today's rules.
    spec.migrate_box_size();
    spec.check(main_ids).ok()?;
    extras.remove(PIT_LANE_FIELD);
    Some(spec)
}

/// The next free body element id: one past the largest `p<number>` in use.
fn next_pit_id(spec: &PitLaneSpec) -> String {
    let used = spec
        .elements
        .iter()
        .filter_map(|e| e.id.strip_prefix(PIT_ID_PREFIX)?.parse::<u64>().ok());
    format!("{PIT_ID_PREFIX}{}", used.max().unwrap_or(0) + 1)
}

impl Document {
    /// The pit lane, if the track has one.
    #[must_use]
    pub fn pit_lane(&self) -> Option<&PitLaneSpec> {
        self.pit.as_ref()
    }

    /// Runs `edit` on a copy of the pit lane and keeps it only if it passes its checks.
    pub(super) fn edit_pit<T>(
        &mut self,
        edit: impl FnOnce(&mut PitLaneSpec) -> Result<T, EditError>,
    ) -> Result<T, EditError> {
        let mut next = self.pit.clone().ok_or_else(no_pit_lane)?;
        let out = edit(&mut next)?;
        next.check(&self.ids).map_err(EditError::Pit)?;
        self.pit = Some(next);
        Ok(out)
    }

    /// A new pit lane for main element `index` on `layout` (the built track), on the
    /// circuit's inside and sized to the straight round the element
    /// ([`PitLaneSpec::fitted`], T-154). Nothing changes until [`Document::put_pit_lane`].
    ///
    /// # Errors
    /// [`EditError::NoSuchElement`], or [`EditError::BadField`] when there already is one.
    pub fn new_pit_lane(&self, index: usize, layout: &Layout) -> Result<PitLaneSpec, EditError> {
        self.element(index)?;
        if self.pit.is_some() {
            return Err(already_has_pit());
        }
        let side = inside_side(&self.track);
        Ok(PitLaneSpec::fitted(
            &self.track,
            &self.ids,
            layout,
            index,
            side,
        ))
    }

    /// Puts `spec` in as the track's pit lane.
    ///
    /// # Errors
    /// [`EditError::BadField`] when there already is one, or the pit lane's checks.
    pub fn put_pit_lane(&mut self, spec: PitLaneSpec) -> Result<(), EditError> {
        if self.pit.is_some() {
            return Err(already_has_pit());
        }
        spec.check(&self.ids).map_err(EditError::Pit)?;
        self.pit = Some(spec);
        Ok(())
    }

    /// Tests' shortcut: builds the track and adds a pit lane beside element `index`.
    #[cfg(test)]
    pub(crate) fn add_pit_lane(&mut self, index: usize) -> Result<(), EditError> {
        let layout = crate::layout::build_layout(&self.track).map_err(EditError::Layout)?;
        let spec = self.new_pit_lane(index, &layout)?;
        self.put_pit_lane(spec)
    }

    /// Removes the pit lane; nothing happens when there is none. Undo brings it back.
    pub fn remove_pit_lane(&mut self) {
        self.pit = None;
    }

    /// Adds a body element of `kind` at `index` (0 to the body's length), at the width
    /// of the element before it (or after it, at the front). Returns `index`.
    ///
    /// # Errors
    /// [`EditError::NoSuchElement`] past the end, or the pit lane's checks.
    pub fn insert_pit_element(
        &mut self,
        kind: ElementKind,
        index: usize,
    ) -> Result<usize, EditError> {
        self.edit_pit(|pit| {
            if index > pit.elements.len() {
                return Err(EditError::NoSuchElement(index));
            }
            // Width carries on from the neighbour, as main-track inserts do.
            let neighbour = &pit.elements[index.saturating_sub(1).min(pit.elements.len() - 1)];
            let id = next_pit_id(pit);
            let spec = new_element(kind, neighbour.spec.width_m());
            pit.elements.insert(index, PitElement { id, spec });
            Ok(index)
        })
    }

    /// Removes the body element at `index`; the body keeps at least one.
    ///
    /// # Errors
    /// [`EditError::NoSuchElement`], or the pit lane's checks for the last element.
    pub fn remove_pit_element(&mut self, index: usize) -> Result<(), EditError> {
        self.edit_pit(|pit| {
            if index >= pit.elements.len() {
                return Err(EditError::NoSuchElement(index));
            }
            pit.elements.remove(index);
            Ok(())
        })
    }

    /// Changes a body element's kind, keeping its id and width.
    ///
    /// # Errors
    /// [`EditError::NoSuchElement`].
    pub fn change_pit_kind(&mut self, index: usize, kind: ElementKind) -> Result<(), EditError> {
        self.edit_pit(|pit| {
            let element = pit
                .elements
                .get_mut(index)
                .ok_or(EditError::NoSuchElement(index))?;
            if kind_of(&element.spec) != kind {
                element.spec = new_element(kind, element.spec.width_m());
            }
            Ok(())
        })
    }

    /// Sets one field of a body element by its save name, as [`Document::set_field`] does
    /// for main-track elements.
    ///
    /// # Errors
    /// [`EditError::NoSuchElement`], [`EditError::BadField`], or the pit lane's checks.
    pub fn set_pit_field(
        &mut self,
        index: usize,
        name: &str,
        value: Value,
    ) -> Result<(), EditError> {
        self.edit_pit(|pit| {
            let element = pit
                .elements
                .get_mut(index)
                .ok_or(EditError::NoSuchElement(index))?;
            element.spec = patched(&element.spec, name, value)?;
            Ok(())
        })
    }

    /// Before main element `index` is removed, moves any pit lane place on it to the
    /// end of the element before it (or the start of the one after, for the first),
    /// so the pit lane stays valid. The removal is refused elsewhere if too few remain.
    pub(super) fn rehome_pit_points(&mut self, index: usize) {
        let Some(pit) = self.pit.as_mut() else {
            return;
        };
        let gone = &self.ids[index];
        let (to, fraction) = match index.checked_sub(1) {
            Some(before) => (&self.ids[before], 1.0),
            None => (&self.ids[(index + 1) % self.ids.len()], 0.0),
        };
        for point in [&mut pit.anchor.at, &mut pit.entry.at, &mut pit.exit.at] {
            if &point.station.element == gone {
                point.station.element.clone_from(to);
                point.station.fraction = fraction;
            }
        }
    }

    /// Writes the pit lane into a save, when the track has one.
    pub(super) fn write_pit_lane(&self, save: &mut Map<String, Value>) {
        if let Some(pit) = &self.pit {
            save.insert(PIT_LANE_FIELD.to_owned(), json!(pit));
        }
    }
}

#[cfg(test)]
mod tests;
