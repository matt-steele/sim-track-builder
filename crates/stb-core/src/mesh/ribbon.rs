//! A ribbon is a strip of surface following the centreline between two
//! lateral offsets: the road itself, or a grass band beside it.

use std::fmt;

use crate::kn5::{MAX_MESH_VERTICES, Mesh, Vertex};
use crate::math::Vec3;
use crate::track::{Centreline, Frame};

/// Smallest vertex limit that still holds one quad (two vertices per sample, two samples).
pub const MIN_VERTEX_LIMIT: usize = 4;

/// Describes one ribbon of surface.
pub struct RibbonSpec<'a> {
    /// Lateral range `(low, high)` in metres at a frame, positive towards the
    /// frame's side. `low` must be less than `high`.
    pub lateral_range: &'a dyn Fn(&Frame) -> (f64, f64),
    /// Metres of track along which the texture repeats once (the V direction).
    pub uv_along_tile_m: f64,
    /// Metres across the ribbon over which the texture repeats once (the U direction).
    pub uv_across_tile_m: f64,
    /// Index of the material in the `.kn5` the meshes use.
    pub material: i32,
    /// Most vertices per mesh; at most [`MAX_MESH_VERTICES`].
    pub max_vertices: usize,
}

/// Why a ribbon could not be built.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RibbonError {
    /// The centreline has fewer than 3 samples.
    TooFewSamples,
    /// `max_vertices` is too small to hold one quad, or above the kn5 limit.
    BadVertexLimit,
    /// A UV tile size is zero, negative or not finite.
    BadTileSize,
    /// At some sample the lateral range is empty or not finite.
    BadRange(usize),
}

impl fmt::Display for RibbonError {
    /// A one-line description for logs and the UI.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // One message per case.
        match self {
            Self::TooFewSamples => write!(f, "ribbon needs at least 3 centreline samples"),
            Self::BadVertexLimit => {
                write!(
                    f,
                    "ribbon vertex limit must be {MIN_VERTEX_LIMIT} to {MAX_MESH_VERTICES}"
                )
            }
            Self::BadTileSize => write!(f, "ribbon UV tile sizes must be positive"),
            Self::BadRange(i) => write!(f, "ribbon has an empty lateral range at sample {i}"),
        }
    }
}

impl std::error::Error for RibbonError {}

/// Builds the meshes for a ribbon, one per chunk of the loop.
///
/// Inputs: the closed centreline and the ribbon description. Output: meshes
/// in driving order whose triangles face up (counter-clockwise from above)
/// and which share vertex positions at chunk borders so there are no gaps.
///
/// # Errors
/// [`RibbonError`] for an unusable centreline, limit, tile size or range.
pub fn ribbon_meshes(line: &Centreline, spec: &RibbonSpec) -> Result<Vec<Mesh>, RibbonError> {
    // Check the inputs before building anything.
    validate(line, spec)?;
    // Each chunk of `k` quads needs `2 * (k + 1)` vertices.
    let quads_per_chunk = spec.max_vertices / 2 - 1;
    let mut meshes = Vec::new();
    let mut first = 0;
    // Chunks run to the end of the loop; the final quad wraps back to sample 0.
    while first < line.len() {
        let quads = quads_per_chunk.min(line.len() - first);
        meshes.push(build_chunk(line, spec, first, quads));
        first += quads;
    }
    Ok(meshes)
}

/// Checks the centreline and spec are usable.
fn validate(line: &Centreline, spec: &RibbonSpec) -> Result<(), RibbonError> {
    if line.len() < 3 {
        return Err(RibbonError::TooFewSamples);
    }
    if spec.max_vertices < MIN_VERTEX_LIMIT || spec.max_vertices > MAX_MESH_VERTICES {
        return Err(RibbonError::BadVertexLimit);
    }
    for tile in [spec.uv_along_tile_m, spec.uv_across_tile_m] {
        if !(tile.is_finite() && tile > 0.0) {
            return Err(RibbonError::BadTileSize);
        }
    }
    // Every sample's range must be finite and non-empty.
    for (i, frame) in line.frames().iter().enumerate() {
        let (low, high) = (spec.lateral_range)(frame);
        if !(low.is_finite() && high.is_finite() && low < high) {
            return Err(RibbonError::BadRange(i));
        }
    }
    Ok(())
}

