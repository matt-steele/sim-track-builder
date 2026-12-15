//! Sector lines in the document (T-024, SURF-5): their save field, what happens to
//! them when elements are removed or the track is reversed, and the edits the editor
//! offers (add, move, remove, back to automatic). Every edit checks its arguments
//! first, so a refused edit changes nothing.
//!
//! A document that has never placed a sector line is timed automatically (a third and
//! two thirds of the lap); that is `None`, and saves leave the field out. Once a line
//! is placed the list is the user's, and an empty list times the lap as one sector.

use serde_json::{Map, Value, json};

use super::document::{Document, EditError};
use crate::layout::Station;
use crate::timing::{SECTOR_ID_PREFIX, SectorLine, check_sector_lines};

/// Save field holding the sector lines. The web app keeps it as an unknown field.
pub const SECTOR_LINES_FIELD: &str = "sectorLines";

/// Whether `lines` can belong to a document whose element ids are `ids`.
fn fits(lines: &[SectorLine], ids: &[String]) -> Result<(), String> {
    check_sector_lines(lines)?;
    if lines.iter().any(|l| !ids.contains(&l.at.element)) {
        return Err("every sector line must lie on this track's elements".to_owned());
    }
    Ok(())
}

/// Takes the sector lines out of a save's extra fields when they read and fit `ids`.
/// Otherwise the field stays in the extras untouched, so saving writes it back as
/// read, and the track is timed automatically.
pub(super) fn take_sector_lines(
    extras: &mut Map<String, Value>,
    ids: &[String],
) -> Option<Vec<SectorLine>> {
    // Read the field; any problem leaves it as an extra.
    let value = extras.get(SECTOR_LINES_FIELD)?;
    let lines = serde_json::from_value::<Vec<SectorLine>>(value.clone()).ok()?;
    fits(&lines, ids).ok()?;
    extras.remove(SECTOR_LINES_FIELD);
    Some(lines)
}

/// The error for an id that names no sector line.
fn no_line(id: &str) -> EditError {
    EditError::BadField(format!("there is no sector line {id}"))
}

impl Document {
    /// The sector lines the user placed, in the order they were added; `None` when
    /// the track is timed automatically.
    #[must_use]
    pub fn sector_lines(&self) -> Option<&[SectorLine]> {
        self.sectors.as_deref()
    }

    /// Replaces the sector lines at once; `None` goes back to automatic timing.
    ///
    /// # Errors
    /// [`EditError::BadField`] when the list fails [`check_sector_lines`] or a line is
    /// not on this track; nothing changes then.
    pub fn set_sector_lines(&mut self, lines: Option<Vec<SectorLine>>) -> Result<(), EditError> {
        if let Some(lines) = &lines {
            fits(lines, &self.ids).map_err(EditError::BadField)?;
        }
        self.sectors = lines;
        Ok(())
    }

    /// Writes the sector lines into a save, unless the track is timed automatically.
    pub(super) fn write_sector_lines(&self, save: &mut Map<String, Value>) {
        // An empty list is written: it means "one sector", not "automatic".
        if let Some(lines) = &self.sectors {
            save.insert(SECTOR_LINES_FIELD.to_owned(), json!(lines));
        }
    }

    /// Drops any sector line on the element at `index`, which is being removed. Undo
    /// brings it back with the element.
    pub(super) fn drop_sector_lines_on(&mut self, index: usize) {
        let gone = &self.ids[index];
        if let Some(lines) = &mut self.sectors {
            lines.retain(|l| &l.at.element != gone);
        }
    }

    /// After the elements were reversed: each line stays where it is on the ground.
    pub(super) fn reverse_sector_lines(&mut self) {
        for line in self.sectors.iter_mut().flatten() {
            *line = line.reversed();
        }
    }

    /// The number after the largest `s<number>` id in use, for the next new line.
    #[must_use]
    pub fn next_sector_number(&self) -> u64 {
        let used = self
            .sectors
            .iter()
            .flatten()
            .filter_map(|l| l.id.strip_prefix(SECTOR_ID_PREFIX)?.parse::<u64>().ok());
        used.max().unwrap_or(0) + 1
    }

    /// Adds a sector line at `at` and returns its id. On an automatically timed
    /// track this starts the user's own list with this one line.
    ///
    /// # Errors
    /// [`EditError::BadField`] for a station off this track or past
    /// [`crate::timing::MAX_SECTOR_LINES`] lines.
    pub fn add_sector_line(&mut self, at: Station) -> Result<String, EditError> {
        // Check the whole new list, so the count limit applies too.
        let id = format!("{SECTOR_ID_PREFIX}{}", self.next_sector_number());
        let mut lines = self.sectors.clone().unwrap_or_default();
        lines.push(SectorLine::new(&id, at));
        self.set_sector_lines(Some(lines))?;
        Ok(id)
    }

    /// Moves sector line `id` to `to`.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id or a station off this track.
    pub fn move_sector_line(&mut self, id: &str, to: Station) -> Result<(), EditError> {
        let mut lines = self.sectors.clone().unwrap_or_default();
        let line = lines
            .iter_mut()
            .find(|l| l.id == id)
            .ok_or_else(|| no_line(id))?;
        line.at = to;
        self.set_sector_lines(Some(lines))
    }

    /// Removes sector line `id`. Removing the last one leaves a lap timed as one
    /// sector, not automatic timing.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id.
    pub fn remove_sector_line(&mut self, id: &str) -> Result<(), EditError> {
        let lines = self.sectors.as_mut().ok_or_else(|| no_line(id))?;
        let before = lines.len();
        lines.retain(|l| l.id != id);
        if lines.len() == before {
            return Err(no_line(id));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
