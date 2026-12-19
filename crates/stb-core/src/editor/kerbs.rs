//! Kerbs in the document (T-020, SURF-1): their save field, what happens to them when
//! elements are removed or the track is reversed, and the edits the editor offers
//! (add, change width, height, profile or side, move an end, remove). Every edit
//! checks its arguments first, so a refused edit changes nothing.

use serde_json::{Map, Value, json};

use super::document::{Document, EditError};
use crate::kerb::{
    DEFAULT_HEIGHT_M, DEFAULT_PROFILE, DEFAULT_WIDTH_M, KERB_ID_PREFIX, Kerb, KerbColours,
    KerbLook, KerbProfile, ProfilePoint, Ribs, check_kerbs,
};
use crate::layout::Station;
use crate::pit::Side;

/// Save field holding the kerbs. The web app keeps it as an unknown field.
pub const KERBS_FIELD: &str = "kerbs";

/// Which end of a kerb an edit moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KerbEnd {
    /// Where it starts.
    Start,
    /// Where it ends.
    End,
}

/// Whether `kerbs` can belong to a document whose element ids are `ids`.
fn fits(kerbs: &[Kerb], ids: &[String]) -> Result<(), String> {
    check_kerbs(kerbs)?;
    if kerbs
        .iter()
        .flat_map(Kerb::stations)
        .any(|s| !ids.contains(&s.element))
    {
        return Err("every kerb must lie on this track's elements".to_owned());
    }
    Ok(())
}

/// Takes the kerbs out of a save's extra fields when they read and fit `ids`.
/// Otherwise the field stays in the extras untouched, so saving writes it back as read.
pub(super) fn take_kerbs(extras: &mut Map<String, Value>, ids: &[String]) -> Vec<Kerb> {
    // Read the field; any problem leaves it as an extra.
    let Some(value) = extras.get(KERBS_FIELD) else {
        return Vec::new();
    };
    let Ok(kerbs) = serde_json::from_value::<Vec<Kerb>>(value.clone()) else {
        return Vec::new();
    };
    if fits(&kerbs, ids).is_err() {
        return Vec::new();
    }
    extras.remove(KERBS_FIELD);
    kerbs
}

/// The error for an id that names no kerb.
fn no_kerb(id: &str) -> EditError {
    EditError::BadField(format!("there is no kerb {id}"))
}

impl Document {
    /// The kerbs, in the order they were added.
    #[must_use]
    pub fn kerbs(&self) -> &[Kerb] {
        &self.kerbs
    }

    /// Replaces every kerb at once (opening a file, default placement and tests).
    ///
    /// # Errors
    /// [`EditError::BadField`] when the list fails [`check_kerbs`] or a station is not
    /// on this track; nothing changes then.
    pub fn set_kerbs(&mut self, kerbs: Vec<Kerb>) -> Result<(), EditError> {
        fits(&kerbs, &self.ids).map_err(EditError::BadField)?;
        self.kerbs = kerbs;
        Ok(())
    }

    /// Writes the kerbs into a save, when there are any.
    pub(super) fn write_kerbs(&self, save: &mut Map<String, Value>) {
        // Leave the field out entirely when there are none, as for the areas.
        if !self.kerbs.is_empty() {
            save.insert(KERBS_FIELD.to_owned(), json!(self.kerbs));
        }
    }

    /// Drops every kerb with an end on the element at `index`, which is being removed.
    /// Undo brings them back with the element.
    pub(super) fn drop_kerbs_on(&mut self, index: usize) {
        let gone = &self.ids[index];
        self.kerbs
            .retain(|k| k.stations().all(|s| &s.element != gone));
    }

    /// After the elements were reversed: each kerb stays where it is on the ground.
    pub(super) fn reverse_kerbs(&mut self) {
        for kerb in &mut self.kerbs {
            *kerb = kerb.reversed();
        }
    }

    /// The number after the largest `k<number>` id in use, for the next new kerb.
    #[must_use]
    pub fn next_kerb_number(&self) -> u64 {
        let used = self
            .kerbs
            .iter()
            .filter_map(|k| k.id.strip_prefix(KERB_ID_PREFIX)?.parse::<u64>().ok());
        used.max().unwrap_or(0) + 1
    }

