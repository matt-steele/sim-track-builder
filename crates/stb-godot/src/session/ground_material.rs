//! The track's ground material as the UI sees and edits it (T-216): its id, the choices
//! a picker lists, and the edit, so the UI never repeats the core's ids or labels (NFR-18).

use stb_core::texture::GroundMaterial;

use super::{Session, describe_error};

impl Session {
    /// The id of the track's ground material.
    #[must_use]
    pub fn ground_material_id(&self) -> &'static str {
        self.editor.document().ground_material().id()
    }

    /// Sets the ground material by id, as one undo step.
    ///
    /// # Errors
    /// An unknown id, as text; nothing changes then.
    pub fn set_ground_material_id(&mut self, id: &str) -> Result<(), String> {
        // Step 1: only a known material is accepted.
        let material =
            GroundMaterial::from_id(id).ok_or_else(|| format!("there is no ground `{id}`"))?;
        // Step 2: the edit is one undo step and rebuilds no layout.
        let now = self.now();
        self.editor
            .set_ground_material(material, now)
            .map_err(describe_error)
    }

    /// The materials a picker lists, as `(id, label, needs_photo)` in picker order; the
    /// last says the material is made from the track's background photo.
    #[must_use]
    pub fn ground_material_options() -> Vec<(&'static str, &'static str, bool)> {
        GroundMaterial::ALL
            .iter()
            .map(|m| (m.id(), m.label(), m.needs_photo()))
            .collect()
    }
}

#[cfg(test)]
mod tests;
