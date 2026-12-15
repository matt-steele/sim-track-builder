//! Mesh data in the shape Godot's `ArrayMesh` takes: flat position, normal and
//! UV lists plus triangle indices in Godot's winding (clockwise front faces,
//! the reverse of the up-facing winding the kn5 meshes use).

use stb_core::kerb::KerbBands;
use stb_core::kn5::{MAX_MESH_VERTICES, Mesh};
use stb_core::math::UP;
use stb_core::scene::{kerb_meshes, road_range, road_strips};
use stb_core::track::{Centreline, Frame};

/// How far the road strip is drawn above its true height, metres. Zero: the
/// terrain already sits under the road (`ConformSpec::sink_m`).
pub const ROAD_LIFT_M: f64 = 0.0;
/// Metres along the road per texture repeat, for the strip's V coordinate.
const ROAD_UV_ALONG_M: f64 = 10.0;
/// Material index the preview's kerb meshes carry; the preview draws them all with
/// one kerb material, so the index only has to be the same on every mesh.
const KERB_MATERIAL: i32 = 0;
/// How far past an open road's last frame its lap is taken to end, metres. The lap
/// type wants every frame's distance below its length, and an open road ends on a
/// frame; the length only numbers stripes past the start line, which an open road
/// never has, so any small positive slack draws the same kerbs.
const OPEN_END_SLACK_M: f64 = 1.0;

/// One mesh surface's arrays, ready to hand to Godot.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MeshArrays {
    /// Vertex positions, world metres.
    pub positions: Vec<[f32; 3]>,
    /// Unit vertex normals.
    pub normals: Vec<[f32; 3]>,
    /// Texture coordinates.
    pub uvs: Vec<[f32; 2]>,
    /// Triangle list, three indices per triangle, clockwise seen from the front.
    pub indices: Vec<i32>,
}

impl MeshArrays {
    /// The arrays of a kn5 mesh, with each triangle's winding reversed for Godot.
    #[must_use]
    pub fn from_mesh(mesh: &Mesh) -> Self {
        Self {
            positions: mesh.vertices.iter().map(|v| v.position).collect(),
            normals: mesh.vertices.iter().map(|v| v.normal).collect(),
            uvs: mesh.vertices.iter().map(|v| v.uv).collect(),
            indices: godot_winding(mesh.indices.iter().map(|i| i32::from(*i))),
        }
    }
}

/// Reverses each triangle of an up-facing index list: (a, b, c) becomes (a, c, b).
fn godot_winding(indices: impl Iterator<Item = i32>) -> Vec<i32> {
    let list: Vec<i32> = indices.collect();
    list.chunks_exact(3)
        .flat_map(|t| [t[0], t[2], t[1]])
        .collect()
}

/// The road surface for the preview (T-018): the same 3D road the export builds,
/// raised, tilted, banked and profiled, with as many strips across as the export's
/// road mesh ([`road_strips`]) and normals from the surface maths. A closed road joins its last row
/// back to its first. Where a kerb takes the road's outer strip, the road
/// stops at the kerb's inner edge, as in the export (T-020), so the two never overlap.
/// Empty for fewer than two frames.
#[must_use]
pub fn road_arrays(frames: &[Frame], closed: bool, kerbs: &KerbBands) -> MeshArrays {
    // One row of `strips + 1` vertices per frame, left edge first.
    if frames.len() < 2 {
        return MeshArrays::default();
    }
    let strips = road_strips(frames);
    let cols = strips + 1;
    let mut out = MeshArrays::default();
    let mut along = 0.0;
    for (i, f) in frames.iter().enumerate() {
        if i > 0 {
            along += (f.position - frames[i - 1].position).length();
        }
        let v = (along / ROAD_UV_ALONG_M) as f32;
        let (low, high) = road_range(kerbs, f);
        for k in 0..cols {
            let t = k as f64 / strips as f64;
            let lateral = high - t * (high - low);
            out.positions
                .push((f.ground_point(lateral) + UP * ROAD_LIFT_M).to_f32());
            out.normals.push(f.normal_at(lateral).to_f32());
            out.uvs.push([t as f32, v]);
        }
    }
    out.indices = godot_winding(strip_indices(frames.len(), cols, closed).into_iter());
    out
}

/// The kerb meshes for the preview (T-020): the export's kerb meshes built on the
/// preview's road `frames` (measured from the layout's start, as `kerbs` is), each in
/// Godot's winding. On an open road (`kerbs.closed` false) the kerbs stop at its ends.
/// Empty with no kerbs or no frames.
#[must_use]
pub fn kerb_arrays(frames: &[Frame], kerbs: &KerbBands) -> Vec<MeshArrays> {
    if kerbs.is_empty() {
        return Vec::new();
    }
    // The lap type only carries the frames and length here: `kerbs.closed` decides wrapping.
    let length = match frames.last() {
        Some(last) if !kerbs.closed => last.distance + OPEN_END_SLACK_M,
        _ => kerbs.lap_m,
    };
    let Ok(line) = Centreline::new(frames.to_vec(), length) else {
        return Vec::new();
    };
    kerb_meshes(&line, kerbs, KERB_MATERIAL, MAX_MESH_VERTICES)
        .iter()
        .map(MeshArrays::from_mesh)
        .collect()
}

/// Up-facing triangles joining `rows` rows of `cols` vertices (left to right), and
/// the last row back to the first when `closed`.
fn strip_indices(rows: usize, cols: usize, closed: bool) -> Vec<i32> {
    // For each strip, with a/b this row (left, right) and c/d the next: (b, c, a) and (b, d, c).
    let segments = if closed { rows } else { rows - 1 };
    let mut up_facing = Vec::with_capacity(segments * (cols - 1) * 6);
    for i in 0..segments {
        let (here, next) = (i * cols, (i + 1) % rows * cols);
        for k in 0..cols - 1 {
            let (a, b, c, d) = (here + k, here + k + 1, next + k, next + k + 1);
            up_facing.extend([b, c, a, b, d, c].map(|n| n as i32));
        }
    }
    up_facing
}

#[cfg(test)]
mod tests;
