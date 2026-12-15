//! Mesh data in the shape Godot's `ArrayMesh` takes: flat position, normal and
//! UV lists plus triangle indices in Godot's winding (clockwise front faces,
//! the reverse of the up-facing winding the kn5 meshes use).

use stb_core::kn5::Mesh;
use stb_core::math::{UP, Vec3};
use stb_core::terrain::RoadSample;

/// How far the road strip is drawn above its true height, metres. Zero: the
/// terrain already sits under the road (`ConformSpec::sink_m`).
pub const ROAD_LIFT_M: f64 = 0.0;
/// Metres along the road per texture repeat, for the strip's V coordinate.
const ROAD_UV_ALONG_M: f64 = 10.0;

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

/// A flat strip along the road's centre samples, edge to edge, for the preview.
/// Empty for fewer than two samples.
#[must_use]
pub fn road_arrays(road: &[RoadSample]) -> MeshArrays {
    // Two vertices per sample (left, right), then two triangles per segment.
    if road.len() < 2 {
        return MeshArrays::default();
    }
    let mut out = MeshArrays::default();
    let mut along = 0.0;
    for (i, s) in road.iter().enumerate() {
        if i > 0 {
            along += (s.position - road[i - 1].position).length();
        }
        let left = left_of(road, i) * s.half_width_m;
        let centre = s.position + UP * ROAD_LIFT_M;
        let v = (along / ROAD_UV_ALONG_M) as f32;
        for (offset, u) in [(left, 0.0), (-left, 1.0)] {
            out.positions.push((centre + offset).to_f32());
            out.normals.push(UP.to_f32());
            out.uvs.push([u, v]);
        }
    }
    // Per segment, with l/r the left and right vertices: (r0, l1, l0) and (r0, r1, l1) face up.
    let mut up_facing = Vec::with_capacity((road.len() - 1) * 6);
    for i in 0..road.len() - 1 {
        let (l0, r0, l1, r1) = (2 * i, 2 * i + 1, 2 * i + 2, 2 * i + 3);
        up_facing.extend([r0, l1, l0, r0, r1, l1].map(|n| n as i32));
    }
    out.indices = godot_winding(up_facing.into_iter());
    out
}

/// The unit direction to the driver's left at sample `i`, level, from the
/// direction between its neighbours.
fn left_of(road: &[RoadSample], i: usize) -> Vec3 {
    let prev = road[i.saturating_sub(1)].position;
    let next = road[(i + 1).min(road.len() - 1)].position;
    let f = next - prev;
    // Up x forward points left with Y up, X east and Z south.
    Vec3::new(f.z, 0.0, -f.x).normalized()
}

#[cfg(test)]
mod tests;
