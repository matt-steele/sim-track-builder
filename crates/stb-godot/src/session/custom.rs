//! Custom meshes in the Decor card (T-275, T-276): loading a file, what the import found,
//! placing the loaded mesh (or another copy of one the track already holds) on the map.
//! The loaded mesh waits in the session, outside the track and its undo history, until
//! it is placed, so a file that is looked at and dropped leaves no trace.

use std::path::Path;

use stb_core::scenery::custom::{CustomMesh, MAX_MESH_FILE_BYTES, loader_for};

use super::{Session, describe_error};

/// What a loaded file holds, for the card to show before the mesh is placed.
#[derive(Debug, Clone, PartialEq)]
pub struct LoadedMesh {
    /// The file's name.
    pub file_name: String,
    /// Triangles in the mesh.
    pub triangles: usize,
    /// Width, height and depth, metres.
    pub size_m: [f64; 3],
    /// Things to look at: units that look wrong, textures not found.
    pub warnings: Vec<String>,
}

/// A mesh the track already holds, for the card's list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetView {
    /// Its id in the track.
    pub id: String,
    /// Its name (the source file's).
    pub name: String,
    /// Triangles in it.
    pub triangles: usize,
}

/// The bytes of the file at `path`, and its name, when it is an ordinary file small enough.
fn read_file(path: &Path, limit: usize) -> Result<(String, Vec<u8>), String> {
    let cannot = |e: std::io::Error| format!("cannot open the file: {e}");
    let meta = std::fs::metadata(path).map_err(cannot)?;
    // Only an ordinary file, checked before reading (a pipe or a device could block).
    if !meta.is_file() {
        return Err("cannot open the file: it is not an ordinary file".to_owned());
    }
    if meta.len() > limit as u64 {
        return Err("the file is too large".to_owned());
    }
    let name = path
        .file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    Ok((name, std::fs::read(path).map_err(cannot)?))
}

/// The texture file `name` kept beside the model in `dir`; only a bare file name is ever
/// read, so a model cannot make the editor read anywhere else.
fn sibling(dir: &Path, name: &str) -> Option<Vec<u8>> {
    let bare = Path::new(name).file_name()?;
    read_file(&dir.join(bare), MAX_MESH_FILE_BYTES)
        .ok()
        .map(|(_, bytes)| bytes)
}

impl Session {
    /// The file extensions the loaders read, lower case without the dot.
    #[must_use]
    pub fn custom_mesh_extensions() -> Vec<&'static str> {
        stb_core::scenery::custom::EXTENSIONS.to_vec()
    }

    /// Loads the mesh file at `path` and holds it, ready to place.
    ///
    /// # Errors
    /// The reason, as text, when the file cannot be read or is not a usable mesh;
    /// whatever was loaded before stays.
    pub fn load_custom_mesh(&mut self, path: &str) -> Result<LoadedMesh, String> {
        let path = Path::new(path);
        let (name, bytes) = read_file(path, MAX_MESH_FILE_BYTES)?;
        let loader = loader_for(&name).map_err(|e| e.to_string())?;
        let dir = path.parent().unwrap_or_else(|| Path::new(""));
        let imported = loader
            .load(&name, &bytes, &|texture| sibling(dir, texture))
            .map_err(|e| e.to_string())?;
        let size = imported.mesh.bounds().map_or([0.0; 3], |b| b.size());
        let summary = LoadedMesh {
            file_name: name,
            triangles: imported.report.triangles,
            size_m: size.map(f64::from),
            warnings: imported.report.warnings,
        };
        self.loaded_mesh = Some(imported.mesh);
        Ok(summary)
    }

    /// Forgets the loaded mesh.
    pub fn drop_loaded_mesh(&mut self) {
        self.loaded_mesh = None;
    }

    /// Whether a mesh is loaded and waiting to be placed.
    #[must_use]
    pub fn has_loaded_mesh(&self) -> bool {
        self.loaded_mesh.is_some()
    }

    /// Places the loaded mesh at map position `at`, keeping it in the track (one undo
    /// step); returns the new item's id. The mesh stays loaded for another copy.
    ///
    /// # Errors
    /// No mesh loaded, too many meshes or items, or a position out of range, as text.
    pub fn place_loaded_mesh(&mut self, at: [f64; 2]) -> Result<String, String> {
        let mesh: CustomMesh = self
            .loaded_mesh
            .clone()
            .ok_or_else(|| "no mesh is loaded".to_owned())?;
        let now = self.now();
        let id = self
            .editor
            .add_custom_mesh(mesh, (at[0], at[1]), now)
            .map_err(describe_error)?;
        // The mesh is in the track now: later copies share it instead of keeping two.
        self.loaded_mesh = None;
        Ok(id)
    }

    /// The meshes the track holds, in the order they were added.
    #[must_use]
    pub fn custom_assets(&self) -> Vec<AssetView> {
        self.editor
            .document()
            .assets()
            .iter()
            .map(|a| AssetView {
                id: a.id.clone(),
                name: a.mesh.name.clone(),
                triangles: a.mesh.triangle_count(),
            })
            .collect()
    }

    /// Places another item drawing the track's mesh `asset` at map position `at`.
    ///
    /// # Errors
    /// An unknown mesh, too many items or a position out of range, as text.
    pub fn add_custom_at(&mut self, asset: &str, at: [f64; 2]) -> Result<String, String> {
        let now = self.now();
        self.editor
            .add_custom_copy(asset, (at[0], at[1]), now)
            .map_err(describe_error)
    }
}

#[cfg(test)]
mod tests;