/// Builds the mesh for `quads` quads starting at sample `first`.
fn build_chunk(line: &Centreline, spec: &RibbonSpec, first: usize, quads: usize) -> Mesh {
    // Two vertices (low edge, high edge) per sample, quads + 1 samples.
    let mut vertices = Vec::with_capacity(2 * (quads + 1));
    for i in first..=first + quads {
        let frame = line.wrapped(i);
        // The wrapped last sample continues the lap distance past the start line.
        let lap = if i >= line.len() {
            line.length()
        } else {
            frame.distance
        };
        let (low, high) = (spec.lateral_range)(frame);
        for lateral in [low, high] {
            vertices.push(vertex(frame, lateral, low, lap, spec));
        }
    }
    // Triangles for each quad: (low_i, low_next, high_i) and (low_next, high_next, high_i).
    let mut indices = Vec::with_capacity(quads * 6);
    for q in 0..quads {
        let base = (2 * q) as u16;
        indices.extend([base, base + 2, base + 1, base + 2, base + 3, base + 1]);
    }
    make_mesh(vertices, indices, spec.material)
}

/// One vertex at `lateral` metres from the centre of `frame`.
fn vertex(frame: &Frame, lateral: f64, low: f64, lap: f64, spec: &RibbonSpec) -> Vertex {
    Vertex {
        position: frame.point_at(lateral).to_f32(),
        normal: frame.forward.cross(frame.side).to_f32(),
        uv: [
            ((lateral - low) / spec.uv_across_tile_m) as f32,
            (lap / spec.uv_along_tile_m) as f32,
        ],
        tangent: frame.side.to_f32(),
    }
}

/// Wraps vertices and indices in a visible, non-shadow-casting ground mesh.
fn make_mesh(vertices: Vec<Vertex>, indices: Vec<u16>, material: i32) -> Mesh {
    let (bounds_center, bounds_radius) = bounding_sphere(&vertices);
    Mesh {
        cast_shadows: false,
        visible: true,
        transparent: false,
        vertices,
        indices,
        material,
        layer: 0,
        lod_in: 0.0,
        lod_out: 0.0,
        bounds_center,
        bounds_radius,
        renderable: true,
    }
}

/// A sphere containing every vertex: centred on the bounding box, radius to the farthest vertex.
#[must_use]
pub fn bounding_sphere(vertices: &[Vertex]) -> ([f32; 3], f32) {
    // Find the box, take its centre, then the largest distance from it.
    let mut lo = [f32::MAX; 3];
    let mut hi = [f32::MIN; 3];
    for v in vertices {
        for axis in 0..3 {
            lo[axis] = lo[axis].min(v.position[axis]);
            hi[axis] = hi[axis].max(v.position[axis]);
        }
    }
    if vertices.is_empty() {
        return ([0.0; 3], 0.0);
    }
    let centre = [0, 1, 2].map(|a| f32::midpoint(lo[a], hi[a]));
    let c = Vec3::new(
        f64::from(centre[0]),
        f64::from(centre[1]),
        f64::from(centre[2]),
    );
    let radius = vertices
        .iter()
        .map(|v| {
            (Vec3::new(
                f64::from(v.position[0]),
                f64::from(v.position[1]),
                f64::from(v.position[2]),
            ) - c)
                .length()
        })
        .fold(0.0, f64::max);
    // Round the radius up so the sphere still contains every vertex after the f32 conversion.
    (centre, (radius as f32).next_up())
}

#[cfg(test)]
mod tests;
