//! A mesh as it is saved: the big arrays as base64 of their little-endian bytes, which is
//! a fraction of the size of the same numbers as JSON text and reads back exactly.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::{Deserialize, Serialize};

use super::loader::LoadError;
use super::mesh::{CustomImage, CustomMaterial, CustomMesh, MeshPart};

/// Bytes in one saved number (an `f32` or a `u32`).
const WORD: usize = 4;

/// A [`MeshPart`] as saved.
#[derive(Serialize, Deserialize)]
struct PackedPart {
    /// Index of its material.
    material: usize,
    /// Its indices, packed.
    indices: String,
}

/// A [`CustomImage`] as saved.
#[derive(Serialize, Deserialize)]
struct PackedImage {
    /// The source file name.
    name: String,
    /// The PNG file, base64.
    png: String,
}

/// A [`CustomMesh`] as saved.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct PackedMesh {
    /// Its name.
    name: String,
    /// Positions, packed.
    positions: String,
    /// Normals, packed.
    normals: String,
    /// Texture coordinates, packed.
    uvs: String,
    /// The triangles by material.
    parts: Vec<PackedPart>,
    /// The materials, as they are (they are small).
    materials: Vec<CustomMaterial>,
    /// The images.
    images: Vec<PackedImage>,
}

/// `values` as base64 of their little-endian bytes.
fn pack_words(values: impl Iterator<Item = u32>) -> String {
    let bytes: Vec<u8> = values.flat_map(u32::to_le_bytes).collect();
    STANDARD.encode(bytes)
}

/// The numbers `text` holds, or the words for why it is not whole.
fn unpack_words(text: &str) -> Result<Vec<u32>, LoadError> {
    let bytes = STANDARD
        .decode(text)
        .map_err(|_| LoadError::Invalid("saved data is not base64"))?;
    if bytes.len() % WORD != 0 {
        return Err(LoadError::Invalid("saved data is cut short"));
    }
    Ok(bytes
        .chunks_exact(WORD)
        .map(|w| u32::from_le_bytes([w[0], w[1], w[2], w[3]]))
        .collect())
}

/// `values` read back as groups of `N` floats.
fn unpack_floats<const N: usize>(text: &str) -> Result<Vec<[f32; N]>, LoadError> {
    let words = unpack_words(text)?;
    if words.len() % N != 0 {
        return Err(LoadError::Invalid("saved data is cut short"));
    }
    Ok(words
        .chunks_exact(N)
        .map(|c| std::array::from_fn(|i| f32::from_bits(c[i])))
        .collect())
}

impl From<&CustomMesh> for PackedMesh {
    /// Packs the arrays.
    fn from(m: &CustomMesh) -> Self {
        let floats = |v: &mut dyn Iterator<Item = f32>| pack_words(v.map(f32::to_bits));
        Self {
            name: m.name.clone(),
            positions: floats(&mut m.positions.iter().flatten().copied()),
            normals: floats(&mut m.normals.iter().flatten().copied()),
            uvs: floats(&mut m.uvs.iter().flatten().copied()),
            parts: m
                .parts
                .iter()
                .map(|p| PackedPart {
                    material: p.material,
                    indices: pack_words(p.indices.iter().copied()),
                })
                .collect(),
            materials: m.materials.clone(),
            images: m
                .images
                .iter()
                .map(|i| PackedImage {
                    name: i.name.clone(),
                    png: STANDARD.encode(&i.png),
                })
                .collect(),
        }
    }
}

impl TryFrom<PackedMesh> for CustomMesh {
    type Error = LoadError;

    /// Unpacks and checks the mesh, so nothing unchecked comes out of a save file.
    fn try_from(p: PackedMesh) -> Result<Self, LoadError> {
        let images = p
            .images
            .into_iter()
            .map(|i| {
                let png = STANDARD
                    .decode(&i.png)
                    .map_err(|_| LoadError::Invalid("saved image is not base64"))?;
                Ok(CustomImage { name: i.name, png })
            })
            .collect::<Result<Vec<_>, LoadError>>()?;
        let parts = p
            .parts
            .iter()
            .map(|part| {
                Ok(MeshPart {
                    material: part.material,
                    indices: unpack_words(&part.indices)?,
                })
            })
            .collect::<Result<Vec<_>, LoadError>>()?;
        let mesh = Self {
            name: p.name,
            positions: unpack_floats(&p.positions)?,
            normals: unpack_floats(&p.normals)?,
            uvs: unpack_floats(&p.uvs)?,
            parts,
            materials: p.materials,
            images,
        };
        mesh.check()?;
        Ok(mesh)
    }
}

#[cfg(test)]
mod tests;
