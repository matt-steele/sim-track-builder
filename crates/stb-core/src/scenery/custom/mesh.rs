//! The loaded mesh: positions, normals, texture coordinates, parts by material, and the
//! images they use, all in the editor's own units.

use serde::{Deserialize, Serialize};

use super::loader::LoadError;

/// Most triangles a custom mesh may have, which bounds memory and export time.
pub const MAX_MESH_TRIANGLES: usize = 200_000;
/// Largest source file the loaders read, bytes.
pub const MAX_MESH_FILE_BYTES: usize = 64 * 1024 * 1024;
/// Most images (textures) one mesh may carry.
pub const MAX_IMAGE_COUNT: usize = 8;
/// Below this longest side, metres, the import warns that the units may be wrong.
pub const MIN_MESH_EXTENT_M: f32 = 0.05;
/// Above this longest side, metres, the import warns that the units may be wrong.
pub const MAX_MESH_EXTENT_M: f32 = 300.0;

/// The box round a mesh's vertices.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounds {
    /// Least x, y and z.
    pub min: [f32; 3],
    /// Greatest x, y and z.
    pub max: [f32; 3],
}

impl Bounds {
    /// Width (x), height (y) and depth (z), metres.
    #[must_use]
    pub fn size(&self) -> [f32; 3] {
        std::array::from_fn(|i| self.max[i] - self.min[i])
    }

    /// The longest of the three sizes.
    #[must_use]
    pub fn longest(&self) -> f32 {
        self.size().into_iter().fold(0.0, f32::max)
    }
}

/// The triangles that share one material: three indices into the mesh's vertices each.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeshPart {
    /// Index into [`CustomMesh::materials`].
    pub material: usize,
    /// Triangle corners, a multiple of three.
    pub indices: Vec<u32>,
}

/// A surface look: a flat colour and perhaps an image over it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CustomMaterial {
    /// The name in the source file.
    pub name: String,
    /// Diffuse colour, red green blue from 0 to 1.
    pub colour: [f32; 3],
    /// Index into [`CustomMesh::images`] of its diffuse image, if it has one.
    pub image: Option<usize>,
}

/// An image the mesh uses, kept as a PNG whatever the source format was.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomImage {
    /// The file name in the source.
    pub name: String,
    /// The PNG file's bytes.
    pub png: Vec<u8>,
}

/// A mesh in metres, right-handed, +Y up.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CustomMesh {
    /// What the person calls it; the source file's name by default.
    pub name: String,
    /// Vertex positions, metres.
    pub positions: Vec<[f32; 3]>,
    /// One unit normal per vertex.
    pub normals: Vec<[f32; 3]>,
    /// One texture coordinate per vertex.
    pub uvs: Vec<[f32; 2]>,
    /// The triangles, one part per material in use.
    pub parts: Vec<MeshPart>,
    /// The materials the parts refer to.
    pub materials: Vec<CustomMaterial>,
    /// The images the materials refer to.
    pub images: Vec<CustomImage>,
}

impl CustomMesh {
    /// How many triangles the parts hold in all.
    #[must_use]
    pub fn triangle_count(&self) -> usize {
        self.parts.iter().map(|p| p.indices.len() / 3).sum()
    }

    /// The box round the vertices, or `None` with no vertex.
    #[must_use]
    pub fn bounds(&self) -> Option<Bounds> {
        let first = *self.positions.first()?;
        let (mut min, mut max) = (first, first);
        for p in &self.positions {
            for axis in 0..3 {
                min[axis] = min[axis].min(p[axis]);
                max[axis] = max[axis].max(p[axis]);
            }
        }
        Some(Bounds { min, max })
    }

    /// Whether the mesh is whole: every array the same length, every index and
    /// reference in range, every number finite, and within the size limits.
    ///
    /// # Errors
    /// [`LoadError::Invalid`] with the first thing wrong, or [`LoadError::Empty`]
    /// when there is nothing to draw.
    pub fn check(&self) -> Result<(), LoadError> {
        let count = self.positions.len();
        if count == 0 || self.parts.iter().all(|p| p.indices.is_empty()) {
            return Err(LoadError::Empty);
        }
        let invalid = |why: &'static str| Err(LoadError::Invalid(why));
        if self.normals.len() != count || self.uvs.len() != count {
            return invalid("normals or texture coordinates do not match the vertices");
        }
        let finite = |v: &[f32]| v.iter().all(|n| n.is_finite());
        if !(self.positions.iter().all(|p| finite(p))
            && self.normals.iter().all(|n| finite(n))
            && self.uvs.iter().all(|t| finite(t)))
        {
            return invalid("a number is not finite");
        }
        if self.triangle_count() > MAX_MESH_TRIANGLES {
            return invalid("too many triangles");
        }
        if self.images.len() > MAX_IMAGE_COUNT {
            return invalid("too many images");
        }
        self.check_references(count)
    }

    /// Whether every part, material and image reference points at something.
    fn check_references(&self, vertices: usize) -> Result<(), LoadError> {
        let bad_part = self.parts.iter().any(|p| {
            p.material >= self.materials.len()
                || p.indices.len() % 3 != 0
                || p.indices.iter().any(|&i| i as usize >= vertices)
        });
        if bad_part {
            return Err(LoadError::Invalid("a triangle refers to nothing"));
        }
        if self
            .materials
            .iter()
            .any(|m| m.image.is_some_and(|i| i >= self.images.len()))
        {
            return Err(LoadError::Invalid("a material refers to a missing image"));
        }
        Ok(())
    }
}

#[cfg(test)]
pub(in crate::scenery::custom) mod tests;
