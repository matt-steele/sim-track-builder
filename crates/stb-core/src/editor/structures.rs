//! Simple placed structures in the document (T-047): their save field and the edits
//! the editor offers (add, move, turn, resize, change kind, remove). Structures are
//! world positions, so removing elements or reversing the track leaves them alone.
//! Every edit checks its arguments first, so a refused edit changes nothing.

use serde_json::{Map, Value, json};

use super::document::{Document, EditError};
use super::state::Editor;
use crate::export::ExportSpec;
use crate::scenery::{
    DecorOrigin, MAX_STRUCTURE_FOOTPRINT_M, MAX_STRUCTURE_HEIGHT_M, MAX_STRUCTURES,
    MIN_STRUCTURE_SIZE_M, STRUCTURE_ID_PREFIX, SignFace, Structure, StructureKind,
};

/// Save field holding the decor items (structures, signs, marshal furniture, lights).
/// The web app keeps it as an unknown field.
pub const DECOR_FIELD: &str = "decor";
/// The field older saves held the structures in; read when there is no [`DECOR_FIELD`], and
/// never written, so saving an old track migrates it (T-267).
pub const LEGACY_STRUCTURES_FIELD: &str = "structures";
/// Degrees in a full turn, which rotations wrap at.
const FULL_TURN_DEG: f64 = 360.0;

/// A structure's number the inspector sets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StructureField {
    /// Turn of the front, degrees clockwise on the map.
    Rotation,
    /// Length along the front, metres.
    Width,
    /// Depth front to back, metres.
    Depth,
    /// Height, metres.
    Height,
}

impl StructureField {
    /// Every field, in the order the inspector shows them.
    pub const ALL: [Self; 4] = [Self::Rotation, Self::Width, Self::Depth, Self::Height];

    /// The name the editor passes around (the structure's save field).
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Rotation => "rotationDeg",
            Self::Width => "widthM",
            Self::Depth => "depthM",
            Self::Height => "heightM",
        }
    }

    /// The field named `name`, if any.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|f| f.name() == name)
    }

    /// The least and most the field may be, for the inspector's controls (NFR-18);
    /// [`Structure::check`] holds a structure to the same limits.
    #[must_use]
    pub fn range(self) -> (f64, f64) {
        match self {
            Self::Rotation => (0.0, FULL_TURN_DEG),
            Self::Width | Self::Depth => (MIN_STRUCTURE_SIZE_M, MAX_STRUCTURE_FOOTPRINT_M),
            Self::Height => (MIN_STRUCTURE_SIZE_M, MAX_STRUCTURE_HEIGHT_M),
        }
    }

    /// The field's value on `s`.
    #[must_use]
    pub fn get(self, s: &Structure) -> f64 {
        match self {
            Self::Rotation => s.rotation_deg,
            Self::Width => s.width_m,
            Self::Depth => s.depth_m,
            Self::Height => s.height_m,
        }
    }

    /// Sets the field's value on `s`; a rotation wraps into one turn.
    pub fn set(self, s: &mut Structure, value: f64) {
        match self {
            Self::Rotation => s.rotation_deg = value.rem_euclid(FULL_TURN_DEG),
            Self::Width => s.width_m = value,
            Self::Depth => s.depth_m = value,
            Self::Height => s.height_m = value,
        }
    }
}

/// Takes the structures out of a save's extra fields when they read, check and have
/// distinct ids. Otherwise the field stays in the extras untouched, so saving writes
/// it back as read.
pub(super) fn take_structures(extras: &mut Map<String, Value>) -> Vec<Structure> {
    // Read the field (the current one, else the one older saves used); any problem
    // leaves it as an extra.
    let Some(field) = [DECOR_FIELD, LEGACY_STRUCTURES_FIELD]
        .into_iter()
        .find(|f| extras.contains_key(*f))
    else {
        return Vec::new();
    };
    let value = &extras[field];
    let Ok(list) = serde_json::from_value::<Vec<Structure>>(value.clone()) else {
        return Vec::new();
    };
    let mut ids: Vec<&str> = list.iter().map(|s| s.id.as_str()).collect();
    ids.sort_unstable();
    ids.dedup();
    if list.len() > MAX_STRUCTURES
        || ids.len() != list.len()
        || list.iter().any(|s| s.check().is_err())
    {
        return Vec::new();
    }
    extras.remove(field);
    list
}

/// The error for an id that names no structure.
fn no_structure(id: &str) -> EditError {
    EditError::BadField(format!("there is no structure {id}"))
}

impl Document {
    /// The structures, in the order they were added.
    #[must_use]
    pub fn structures(&self) -> &[Structure] {
        &self.structures
    }

    /// Writes the structures into a save, when there are any.
    pub(super) fn write_structures(&self, save: &mut Map<String, Value>) {
        // Leave the field out entirely when there are none, as for the terrain points.
        if !self.structures.is_empty() {
            save.insert(DECOR_FIELD.to_owned(), json!(self.structures));
        }
    }

    /// A fresh structure id: one past the largest `s<number>` in use.
    pub(super) fn next_structure_id(&self) -> String {
        let used = self
            .structures
            .iter()
            .filter_map(|s| s.id.strip_prefix(STRUCTURE_ID_PREFIX)?.parse::<u64>().ok());
        format!("{STRUCTURE_ID_PREFIX}{}", used.max().unwrap_or(0) + 1)
    }

