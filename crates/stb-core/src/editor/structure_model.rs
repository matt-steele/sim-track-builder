//! Picking a library model for a structure (T-252): the model must suit the structure's
//! kind, and picking one snaps the structure to the surface the model stands on.

use super::document::{Document, EditError};
use super::state::Editor;
use crate::scenery::library::{self, Snap};

impl Document {
    /// Sets the library model of structure `id`, or with `None` goes back to the kind's
    /// plain boxes. Picking a model also sets the surface it snaps to (the road for a
    /// model made to stand on it, otherwise the ground).
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown structure, an unknown model, or one made
    /// for another kind.
    pub fn set_structure_model(&mut self, id: &str, model: Option<&str>) -> Result<(), EditError> {
        // Step 1: the model's catalogue row, if one was named.
        let row = match model {
            Some(m) => Some(library::model(m).ok_or_else(|| {
                EditError::BadField(format!("there is no library model called {m}"))
            })?),
            None => None,
        };
        // Step 2: store it and snap to its surface (the check refuses a wrong kind).
        self.edit_structure(id, |s| {
            s.model = row.map(|m| m.id.to_owned());
            if let Some(m) = row {
                s.on_road = m.snap == Snap::Road;
            }
        })
    }
}

impl Editor {
    /// Sets structure `id`'s library model as one undo step.
    ///
    /// # Errors
    /// See [`Document::set_structure_model`].
    pub fn set_structure_model(
        &mut self,
        id: &str,
        model: Option<&str>,
        now_ms: u64,
    ) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, _| d.set_structure_model(id, model))
    }
}

#[cfg(test)]
mod tests;
