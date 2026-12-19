//! A custom mesh standing in the world (T-276): fitted to its item's size, turned, and
//! lifted onto its base. The export and the 3D preview both take their triangles from
//! here, so they draw the same thing.

use std::collections::HashMap;

use super::mesh::{Bounds, CustomMesh};
use crate::scenery::structure::{
    MAX_STRUCTURE_FOOTPRINT_M, MAX_STRUCTURE_HEIGHT_M, MIN_STRUCTURE_SIZE_M,
};
use crate::scenery::{DefaultSize, STRUCTURE_MESH_PREFIX, Structure, StructureKind};

/// The triangles of one material, in world space.
#[derive(Debug, Clone, PartialEq)]
pub struct PlacedPart {
    /// Index into the mesh's materials.
    pub material: usize,
    /// World positions, metres.
    pub positions: Vec<[f32; 3]>,
    /// Unit normals.
    pub normals: Vec<[f32; 3]>,
    /// Texture coordinates.
    pub uvs: Vec<[f32; 2]>,
    /// Triangle corners, counter-clockwise seen from the front.
    pub indices: Vec<u32>,
}

/// The name prefix of an item's meshes, `STRUCT_custom_<id>_`; the contract finds them by it.
#[must_use]
pub fn custom_mesh_prefix(s: &Structure) -> String {
    format!(
        "{STRUCTURE_MESH_PREFIX}{}_{}_",
        StructureKind::Custom.name(),
        s.id
    )
}

/// The size a new item of `mesh` starts with: the mesh's own size, held within the
/// limits every item has.
#[must_use]
pub fn natural_size(mesh: &CustomMesh) -> DefaultSize {
    let [w, h, d] = mesh.bounds().map_or([1.0; 3], |b| b.size());
    let clamp = |v: f32, hi: f64| f64::from(v).clamp(MIN_STRUCTURE_SIZE_M, hi);
    DefaultSize {
        width_m: clamp(w, MAX_STRUCTURE_FOOTPRINT_M),
        depth_m: clamp(d, MAX_STRUCTURE_FOOTPRINT_M),
        height_m: clamp(h, MAX_STRUCTURE_HEIGHT_M),
    }
}

/// How `s` carries its mesh into the world: stretch, turn and lift.
struct Fit<'a> {
    /// The item.
    item: &'a Structure,
    /// The mesh's lowest height and the middle of its footprint (x, z).
    origin: (f64, [f64; 2]),
    /// How much each axis is stretched: the item's size over the mesh's.
    stretch: [f64; 3],
    /// Height of the item's base, metres.
    base_m: f64,
}

impl<'a> Fit<'a> {
    /// The fit of a mesh with `bounds` to `item`, its base at `base_m`.
    fn new(item: &'a Structure, bounds: &Bounds, base_m: f64) -> Self {
        let [w, h, d] = bounds.size().map(f64::from);
        let ratio = |size: f64, own: f64| if own > f64::EPSILON { size / own } else { 1.0 };
        let middle = |axis: usize| f64::from(bounds.min[axis] + bounds.max[axis]) / 2.0;
        Self {
            item,
            origin: (f64::from(bounds.min[1]), [middle(0), middle(2)]),
            stretch: [
                ratio(item.width_m, w),
                ratio(item.height_m, h),
                ratio(item.depth_m, d),
            ],
            base_m,
        }
    }

    /// The world position of mesh point `p`.
    fn position(&self, p: [f32; 3]) -> [f32; 3] {
        let (low, middle) = self.origin;
        let across = (f64::from(p[0]) - middle[0]) * self.stretch[0];
        let back = (f64::from(p[2]) - middle[1]) * self.stretch[2];
        let up = (f64::from(p[1]) - low) * self.stretch[1];
        let (x, z) = self.item.to_world(across, back);
        [x as f32, (self.base_m + up) as f32, z as f32]
    }

    /// The world direction of mesh normal `n`: a stretch tilts normals the other way,
    /// then they turn like the item.
    fn normal(&self, n: [f32; 3]) -> [f32; 3] {
        let [x, y, z]: [f64; 3] = std::array::from_fn(|i| f64::from(n[i]) / self.stretch[i]);
        let length = (x * x + y * y + z * z).sqrt().max(f64::EPSILON);
        let (sin, cos) = self.item.rotation_deg.to_radians().sin_cos();
        let (x, z) = (x / length, z / length);
        [
            (x * cos - z * sin) as f32,
            (y / length) as f32,
            (x * sin + z * cos) as f32,
        ]
    }
}

/// `mesh` as item `s` stands, its base at height `base_m`: stretched to the item's
/// width, height and depth about the middle of its footprint, turned by its rotation,
/// and moved to its position. One part per part of the mesh; empty if the mesh is.
#[must_use]
pub fn place(mesh: &CustomMesh, s: &Structure, base_m: f64) -> Vec<PlacedPart> {
    let Some(bounds) = mesh.bounds() else {
        return Vec::new();
    };
    let fit = Fit::new(s, &bounds, base_m);
    // Every part shares the mesh's vertices; each keeps only those it uses.
    mesh.parts
        .iter()
        .map(|part| {
            let mut out = PlacedPart {
                material: part.material,
                positions: Vec::new(),
                normals: Vec::new(),
                uvs: Vec::new(),
                indices: Vec::new(),
            };
            let mut mapped = HashMap::new();
            for &old in &part.indices {
                let next = out.positions.len() as u32;
                let at = *mapped.entry(old).or_insert_with(|| {
                    let i = old as usize;
                    out.positions.push(fit.position(mesh.positions[i]));
                    out.normals.push(fit.normal(mesh.normals[i]));
                    out.uvs.push(mesh.uvs[i]);
                    next
                });
                out.indices.push(at);
            }
            out
        })
        .collect()
}

#[cfg(test)]
mod tests;