    /// Adds a structure of `kind` with its default size at world (`x`, `z`); returns its id.
    ///
    /// # Errors
    /// [`EditError::BadField`] at the structure limit or for a position out of range.
    pub fn add_structure(
        &mut self,
        kind: StructureKind,
        x: f64,
        z: f64,
    ) -> Result<String, EditError> {
        if self.structures.len() >= MAX_STRUCTURES {
            return Err(EditError::BadField(format!(
                "a track can have at most {MAX_STRUCTURES} structures"
            )));
        }
        let structure = Structure::new(&self.next_structure_id(), kind, x, z);
        structure
            .check()
            .map_err(|e| EditError::BadField(e.to_string()))?;
        let id = structure.id.clone();
        self.structures.push(structure);
        Ok(id)
    }

    /// Runs `change` on a copy of structure `id` and keeps it if it still checks.
    pub(super) fn edit_structure(
        &mut self,
        id: &str,
        change: impl FnOnce(&mut Structure),
    ) -> Result<(), EditError> {
        self.edit_structure_as(id, true, change)
    }

    /// As [`Self::edit_structure`]; `by_hand` says whether the edit makes the item the
    /// person's (locking it does not, so Auto-place still knows where it came from).
    fn edit_structure_as(
        &mut self,
        id: &str,
        by_hand: bool,
        change: impl FnOnce(&mut Structure),
    ) -> Result<(), EditError> {
        let at = self
            .structures
            .iter()
            .position(|s| s.id == id)
            .ok_or_else(|| no_structure(id))?;
        let mut edited = self.structures[at].clone();
        change(&mut edited);
        // Any edit by hand takes the item out of Auto-place's hands.
        if by_hand {
            edited.origin = DecorOrigin::Hand;
        }
        edited
            .check()
            .map_err(|e| EditError::BadField(e.to_string()))?;
        self.structures[at] = edited;
        Ok(())
    }

    /// Moves structure `id`'s centre to world (`x`, `z`).
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id or a position out of range.
    pub fn move_structure(&mut self, id: &str, x: f64, z: f64) -> Result<(), EditError> {
        self.edit_structure(id, |s| (s.x, s.z) = (x, z))
    }

    /// Sets `field` of structure `id` to `value`.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id or a value out of range.
    pub fn set_structure_field(
        &mut self,
        id: &str,
        field: StructureField,
        value: f64,
    ) -> Result<(), EditError> {
        self.edit_structure(id, |s| field.set(s, value))
    }

    /// Changes what structure `id` stands in for, keeping its place and size.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id.
    pub fn set_structure_kind(&mut self, id: &str, kind: StructureKind) -> Result<(), EditError> {
        self.edit_structure(id, |s| {
            s.kind = kind;
            // Only a custom item names a mesh.
            if kind != StructureKind::Custom {
                s.asset = None;
            }
            // A library model only suits its own kind.
            if s.model
                .as_deref()
                .and_then(crate::scenery::library::model)
                .is_some_and(|m| m.kind != kind)
            {
                s.model = None;
            }
            // The face follows the kind: a sign keeps its words, others have none.
            s.face = match (kind.has_face(), s.face.take()) {
                (true, Some(face)) => Some(face),
                (true, None) => SignFace::default_for(kind),
                (false, _) => None,
            };
        })
    }

    /// Sets what sign `id` says and its colours.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id, an item that is not a sign, or a face
    /// that cannot be drawn.
    pub fn set_structure_face(&mut self, id: &str, face: SignFace) -> Result<(), EditError> {
        // A picture the track does not hold cannot be shown.
        if face.image.as_ref().is_some_and(|i| self.image(i).is_none()) {
            return Err(EditError::BadField(
                "the sign's picture is not in the track".into(),
            ));
        }
        self.edit_structure(id, |s| s.face = Some(face))
    }

    /// Locks or unlocks item `id`, which Auto-place never replaces while locked.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id.
    pub fn set_structure_locked(&mut self, id: &str, locked: bool) -> Result<(), EditError> {
        self.edit_structure_as(id, false, |s| s.locked = locked)
    }

    /// Sets whether cars collide with structure `id`.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id.
    pub fn set_structure_collides(&mut self, id: &str, collides: bool) -> Result<(), EditError> {
        self.edit_structure(id, |s| s.collides = collides)
    }

    /// Sets whether structure `id` stands on the road surface (a bridge deck, the pit
    /// road) rather than on the lowest ground (T-253).
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id.
    pub fn set_structure_on_road(&mut self, id: &str, on_road: bool) -> Result<(), EditError> {
        self.edit_structure(id, |s| s.on_road = on_road)
    }

    /// Removes structure `id`.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id.
    pub fn remove_structure(&mut self, id: &str) -> Result<(), EditError> {
        let before = self.structures.len();
        self.structures.retain(|s| s.id != id);
        if self.structures.len() == before {
            return Err(no_structure(id));
        }
        Ok(())
    }
}

impl Editor {
    /// `spec` with the placed structures, to stand on the ground the scene builds.
    pub(super) fn with_structures(&self, mut spec: ExportSpec) -> ExportSpec {
        spec.scene.structures = self.document().structures().to_vec();
        spec.scene.assets = self.document().assets().to_vec();
        spec.scene.images = self.document().images().to_vec();
        spec
    }
}

#[cfg(test)]
mod tests;
