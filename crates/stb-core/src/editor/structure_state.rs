//! The editor's structure edits (T-047): each one an undo step, with a drag of one
//! structure (moving it, or one of its numbers) merged into a single step. Structures
//! never change the layout, so like terrain edits they skip the layout and racing line
//! rebuild, which keeps live dragging cheap.

use super::document::EditError;
use super::state::Editor;
use super::structures::StructureField;
use crate::scenery::{SignFace, StructureKind};

/// Merge key prefix for moves of one structure.
const MOVE_KEY: &str = "structure-move";
/// Merge key prefix for changes to one number of one structure.
const FIELD_KEY: &str = "structure-field";
/// Merge key prefix for edits to one sign's face.
const FACE_KEY: &str = "structure-face";

impl Editor {
    /// Adds a structure of `kind` at world (`x`, `z`); returns its id.
    ///
    /// # Errors
    /// See [`super::Document::add_structure`].
    pub fn add_structure(
        &mut self,
        kind: StructureKind,
        (x, z): (f64, f64),
        now_ms: u64,
    ) -> Result<String, EditError> {
        self.apply_surface(None, now_ms, |d, _| d.add_structure(kind, x, z))
    }

    /// Moves structure `id` to world (`x`, `z`). One drag is one undo step.
    ///
    /// # Errors
    /// See [`super::Document::move_structure`].
    pub fn move_structure(
        &mut self,
        id: &str,
        (x, z): (f64, f64),
        now_ms: u64,
    ) -> Result<(), EditError> {
        let key = format!("{MOVE_KEY}:{id}");
        self.apply_surface(Some(&key), now_ms, |d, _| d.move_structure(id, x, z))
    }

    /// Sets `field` of structure `id`. One drag is one undo step.
    ///
    /// # Errors
    /// See [`super::Document::set_structure_field`].
    pub fn set_structure_field(
        &mut self,
        id: &str,
        field: StructureField,
        value: f64,
        now_ms: u64,
    ) -> Result<(), EditError> {
        let key = format!("{FIELD_KEY}:{id}:{}", field.name());
        self.apply_surface(Some(&key), now_ms, |d, _| {
            d.set_structure_field(id, field, value)
        })
    }

    /// Changes what structure `id` stands in for.
    ///
    /// # Errors
    /// See [`super::Document::set_structure_kind`].
    pub fn set_structure_kind(
        &mut self,
        id: &str,
        kind: StructureKind,
        now_ms: u64,
    ) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, _| d.set_structure_kind(id, kind))
    }

    /// Sets what sign `id` says and its colours. Typing is merged into one undo step.
    ///
    /// # Errors
    /// See [`super::Document::set_structure_face`].
    pub fn set_structure_face(
        &mut self,
        id: &str,
        face: SignFace,
        now_ms: u64,
    ) -> Result<(), EditError> {
        let key = format!("{FACE_KEY}:{id}");
        self.apply_surface(Some(&key), now_ms, |d, _| d.set_structure_face(id, face))
    }

    /// Locks or unlocks item `id` against Auto-place.
    ///
    /// # Errors
    /// See [`super::Document::set_structure_locked`].
    pub fn set_structure_locked(
        &mut self,
        id: &str,
        locked: bool,
        now_ms: u64,
    ) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, _| d.set_structure_locked(id, locked))
    }

    /// Sets whether cars collide with structure `id`.
    ///
    /// # Errors
    /// See [`super::Document::set_structure_collides`].
    pub fn set_structure_collides(
        &mut self,
        id: &str,
        collides: bool,
        now_ms: u64,
    ) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, _| d.set_structure_collides(id, collides))
    }

    /// Sets whether structure `id` stands on the road surface instead of the ground.
    ///
    /// # Errors
    /// See [`super::Document::set_structure_on_road`].
    pub fn set_structure_on_road(
        &mut self,
        id: &str,
        on_road: bool,
        now_ms: u64,
    ) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, _| d.set_structure_on_road(id, on_road))
    }

    /// Removes structure `id`.
    ///
    /// # Errors
    /// See [`super::Document::remove_structure`].
    pub fn remove_structure(&mut self, id: &str, now_ms: u64) -> Result<(), EditError> {
        self.apply_surface(None, now_ms, |d, _| d.remove_structure(id))
    }
}

#[cfg(test)]
mod tests;
