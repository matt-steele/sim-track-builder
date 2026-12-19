//! Mesh data in the shape Godot's `ArrayMesh` takes: flat position, normal and
//! UV lists plus triangle indices in Godot's winding (clockwise front faces,
//! the reverse of the up-facing winding the kn5 meshes use).

use stb_core::kerb::KerbBands;
use stb_core::kn5::{MAX_MESH_VERTICES, Mesh};
use stb_core::math::UP;
use stb_core::mesh::{PlanFrame, RibbonUv, UvPoint};
use stb_core::scene::{kerb_meshes, road_strips};
use stb_core::scenery::custom::PlacedPart;
use stb_core::track::{Centreline, Frame};

/// How far the road strip is drawn above its true height, metres. Zero: the
/// terrain already sits under the road (`ConformSpec::sink_m`).
pub const ROAD_LIFT_M: f64 = 0.0;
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

impl MeshArrays {
    /// The arrays of one part of a placed custom mesh, with each triangle's winding
    /// reversed for Godot.
    #[must_use]
    pub fn from_placed(part: &PlacedPart) -> Self {
        Self {
            positions: part.positions.clone(),
            normals: part.normals.clone(),
            uvs: part.uvs.clone(),
            indices: godot_winding(part.indices.iter().map(|&i| i as i32)),
        }
    }
}

impl MeshArrays {
    /// Lays every vertex out under the land's macro square `plan` (T-165), as the
    /// export lays out grass and land.
    pub fn apply_plan(&mut self, plan: &PlanFrame) {
        self.uvs = self.positions.iter().map(|p| plan.uv_at(*p)).collect();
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
/// back to its first. The road keeps its full width: kerbs lie outside its edges, as
/// in the export (T-020).
/// UVs come from `uv` (the road's run in the atlas, T-165): the strip is cut where
/// the layout starts a new piece, repeating the row there, as the export's meshes are.
/// Empty for fewer than two frames.
#[must_use]
pub fn road_arrays(frames: &[Frame], closed: bool, uv: &dyn RibbonUv) -> MeshArrays {
    // Step 1: one row per frame (metres along it), and a closed road's first frame again.
    if frames.len() < 2 {
        return MeshArrays::default();
    }
    let mut rows: Vec<(&Frame, f64)> = frames.iter().map(|f| (f, f.distance)).collect();
    if closed && let (Some(first), Some(last)) = (frames.first(), frames.last()) {
        rows.push((
            first,
            last.distance + (first.position - last.position).length(),
        ));
    }
    // Step 2: one open strip per run of rows in the same piece.
    let cols = road_strips(frames) + 1;
    let mut out = MeshArrays::default();
    let mut start = 0;
    while start + 1 < rows.len() {
        let piece = uv.piece(rows[start].1);
        let mut end = start + 1;
        while end + 1 < rows.len() && uv.piece(rows[end].1) == piece {
            end += 1;
        }
        let base = out.positions.len() as i32;
        for &(f, along) in &rows[start..=end] {
            push_row(&mut out, (f, along), cols, (uv, piece));
        }
        let indices = strip_indices(end - start + 1, cols, false);
        out.indices
            .extend(godot_winding(indices.into_iter().map(|i| i + base)));
        start = end;
    }
    out
}

/// Adds one row of `cols` vertices across frame `f` (`along` metres in), left edge
/// first, laid out by `uv` in `piece`.
fn push_row(
    out: &mut MeshArrays,
    (f, along): (&Frame, f64),
    cols: usize,
    (uv, piece): (&dyn RibbonUv, usize),
) {
    let (low, high) = (-f.half_width_right, f.half_width_left);
    for k in 0..cols {
        let t = k as f64 / (cols - 1) as f64;
        let lateral = high - t * (high - low);
        let position = f.ground_point(lateral) + UP * ROAD_LIFT_M;
        let point = UvPoint {
            frame: f,
            lateral,
            low,
            along,
            position,
        };
        out.positions.push(position.to_f32());
        out.normals.push(f.normal_at(lateral).to_f32());
        out.uvs.push(uv.uv(&point, piece));
    }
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
