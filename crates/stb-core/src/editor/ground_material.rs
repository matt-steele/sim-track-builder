//! The track's ground material (T-216): its save field and the edit the editor offers.
//! It changes no layout, so the edit skips the layout and racing line rebuild.

use serde_json::{Map, Value, json};

use super::document::Document;
use super::state::Editor;
use crate::export::ExportSpec;
use crate::texture::GroundMaterial;

/// Save field holding the ground material's id. The web app keeps it as an unknown field.
pub const GROUND_MATERIAL_FIELD: &str = "groundMaterial";
/// Merge key for changes to the choice, so repeated picks are one undo step.
const GROUND_MATERIAL_KEY: &str = "ground_material";

/// Takes the ground material out of a save's extra fields when it names a known
/// material; otherwise the lawn, with the field left in the extras so saving writes it
/// back as read.
pub(super) fn take_ground_material(extras: &mut Map<String, Value>) -> GroundMaterial {
    // Step 1: a text id that names a material, else the default and the field stays.
    let found = extras
        .get(GROUND_MATERIAL_FIELD)
        .and_then(Value::as_str)
        .and_then(GroundMaterial::from_id);
    let Some(material) = found else {
        return GroundMaterial::default();
    };
    // Step 2: the field is ours now, so it leaves the extras.
    extras.remove(GROUND_MATERIAL_FIELD);
    material
}

impl Document {
    /// The ground material of the land and grass areas.
    #[must_use]
    pub fn ground_material(&self) -> GroundMaterial {
        self.ground_material
    }

    /// Replaces the ground material.
    pub fn set_ground_material(&mut self, material: GroundMaterial) {
        self.ground_material = material;
    }

    /// Writes the ground material into a save, unless it is the lawn (so older saves
    /// and untouched tracks stay as they were).
    pub(super) fn write_ground_material(&self, save: &mut Map<String, Value>) {
        if self.ground_material != GroundMaterial::default() {
            save.insert(
                GROUND_MATERIAL_FIELD.to_owned(),
                json!(self.ground_material.id()),
            );
        }
    }

    /// `spec` with the track's ground material, for the export's land textures.
    #[must_use]
    pub fn with_ground_material(&self, spec: ExportSpec) -> ExportSpec {
        ExportSpec {
            ground_material: self.ground_material,
            ..spec
        }
    }
}

impl Editor {
    /// Sets the ground material, as one undo step.
    ///
    /// # Errors
    /// See [`Editor::apply_surface`].
    pub fn set_ground_material(
        &mut self,
        material: GroundMaterial,
        now_ms: u64,
    ) -> Result<(), super::document::EditError> {
        self.apply_surface(Some(GROUND_MATERIAL_KEY), now_ms, |d, _| {
            d.set_ground_material(material);
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests;
