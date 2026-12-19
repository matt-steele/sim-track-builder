//! The meshes custom decor items draw (T-276): kept in the document, saved inside the
//! track under [`ASSETS_FIELD`] so the file opens on any machine, and shared by every
//! item that uses them. Only meshes some item still uses are written.

use std::sync::Arc;

use serde_json::{Map, Value, json};

use super::document::{Document, EditError};
use super::state::Editor;
use crate::scenery::custom::{ASSET_ID_PREFIX, CustomAsset, CustomMesh, MAX_ASSETS, natural_size};
use crate::scenery::{MAX_STRUCTURES, Structure, StructureKind};

/// Save field holding the custom meshes.
pub const ASSETS_FIELD: &str = "customAssets";

/// Takes the meshes out of a save's extra fields when they all read and check, and are
/// within [`MAX_ASSETS`] with distinct ids. Otherwise the field stays an extra untouched.
pub(super) fn take_assets(extras: &mut Map<String, Value>) -> Vec<CustomAsset> {
    let Some(value) = extras.get(ASSETS_FIELD) else {
        return Vec::new();
    };
    let Ok(list) = serde_json::from_value::<Vec<CustomAsset>>(value.clone()) else {
        return Vec::new();
    };
    let mut ids: Vec<&str> = list.iter().map(|a| a.id.as_str()).collect();
    ids.sort_unstable();
    ids.dedup();
    if list.len() > MAX_ASSETS || ids.len() != list.len() {
        return Vec::new();
    }
    extras.remove(ASSETS_FIELD);
    list
}

impl Document {
    /// The meshes custom items can draw, in the order they were added.
    #[must_use]
    pub fn assets(&self) -> &[CustomAsset] {
        &self.assets
    }

    /// The mesh with id `id`, if there is one.
    #[must_use]
    pub fn asset(&self, id: &str) -> Option<&CustomAsset> {
        self.assets.iter().find(|a| a.id == id)
    }

    /// Writes the meshes some item uses into a save; with none, no field at all.
    pub(super) fn write_assets(&self, save: &mut Map<String, Value>) {
        let used: Vec<&CustomAsset> = self
            .assets
            .iter()
            .filter(|a| {
                self.structures
                    .iter()
                    .any(|s| s.asset.as_deref() == Some(&a.id))
            })
            .collect();
        if !used.is_empty() {
            save.insert(ASSETS_FIELD.to_owned(), json!(used));
        }
    }

    /// After a read: leaves out the custom items whose mesh is not in the file, and
    /// takes the picture off signs whose picture is not (they show their lettering).
    pub(super) fn drop_orphans(&mut self) {
        let known: Vec<String> = self.assets.iter().map(|a| a.id.clone()).collect();
        self.structures.retain(|s| {
            s.kind != StructureKind::Custom || s.asset.as_ref().is_some_and(|a| known.contains(a))
        });
        let pictures: Vec<String> = self.images.iter().map(|i| i.id.clone()).collect();
        for face in self.structures.iter_mut().filter_map(|s| s.face.as_mut()) {
            if face.image.as_ref().is_some_and(|i| !pictures.contains(i)) {
                face.image = None;
            }
        }
    }

    /// A fresh asset id: one past the largest `a<number>` in use.
    fn next_asset_id(&self) -> String {
        let used = self
            .assets
            .iter()
            .filter_map(|a| a.id.strip_prefix(ASSET_ID_PREFIX)?.parse::<u64>().ok());
        format!("{ASSET_ID_PREFIX}{}", used.max().unwrap_or(0) + 1)
    }

    /// Keeps `mesh` as a new asset; returns its id.
    ///
    /// # Errors
    /// [`EditError::BadField`] at the limit on meshes.
    pub fn import_asset(&mut self, mesh: CustomMesh) -> Result<String, EditError> {
        if self.assets.len() >= MAX_ASSETS {
            return Err(EditError::BadField(format!(
                "a track can have at most {MAX_ASSETS} custom meshes"
            )));
        }
        let id = self.next_asset_id();
        self.assets.push(CustomAsset {
            id: id.clone(),
            mesh: Arc::new(mesh),
        });
        Ok(id)
    }

    /// Adds an item drawing asset `asset` at world (`x`, `z`), at the mesh's own size;
    /// returns its id.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown asset, at the structure limit, or for a
    /// position out of range.
    pub fn add_custom(&mut self, asset: &str, x: f64, z: f64) -> Result<String, EditError> {
        let mesh = Arc::clone(
            &self
                .asset(asset)
                .ok_or_else(|| EditError::BadField(format!("there is no mesh {asset}")))?
                .mesh,
        );
        if self.structures.len() >= MAX_STRUCTURES {
            return Err(EditError::BadField(format!(
                "a track can have at most {MAX_STRUCTURES} structures"
            )));
        }
        let mut item = Structure::new(&self.next_structure_id(), StructureKind::Custom, x, z);
        let size = natural_size(&mesh);
        (item.width_m, item.depth_m, item.height_m) = (size.width_m, size.depth_m, size.height_m);
        item.asset = Some(asset.to_owned());
        item.check()
            .map_err(|e| EditError::BadField(e.to_string()))?;
        let id = item.id.clone();
        self.structures.push(item);
        Ok(id)
    }
}

impl Editor {
    /// Keeps `mesh` and places an item drawing it at world (`x`, `z`), as one undo
    /// step; returns the item's id.
    ///
    /// # Errors
    /// See [`Document::import_asset`] and [`Document::add_custom`].
    pub fn add_custom_mesh(
        &mut self,
        mesh: CustomMesh,
        (x, z): (f64, f64),
        now_ms: u64,
    ) -> Result<String, EditError> {
        self.apply_surface(None, now_ms, |d, _| {
            let asset = d.import_asset(mesh)?;
            d.add_custom(&asset, x, z)
        })
    }

    /// Places another item drawing the mesh `asset` already in the track.
    ///
    /// # Errors
    /// See [`Document::add_custom`].
    pub fn add_custom_copy(
        &mut self,
        asset: &str,
        (x, z): (f64, f64),
        now_ms: u64,
    ) -> Result<String, EditError> {
        self.apply_surface(None, now_ms, |d, _| d.add_custom(asset, x, z))
    }
}

#[cfg(test)]
mod tests;
