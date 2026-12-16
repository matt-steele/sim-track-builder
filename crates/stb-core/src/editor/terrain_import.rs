//! The imported real ground in the document (T-058): its save field and the document's
//! setter. The editor's import and alignment edits are in `terrain_import_state`.

use serde::Deserialize as _;
use serde_json::{Map, Value, json};

use super::document::{Document, EditError};
use crate::ground::{ImportedGround, ImportedGroundSave};

/// Save field holding the imported ground. The web app keeps it as an unknown field.
pub const IMPORT_FIELD: &str = "terrainImport";

/// Takes the imported ground out of a save's extra fields when it reads and passes
/// [`ImportedGround::check`]; otherwise None, with the field left in the extras so
/// saving writes it back as read.
pub(super) fn take_import(extras: &mut Map<String, Value>) -> Option<ImportedGround> {
    // Read the field (without copying it); any problem leaves it as an extra and the
    // track on flat ground.
    let save = ImportedGroundSave::deserialize(extras.get(IMPORT_FIELD)?).ok()?;
    let ground = save.ground()?;
    extras.remove(IMPORT_FIELD);
    Some(ground)
}

impl Document {
    /// The imported real ground, or None when the land starts from the flat plane.
    #[must_use]
    pub fn imported_ground(&self) -> Option<&ImportedGround> {
        self.imported.as_ref()
    }

    /// Replaces the imported ground; None removes it. A save's unreadable field, kept as
    /// an extra, goes too, so it never comes back on the next save.
    ///
    /// # Errors
    /// [`EditError::BadField`] when it fails [`ImportedGround::check`]; nothing changes then.
    pub fn set_imported_ground(&mut self, ground: Option<ImportedGround>) -> Result<(), EditError> {
        if let Some(g) = &ground {
            g.check().map_err(EditError::BadField)?;
        }
        self.meta.scenario_extras.remove(IMPORT_FIELD);
        self.imported = ground;
        Ok(())
    }

    /// Writes the imported ground into a save when the track has it.
    pub(super) fn write_imported_ground(&self, save: &mut Map<String, Value>) {
        if let Some(ground) = &self.imported {
            save.insert(
                IMPORT_FIELD.to_owned(),
                json!(ImportedGroundSave::from(ground)),
            );
        }
    }
}

#[cfg(test)]
mod tests;