    /// Adds a kerb with the default width, height and profile on `side` from `start`
    /// to `end`; returns its id.
    ///
    /// # Errors
    /// [`EditError::BadField`] for a station off this track or at the kerb limit.
    pub fn add_kerb(
        &mut self,
        side: Side,
        start: Station,
        end: Station,
    ) -> Result<String, EditError> {
        // Check the whole new list, so the count limit applies too.
        let id = format!("{KERB_ID_PREFIX}{}", self.next_kerb_number());
        let mut kerbs = self.kerbs.clone();
        kerbs.push(Kerb {
            id: id.clone(),
            side,
            start,
            end,
            width_m: DEFAULT_WIDTH_M,
            height_m: DEFAULT_HEIGHT_M,
            profile: DEFAULT_PROFILE,
            look: KerbLook::default(),
        });
        self.set_kerbs(kerbs)?;
        Ok(id)
    }

    /// Runs `change` on a copy of kerb `id` and keeps it if the list still fits.
    pub(super) fn edit_kerb(
        &mut self,
        id: &str,
        change: impl FnOnce(&mut Kerb),
    ) -> Result<(), EditError> {
        let index = self
            .kerbs
            .iter()
            .position(|k| k.id == id)
            .ok_or_else(|| no_kerb(id))?;
        let mut kerbs = self.kerbs.clone();
        change(&mut kerbs[index]);
        self.set_kerbs(kerbs)
    }

    /// Sets kerb `id`'s width, metres.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id or a width out of range.
    pub fn set_kerb_width(&mut self, id: &str, width_m: f64) -> Result<(), EditError> {
        self.edit_kerb(id, |k| k.width_m = width_m)
    }

    /// Sets kerb `id`'s height, metres.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id or a height out of range.
    pub fn set_kerb_height(&mut self, id: &str, height_m: f64) -> Result<(), EditError> {
        self.edit_kerb(id, |k| k.height_m = height_m)
    }

    /// Sets kerb `id`'s cross profile.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id.
    pub fn set_kerb_profile(&mut self, id: &str, profile: KerbProfile) -> Result<(), EditError> {
        self.edit_kerb(id, |k| {
            // Custom keeps the shape as it is, now free to edit; a preset replaces it.
            k.look.profile_points =
                (profile == KerbProfile::Custom).then(|| k.shape().points().to_vec());
            k.profile = profile;
        })
    }

    /// Sets the points of kerb `id`'s cross profile between its edges, which makes
    /// the profile custom.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id or points out of range or order.
    pub fn set_kerb_points(
        &mut self,
        id: &str,
        points: Vec<ProfilePoint>,
    ) -> Result<(), EditError> {
        self.edit_kerb(id, |k| {
            k.look.profile_points = Some(points);
            k.profile = KerbProfile::Custom;
        })
    }

    /// Gives kerb `id` ribs (`Some`) or makes it smooth again (`None`).
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id or ribs out of range.
    pub fn set_kerb_ribs(&mut self, id: &str, ribs: Option<Ribs>) -> Result<(), EditError> {
        self.edit_kerb(id, |k| k.look.ribs = ribs)
    }

    /// Gives kerb `id` its own repeating colours (`Some`) or the red and white default.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id, a pattern out of range, or more
    /// different patterns than the track's kerb texture holds.
    pub fn set_kerb_colours(
        &mut self,
        id: &str,
        colours: Option<KerbColours>,
    ) -> Result<(), EditError> {
        self.edit_kerb(id, |k| k.look.colours = colours)
    }

    /// Moves kerb `id` to the other edge of the road, over the same stretch.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id.
    pub fn set_kerb_side(&mut self, id: &str, side: Side) -> Result<(), EditError> {
        self.edit_kerb(id, |k| k.side = side)
    }

    /// Moves one end of kerb `id` to `to`.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id or a station off this track.
    pub fn move_kerb_end(&mut self, id: &str, end: KerbEnd, to: Station) -> Result<(), EditError> {
        self.edit_kerb(id, |k| match end {
            KerbEnd::Start => k.start = to,
            KerbEnd::End => k.end = to,
        })
    }

    /// Removes kerb `id`.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id.
    pub fn remove_kerb(&mut self, id: &str) -> Result<(), EditError> {
        let before = self.kerbs.len();
        self.kerbs.retain(|k| k.id != id);
        if self.kerbs.len() == before {
            return Err(no_kerb(id));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
