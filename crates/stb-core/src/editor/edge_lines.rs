//! The track's white edge line setting (T-231): whether the 5 inch line is painted
//! along both edges of the racing surface. Competition tracks have it and some small
//! club tracks do not, so it is a per-track choice, on by default. It changes no
//! layout, so the edit skips the layout and racing line rebuild.

use serde_json::{Map, Value};

use super::document::Document;
use super::state::Editor;
use crate::export::ExportSpec;

/// Save field holding the choice. The web app keeps it as an unknown field.
pub const EDGE_LINES_FIELD: &str = "edgeLines";
/// Merge key for changes to the choice, so repeated toggles are one undo step.
const EDGE_LINES_KEY: &str = "edge_lines";
/// What a track without the field has: the line is painted.
pub const EDGE_LINES_DEFAULT: bool = true;

/// Takes the setting out of a save's extra fields when it is a true or false value;
/// otherwise the default, with the field left in the extras so saving writes it back
/// as read.
pub(super) fn take_edge_lines(extras: &mut Map<String, Value>) -> bool {
    // Step 1: a true or false value, else the default and the field stays.
    let Some(on) = extras.get(EDGE_LINES_FIELD).and_then(Value::as_bool) else {
        return EDGE_LINES_DEFAULT;
    };
    // Step 2: the field is ours now, so it leaves the extras.
    extras.remove(EDGE_LINES_FIELD);
    on
}

impl Document {
    /// Whether the white edge line is painted along the road's edges.
    #[must_use]
    pub fn edge_lines(&self) -> bool {
        self.edge_lines
    }

    /// Turns the white edge line on or off.
    pub fn set_edge_lines(&mut self, on: bool) {
        self.edge_lines = on;
    }

    /// Writes the setting into a save when it is not the default, so older saves and
    /// untouched tracks stay as they were.
    pub(super) fn write_edge_lines(&self, save: &mut Map<String, Value>) {
        if self.edge_lines != EDGE_LINES_DEFAULT {
            save.insert(EDGE_LINES_FIELD.to_owned(), Value::Bool(self.edge_lines));
        }
    }

    /// `spec` with the track's looks that the export needs: its ground material and
    /// whether the edge line is painted.
    #[must_use]
    pub fn with_look(&self, spec: ExportSpec) -> ExportSpec {
        self.with_edge_lines(self.with_ground_material(spec))
    }

    /// `spec` with the track's edge line setting, for the export's paint.
    #[must_use]
    pub fn with_edge_lines(&self, mut spec: ExportSpec) -> ExportSpec {
        spec.scene.edge_lines = self.edge_lines;
        spec
    }
}

impl Editor {
    /// Turns the white edge line on or off, as one undo step.
    ///
    /// # Errors
    /// See [`Editor::apply_surface`].
    pub fn set_edge_lines(
        &mut self,
        on: bool,
        now_ms: u64,
    ) -> Result<(), super::document::EditError> {
        self.apply_surface(Some(EDGE_LINES_KEY), now_ms, |d, _| {
            d.set_edge_lines(on);
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests;
