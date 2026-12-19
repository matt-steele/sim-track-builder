//! The FBX loader (T-275), reading ASCII and binary FBX with the `ufbx` crate. It was
//! chosen over the pure-Rust `fbxcel` (binary only, no unit or axis handling) and over
//! Godot's own importer (not engine-free, so not unit testable); the choice is logged in
//! `claude_log/decisions/`. `ufbx` converts units and axes for us and triangulates.

pub(super) mod image;
mod material;

use std::collections::HashMap;

use ufbx::{CoordinateAxes, LoadOpts, Mesh, Node, Vec3};

use super::loader::{ImportReport, Imported, LoadError, MeshLoader, SiblingFiles};
use super::mesh::{
    CustomMesh, MAX_MESH_EXTENT_M, MAX_MESH_FILE_BYTES, MAX_MESH_TRIANGLES, MIN_MESH_EXTENT_M,
    MeshPart,
};
use material::Materials;

/// The extension FBX files carry.
const FBX_EXTENSION: &str = "fbx";
/// Metres per unit every loaded mesh ends up in.
const TARGET_UNIT_M: f64 = 1.0;
/// The most corners a face may have before it is refused as a mistake in the file.
const MAX_FACE_CORNERS: usize = 4096;

/// Reads FBX files.
#[derive(Debug, Clone, Copy, Default)]
pub struct FbxLoader;

impl MeshLoader for FbxLoader {
    /// FBX only.
    fn extensions(&self) -> &'static [&'static str] {
        &[FBX_EXTENSION]
    }

    /// Reads the scene, turns every mesh in it into one, and checks the result.
    fn load(
        &self,
        name: &str,
        bytes: &[u8],
        siblings: SiblingFiles<'_>,
    ) -> Result<Imported, LoadError> {
        // Step 1: refuse a huge file, then let ufbx convert units and axes while reading.
        if bytes.len() > MAX_MESH_FILE_BYTES {
            return Err(LoadError::TooLarge);
        }
        let opts = LoadOpts {
            target_axes: CoordinateAxes::right_handed_y_up(),
            target_unit_meters: TARGET_UNIT_M,
            generate_missing_normals: true,
            ignore_animation: true,
            ..LoadOpts::default()
        };
        let scene = ufbx::load_memory(bytes, opts)
            .map_err(|e| LoadError::Unreadable(e.description.to_string()))?;
        // Step 2: gather every mesh in the scene's nodes into one.
        let mut builder = Builder::new(name, siblings);
        for node in scene.nodes.iter() {
            if let Some(mesh) = &node.mesh {
                builder.add(node, mesh)?;
            }
        }
        // Step 3: check it and say what was found.
        let settings = &scene.settings;
        let report = ImportReport {
            source_unit_m: settings.original_unit_meters,
            ..ImportReport::default()
        };
        builder.finish(report)
    }
}

/// A vertex as the hash key that merges equal corners: position, normal and texture
/// coordinate as bit patterns.
type VertexKey = [u32; 8];

/// Collects triangles from every mesh into one [`CustomMesh`].
struct Builder<'a> {
    /// The mesh being built.
    mesh: CustomMesh,
    /// The triangle corners of each material, until they become parts.
    by_material: Vec<Vec<u32>>,
    /// The vertices already added, by value.
    seen: HashMap<VertexKey, u32>,
    /// The materials and images found so far.
    materials: Materials<'a>,
}

impl<'a> Builder<'a> {
    /// An empty builder for a file called `name`.
    fn new(name: &str, siblings: SiblingFiles<'a>) -> Self {
        Self {
            mesh: CustomMesh {
                name: name.to_owned(),
                ..CustomMesh::default()
            },
            by_material: Vec::new(),
            seen: HashMap::new(),
            materials: Materials::new(siblings),
        }
    }

