//! Checks shared by the `.kn5` reader and writer, so neither handles a mesh AC could not draw.

use super::MAX_MESH_VERTICES;
use super::binary::Kn5Error;
use super::model::Mesh;

/// Checks a mesh is drawable: under the vertex limit, a whole number of
/// triangles, every index pointing at a vertex, and a material that exists.
///
/// `name` is used in the error; `materials` is how many materials the file has.
///
/// # Errors
/// The matching [`Kn5Error`] for the first problem found.
pub(super) fn validate_mesh(name: &str, m: &Mesh, materials: usize) -> Result<(), Kn5Error> {
    if m.vertices.len() > MAX_MESH_VERTICES {
        return Err(Kn5Error::TooManyVertices(name.to_owned()));
    }
    if !m.indices.len().is_multiple_of(3) {
        return Err(Kn5Error::NotTriangles(name.to_owned()));
    }
    if usize::try_from(m.material).map_or(true, |index| index >= materials) {
        return Err(Kn5Error::BadMaterial(name.to_owned()));
    }
    if m.indices
        .iter()
        .any(|&i| usize::from(i) >= m.vertices.len())
    {
        return Err(Kn5Error::IndexOutOfRange(name.to_owned()));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
