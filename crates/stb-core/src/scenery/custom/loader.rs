//! The interface a mesh file format implements, and what an import tells the editor.

use std::fmt;

use super::fbx::FbxLoader;
use super::mesh::CustomMesh;

/// Finds a file next to the one being loaded, by name: a texture the model refers to
/// but does not carry. Gives its bytes, or `None` if there is no such file.
pub type SiblingFiles<'a> = &'a dyn Fn(&str) -> Option<Vec<u8>>;

/// Why a file could not be loaded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadError {
    /// No loader reads this file name's extension; holds the extension.
    UnsupportedFormat(String),
    /// The file is over [`super::MAX_MESH_FILE_BYTES`].
    TooLarge,
    /// The file could not be read as its format; holds the reader's words.
    Unreadable(String),
    /// The file has no triangles.
    Empty,
    /// The mesh read is not usable; holds the reason.
    Invalid(&'static str),
}

impl fmt::Display for LoadError {
    /// The words the editor shows.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedFormat(ext) => write!(f, "files of type .{ext} cannot be loaded"),
            Self::TooLarge => f.write_str("the file is too large"),
            Self::Unreadable(why) => write!(f, "the file cannot be read: {why}"),
            Self::Empty => f.write_str("the file has no triangles"),
            Self::Invalid(why) => write!(f, "the mesh is not usable: {why}"),
        }
    }
}

impl std::error::Error for LoadError {}

/// What the import found, for the editor to show before the mesh is placed.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ImportReport {
    /// Metres per unit in the source file (0.01 for a file in centimetres).
    pub source_unit_m: f64,
    /// Triangles in the mesh.
    pub triangles: usize,
    /// Things the person should look at: units that look wrong, textures not found.
    pub warnings: Vec<String>,
}

/// A loaded mesh and what the import found.
#[derive(Debug, Clone, PartialEq)]
pub struct Imported {
    /// The mesh, in the editor's units.
    pub mesh: CustomMesh,
    /// What the import found.
    pub report: ImportReport,
}

/// A mesh file format. Every loader returns the same units and axes, so everything
/// after the import is the same whichever format a mesh came from.
pub trait MeshLoader: Sync {
    /// The file extensions it reads, lower case and without the dot.
    fn extensions(&self) -> &'static [&'static str];

    /// Reads `bytes`, the contents of the file called `name`, into a checked mesh in
    /// metres, right-handed, +Y up. `siblings` finds textures kept in separate files.
    ///
    /// # Errors
    /// [`LoadError`] when the bytes are not a usable mesh of this format.
    fn load(
        &self,
        name: &str,
        bytes: &[u8],
        siblings: SiblingFiles<'_>,
    ) -> Result<Imported, LoadError>;
}

/// Every loader there is, in the order they are tried.
static LOADERS: [&dyn MeshLoader; 1] = [&FbxLoader];

/// The extensions every loader reads, lower case and without the dot, for a file chooser.
pub const EXTENSIONS: [&str; 1] = ["fbx"];

/// The loader for a file called `file_name`, chosen by its extension, ignoring case.
///
/// # Errors
/// [`LoadError::UnsupportedFormat`] when no loader reads that extension.
pub fn loader_for(file_name: &str) -> Result<&'static dyn MeshLoader, LoadError> {
    let ext = file_name
        .rsplit_once('.')
        .map_or("", |(_, ext)| ext)
        .to_ascii_lowercase();
    LOADERS
        .iter()
        .find(|l| l.extensions().contains(&ext.as_str()))
        .copied()
        .ok_or(LoadError::UnsupportedFormat(ext))
}

#[cfg(test)]
mod tests;
