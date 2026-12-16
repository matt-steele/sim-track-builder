//! A ribbon is a strip of surface following the centreline between two
//! lateral offsets: the road itself, or a grass band beside it.

use std::fmt;

use super::uv::{RibbonUv, UvPoint};
use crate::kn5::{MAX_MESH_VERTICES, Mesh, Vertex};
use crate::math::Vec3;
use crate::track::{Centreline, Frame};

/// Fewest centreline samples a ribbon can follow.
const MIN_SAMPLES: usize = 3;

/// Smallest vertex limit that still holds one quad row: `strips + 1` vertices per sample, two samples.
#[must_use]
pub const fn min_vertex_limit(strips: usize) -> usize {
    2 * (strips + 1)
}

/// Describes one ribbon of surface.
pub struct RibbonSpec<'a> {
    /// Lateral range `(low, high)` in metres at a frame, positive towards the
    /// frame's side. `low` must be less than `high`.
    pub lateral_range: &'a dyn Fn(&Frame) -> (f64, f64),
    /// How the vertices' UVs are laid out; a layout with pieces also decides where
    /// one mesh ends and the next begins (T-165).
    pub uv: &'a dyn RibbonUv,
    /// Strips across the ribbon, at least 1. Camber and banking need several
    /// (the road uses 4), because each strip is flat.
    pub strips: usize,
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
    /// `max_vertices` is too small to hold one quad row, or above the kn5 limit.
    BadVertexLimit,
    /// The strip count is zero.
    BadStrips,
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
                    "ribbon vertex limit must hold two rows and be at most {MAX_MESH_VERTICES}"
                )
            }
            Self::BadStrips => write!(f, "ribbon needs at least 1 strip across"),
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
/// [`RibbonError`] for an unusable centreline, limit or range.
pub fn ribbon_meshes(line: &Centreline, spec: &RibbonSpec) -> Result<Vec<Mesh>, RibbonError> {
    // A loop has one quad per sample: the final quad wraps back to sample 0.
    chunked_meshes(line, spec, line.len())
}

/// Builds the meshes for a ribbon along an open line (the pit lane), from its first
/// sample to its last, without joining the ends.
///
/// # Errors
/// [`RibbonError`] for an unusable centreline, limit or range.
pub fn open_ribbon_meshes(line: &Centreline, spec: &RibbonSpec) -> Result<Vec<Mesh>, RibbonError> {
    // An open line has one quad fewer than it has samples.
    chunked_meshes(line, spec, line.len().saturating_sub(1))
}

/// Builds `total` quads of the ribbon from sample 0, cut into meshes under the vertex limit.
fn chunked_meshes(
    line: &Centreline,
    spec: &RibbonSpec,
    total: usize,
) -> Result<Vec<Mesh>, RibbonError> {
    // Check the inputs before building anything.
    validate(line, spec)?;
    // Each chunk of `k` quads needs `(strips + 1) * (k + 1)` vertices, and a chunk
    // also ends where the UV layout starts a new piece.
    let quads_per_chunk = spec.max_vertices / (spec.strips + 1) - 1;
    let mut meshes = Vec::new();
    let mut first = 0;
    while first < total {
        let piece = spec.uv.piece(along(line, first));
        let same_piece = (first + 1..first + quads_per_chunk.min(total - first))
            .take_while(|&i| spec.uv.piece(along(line, i)) == piece)
            .count();
        let quads = same_piece + 1;
        meshes.push(build_chunk(line, spec, (first, quads), piece));
        first += quads;
    }
    Ok(meshes)
}

/// Metres along `line` at sample `i`; the wrapped sample past the last continues
/// past the length.
fn along(line: &Centreline, i: usize) -> f64 {
    if i >= line.len() {
        line.length()
    } else {
        line.frames()[i].distance
    }
}

/// Checks the centreline and spec are usable.
fn validate(line: &Centreline, spec: &RibbonSpec) -> Result<(), RibbonError> {
    if line.len() < MIN_SAMPLES {
        return Err(RibbonError::TooFewSamples);
    }
    if spec.strips == 0 {
        return Err(RibbonError::BadStrips);
    }
    if spec.max_vertices < min_vertex_limit(spec.strips) || spec.max_vertices > MAX_MESH_VERTICES {
        return Err(RibbonError::BadVertexLimit);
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

/// Builds the mesh for `quads` quads starting at sample `first`, every row laid out
/// as part of UV `piece`.
fn build_chunk(
    line: &Centreline,
    spec: &RibbonSpec,
    (first, quads): (usize, usize),
    piece: usize,
) -> Mesh {
    // One row of `strips + 1` vertices per sample, quads + 1 samples.
    let cols = spec.strips + 1;
    let mut vertices = Vec::with_capacity(cols * (quads + 1));
    for i in first..=first + quads {
        let frame = line.wrapped(i);
        let (low, high) = (spec.lateral_range)(frame);
        for column in 0..cols {
            let lateral = low + (high - low) * column as f64 / spec.strips as f64;
            let point = UvPoint {
                frame,
                lateral,
                low,
                along: along(line, i),
                position: frame.ground_point(lateral),
            };
            vertices.push(vertex(&point, spec.uv.uv(&point, piece)));
        }
    }
    // Two triangles per strip per quad: (a, c, b) and (c, d, b), with a, b on this
    // row (low then high) and c, d on the next.
    let mut indices = Vec::with_capacity(quads * spec.strips * 6);
    for q in 0..quads {
        for strip in 0..spec.strips {
            let a = (q * cols + strip) as u16;
            let (b, c, d) = (a + 1, a + cols as u16, a + cols as u16 + 1);
            indices.extend([a, c, b, c, d, b]);
        }
    }
    make_mesh(vertices, indices, spec.material)
}

/// The vertex at `point`, with UV `uv`.
fn vertex(point: &UvPoint, uv: [f32; 2]) -> Vertex {
    Vertex {
        position: point.position.to_f32(),
        normal: point.frame.normal_at(point.lateral).to_f32(),
        uv,
        tangent: point.frame.across().normalized().to_f32(),
    }
}

/// Wraps vertices and indices in a visible, non-shadow-casting ground mesh.
/// Shared with the terrain tiles, so all ground meshes carry the same flags.
pub(crate) fn make_mesh(vertices: Vec<Vertex>, indices: Vec<u16>, material: i32) -> Mesh {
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