    /// Adds the triangles of `mesh`, standing in the scene as `node`.
    fn add(&mut self, node: &Node, mesh: &Mesh) -> Result<(), LoadError> {
        // Step 1: the slot each of the mesh's own materials has in the builder's table.
        let slots: Vec<usize> = mesh
            .materials
            .iter()
            .map(|m| self.materials.slot(m))
            .collect();
        let fallback = self.materials.fallback();
        // Step 2: every face, split into triangles whose corners become vertices.
        let mut corners = vec![0_u32; MAX_FACE_CORNERS * 3];
        for (face_index, face) in mesh.faces.iter().enumerate() {
            if face.num_indices as usize > MAX_FACE_CORNERS {
                return Err(LoadError::Invalid("a face has too many corners"));
            }
            let triangles = mesh.triangulate_face(&mut corners, *face) as usize;
            let slot = mesh
                .face_material
                .get(face_index)
                .and_then(|&m| slots.get(m as usize))
                .copied()
                .unwrap_or(fallback);
            for &corner in &corners[..triangles * 3] {
                let vertex = self.vertex(node, mesh, corner as usize);
                self.push_corner(slot, vertex);
            }
            if self.triangle_total() > MAX_MESH_TRIANGLES {
                return Err(LoadError::Invalid("too many triangles"));
            }
        }
        Ok(())
    }

    /// Adds one corner `index` of `mesh` as a vertex, merging it with an equal one, and
    /// gives the vertex's number.
    fn vertex(&mut self, node: &Node, mesh: &Mesh, index: usize) -> u32 {
        let m = &node.geometry_to_world;
        let p = ufbx::transform_position(m, mesh.vertex_position[index]);
        let n = normalised(ufbx::transform_direction(
            &node.get_compatible_matrix_for_normals(),
            mesh.vertex_normal[index],
        ));
        let uv = if mesh.vertex_uv.exists {
            let t = mesh.vertex_uv[index];
            [t.x as f32, 1.0 - t.y as f32]
        } else {
            [0.0, 0.0]
        };
        let (position, normal) = ([p.x as f32, p.y as f32, p.z as f32], n);
        let key = bit_key(position, normal, uv);
        *self.seen.entry(key).or_insert_with(|| {
            self.mesh.positions.push(position);
            self.mesh.normals.push(normal);
            self.mesh.uvs.push(uv);
            (self.mesh.positions.len() - 1) as u32
        })
    }

    /// Adds `vertex` as the next corner of material `slot`'s triangles.
    fn push_corner(&mut self, slot: usize, vertex: u32) {
        if self.by_material.len() <= slot {
            self.by_material.resize(slot + 1, Vec::new());
        }
        self.by_material[slot].push(vertex);
    }

    /// Triangles so far.
    fn triangle_total(&self) -> usize {
        self.by_material.iter().map(|c| c.len() / 3).sum()
    }

    /// Turns the collected triangles into parts, checks the mesh and warns about sizes.
    fn finish(mut self, mut report: ImportReport) -> Result<Imported, LoadError> {
        // Step 1: one part per material that has triangles.
        let by_material = std::mem::take(&mut self.by_material);
        self.mesh.parts = by_material
            .into_iter()
            .enumerate()
            .filter(|(_, indices)| !indices.is_empty())
            .map(|(material, indices)| MeshPart { material, indices })
            .collect();
        let (materials, images, mut warnings) = self.materials.into_parts();
        self.mesh.materials = materials;
        self.mesh.images = images;
        // Step 2: the checks, then the units warning.
        self.mesh.check()?;
        report.triangles = self.mesh.triangle_count();
        if let Some(bounds) = self.mesh.bounds() {
            let longest = bounds.longest();
            if !(MIN_MESH_EXTENT_M..=MAX_MESH_EXTENT_M).contains(&longest) {
                warnings.push(format!(
                    "the longest side is {longest:.3} m, so the file's units may be wrong"
                ));
            }
        }
        report.warnings = warnings;
        Ok(Imported {
            mesh: self.mesh,
            report,
        })
    }
}

/// `v` scaled to length one, or straight up when it has no length.
fn normalised(v: Vec3) -> [f32; 3] {
    let length = (v.x * v.x + v.y * v.y + v.z * v.z).sqrt();
    if length > f64::EPSILON {
        [
            (v.x / length) as f32,
            (v.y / length) as f32,
            (v.z / length) as f32,
        ]
    } else {
        [0.0, 1.0, 0.0]
    }
}

/// The bits of a vertex, which two vertices share only when they are equal.
fn bit_key(p: [f32; 3], n: [f32; 3], uv: [f32; 2]) -> VertexKey {
    let all = [p[0], p[1], p[2], n[0], n[1], n[2], uv[0], uv[1]];
    all.map(f32::to_bits)
}

#[cfg(test)]
mod tests;
