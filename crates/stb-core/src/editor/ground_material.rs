//! The track's ground material (T-216): its save field and the edit the editor offers.
//! It changes no layout, so the edit skips the layout and racing line rebuild.

use serde_json::{Map, Value, json};

use super::document::{Document, EditError};
use super::state::Editor;
use crate::export::ExportSpec;
use crate::site_photo::SitePhoto;
use crate::texture::{GroundMaterial, hex_of, parse_hex};

/// Save field holding the ground material's id. The web app keeps it as an unknown field.
pub const GROUND_MATERIAL_FIELD: &str = "groundMaterial";
/// Save field holding the picked ground colour as `rrggbb`.
pub const GROUND_COLOUR_FIELD: &str = "groundColour";
/// Why the site photo is refused when the track has no readable photo.
const NEEDS_PHOTO: &str = "add a background photo first: the site photo ground is made from it";
/// Merge key for changes to the choice, so repeated picks are one undo step.
const GROUND_MATERIAL_KEY: &str = "ground_material";
/// Merge key for changes to the colour, so dragging the picker is one undo step.
const GROUND_COLOUR_KEY: &str = "ground_colour";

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

/// Takes the picked ground colour out of a save's extra fields when it is six hex
/// digits; anything else leaves the field in the extras and the material's own colour.
pub(super) fn take_ground_colour(extras: &mut Map<String, Value>) -> Option<[u8; 3]> {
    // Step 1: a text of six hex digits, else none and the field stays.
    let colour = extras
        .get(GROUND_COLOUR_FIELD)
        .and_then(Value::as_str)
        .and_then(parse_hex)?;
    // Step 2: the field is ours now.
    extras.remove(GROUND_COLOUR_FIELD);
    Some(colour)
}

impl Document {
    /// The ground material of the land and grass areas.
    #[must_use]
    pub fn ground_material(&self) -> GroundMaterial {
        self.ground.material
    }

    /// Replaces the ground material.
    pub fn set_ground_material(&mut self, material: GroundMaterial) {
        self.ground.material = material;
    }

    /// The picked ground colour, or `None` for the material's own.
    #[must_use]
    pub fn ground_colour(&self) -> Option<[u8; 3]> {
        self.ground.colour
    }

    /// Replaces the picked ground colour; `None` goes back to the material's own.
    pub fn set_ground_colour(&mut self, colour: Option<[u8; 3]>) {
        self.ground.colour = colour;
    }

    /// Writes the picked ground colour into a save, only when one is picked.
    pub(super) fn write_ground_colour(&self, save: &mut Map<String, Value>) {
        if let Some(colour) = self.ground.colour {
            save.insert(GROUND_COLOUR_FIELD.to_owned(), json!(hex_of(colour)));
        }
    }

    /// Writes the ground material into a save, unless it is the lawn (so older saves
    /// and untouched tracks stay as they were), with the picked colour when there is one.
    pub(super) fn write_ground_material(&self, save: &mut Map<String, Value>) {
        self.write_ground_colour(save);
        if self.ground.material != GroundMaterial::default() {
            save.insert(
                GROUND_MATERIAL_FIELD.to_owned(),
                json!(self.ground.material.id()),
            );
        }
    }

    /// The background photo as the land's colour (T-218): its pixels and where it lies,
    /// or `None` when the track has no photo or its image cannot be read.
    #[must_use]
    pub fn site_photo(&self) -> Option<SitePhoto> {
        let photo = self.photo()?;
        let pixels = photo.image.as_ref()?.pixels()?;
        Some(SitePhoto::new(pixels, &photo.placement))
    }

    /// `spec` with the track's ground material, for the export's land textures. The
    /// site photo comes with its photo; a track that chose it but has lost the photo
    /// (removed, or unreadable) exports the lawn instead of a bare grain.
    #[must_use]
    pub fn with_ground_material(&self, spec: ExportSpec) -> ExportSpec {
        // Step 1: the photo, only when the material uses it.
        let land_photo = self
            .ground
            .material
            .needs_photo()
            .then(|| self.site_photo())
            .flatten();
        // Step 2: no photo to show means the default material.
        let ground_material = if self.ground.material.needs_photo() && land_photo.is_none() {
            GroundMaterial::default()
        } else {
            self.ground.material
        };
        ExportSpec {
            ground_material,
            ground_colour: self.ground.colour,
            land_photo,
            ..spec
        }
    }
}

impl Editor {
    /// Sets the ground material, as one undo step. The site photo needs a background
    /// photo whose image can be read.
    ///
    /// # Errors
    /// [`EditError::BadField`] for the site photo without a photo; see also
    /// [`Editor::apply_surface`].
    pub fn set_ground_material(
        &mut self,
        material: GroundMaterial,
        now_ms: u64,
    ) -> Result<(), EditError> {
        self.apply_surface(Some(GROUND_MATERIAL_KEY), now_ms, |d, _| {
            if material.needs_photo() && d.site_photo().is_none() {
                return Err(EditError::BadField(NEEDS_PHOTO.to_owned()));
            }
            d.set_ground_material(material);
            Ok(())
        })
    }
}

impl Editor {
    /// Sets the picked ground colour (`None` for the material's own), as one undo step;
    /// repeated picks merge into one.
    ///
    /// # Errors
    /// See [`Editor::apply_surface`].
    pub fn set_ground_colour(
        &mut self,
        colour: Option<[u8; 3]>,
        now_ms: u64,
    ) -> Result<(), EditError> {
        self.apply_surface(Some(GROUND_COLOUR_KEY), now_ms, |d, _| {
            d.set_ground_colour(colour);
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests;
