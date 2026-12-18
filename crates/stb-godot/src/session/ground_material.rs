//! The track's ground material as the UI sees and edits it (T-216): its id, the choices
//! a picker lists, and the edit, so the UI never repeats the core's ids or labels (NFR-18).

use stb_core::texture::{GroundLook, GroundMaterial, hex_of, parse_hex};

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

    /// The track's ground as one key for the preview: the material's id, then `#rrggbb`
    /// when a colour is picked. Any change to either changes the key.
    #[must_use]
    pub fn ground_look_key(&self) -> String {
        let doc = self.editor.document();
        GroundLook::new(doc.ground_material(), doc.ground_colour()).key()
    }

    /// The colour the picker shows, as `rrggbb`: the picked one, or the material's own.
    #[must_use]
    pub fn ground_colour_shown(&self) -> String {
        let doc = self.editor.document();
        hex_of(
            doc.ground_colour()
                .unwrap_or_else(|| doc.ground_material().average_colour()),
        )
    }

    /// Whether a colour is picked (rather than the material's own).
    #[must_use]
    pub fn ground_colour_is_picked(&self) -> bool {
        self.editor.document().ground_colour().is_some()
    }

    /// Picks the ground colour from `rrggbb` text, as one undo step; empty text goes back
    /// to the material's own colour.
    ///
    /// # Errors
    /// Text that is neither empty nor six hex digits; nothing changes then.
    pub fn set_ground_colour_hex(&mut self, hex: &str) -> Result<(), String> {
        // Step 1: empty clears, else six hex digits.
        let colour = if hex.is_empty() {
            None
        } else {
            Some(parse_hex(hex).ok_or_else(|| format!("`{hex}` is not a colour (rrggbb)"))?)
        };
        // Step 2: the edit is one undo step and rebuilds no layout.
        let now = self.now();
        self.editor
            .set_ground_colour(colour, now)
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
