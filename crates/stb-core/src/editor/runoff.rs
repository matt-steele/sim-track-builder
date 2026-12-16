//! Drivable off-track areas in the document (ground model, G 1/5): their save field,
//! what happens to them when elements are removed or the track is reversed, and
//! resolving them onto the current layout and road heights.

use serde_json::{Map, Value, json};

use super::document::{Document, EditError};
use super::state::Editor;
use crate::ground::{AreaError, AreaOutline, MAX_AREAS, RunoffArea, outlines};
use crate::surface::CurveError;

/// Save field holding the areas, as in the design's JSON. The web app keeps it as an
/// unknown field.
pub const RUNOFF_FIELD: &str = "runoffAreas";

/// Takes the areas out of a save's extra fields when they read, there are at most
/// [`MAX_AREAS`], their ids are unique and every station sits on one of `ids`.
/// Otherwise the field stays in the extras untouched, so saving writes it back as read.
pub(super) fn take_runoff(extras: &mut Map<String, Value>, ids: &[String]) -> Vec<RunoffArea> {
    // Read the field; any problem leaves it as an extra.
    let Some(value) = extras.get(RUNOFF_FIELD) else {
        return Vec::new();
    };
    let Ok(areas) = serde_json::from_value::<Vec<RunoffArea>>(value.clone()) else {
        return Vec::new();
    };
    if !fits(&areas, ids) {
        return Vec::new();
    }
    extras.remove(RUNOFF_FIELD);
    areas
}

/// Whether `areas` can belong to a document whose element ids are `ids`.
fn fits(areas: &[RunoffArea], ids: &[String]) -> bool {
    // Few enough, each id once, and every station on an element of this track.
    let mut seen: Vec<&str> = areas.iter().map(|a| a.id.as_str()).collect();
    seen.sort_unstable();
    seen.dedup();
    areas.len() <= MAX_AREAS
        && seen.len() == areas.len()
        && areas
            .iter()
            .flat_map(RunoffArea::stations)
            .all(|s| ids.contains(&s.element))
}

impl Document {
    /// The drivable off-track areas, in the order they were added.
    #[must_use]
    pub fn runoff_areas(&self) -> &[RunoffArea] {
        &self.runoff
    }

    /// Replaces every area at once (opening a file, tests, and the editing tools to come).
    ///
    /// # Errors
    /// [`EditError::BadField`] when there are too many areas, an id repeats or a
    /// station sits on an element this track does not have; nothing changes then.
    pub fn set_runoff_areas(&mut self, areas: Vec<RunoffArea>) -> Result<(), EditError> {
        if !fits(&areas, &self.ids) {
            return Err(EditError::BadField(format!(
                "areas need unique ids, at most {MAX_AREAS} of them, on this track's elements"
            )));
        }
        self.runoff = areas;
        Ok(())
    }

    /// Writes the areas into a save, when there are any.
    pub(super) fn write_runoff(&self, save: &mut Map<String, Value>) {
        // Leave the field out entirely when there are none, as for elevation points.
        if !self.runoff.is_empty() {
            save.insert(RUNOFF_FIELD.to_owned(), json!(self.runoff));
        }
    }

    /// Drops every area that uses the element at `index`, which is being removed.
    /// Undo brings them back with the element.
    pub(super) fn drop_runoff_on(&mut self, index: usize) {
        let gone = &self.ids[index];
        self.runoff
            .retain(|a| a.stations().all(|s| &s.element != gone));
    }

    /// After the elements were reversed: each area stays where it is on the ground.
    pub(super) fn reverse_runoff(&mut self) {
        for area in &mut self.runoff {
            *area = area.reversed();
        }
    }
}

impl Editor {
    /// Every area resolved onto the current layout and road heights, starting past the
    /// kerbs, in order. Each one either gives its outline or says why it cannot be built.
    ///
    /// # Errors
    /// [`CurveError`] only for a layout too degenerate for the road heights
    /// (see [`Editor::road_surface`]).
    pub fn runoff_outlines(&self) -> Result<Vec<Result<AreaOutline, AreaError>>, CurveError> {
        let surface = self.road_surface()?;
        let doc = self.document();
        let kerbs = self.fitting_kerb_bands();
        Ok(outlines(
            &doc.runoff,
            doc.ids(),
            self.layout(),
            &surface,
            &kerbs,
        ))
    }
}

#[cfg(test)]
mod tests;
