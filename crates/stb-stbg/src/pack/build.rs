//! Chunk assignment and the manifest, from a handoff in memory.

use std::collections::BTreeMap;

use super::bounds::Aabb;
use crate::handoff::{Handoff, PlacedInstances, WorldTransform};
use crate::instances::{self, Transform};
use crate::manifest::{Chunk, InstanceSet, Manifest, Mesh, WorldPos};
use crate::world::ChunkCoord;
use crate::{FORMAT_NAME, FORMAT_VERSION, READER_VERSION};

/// The tool name written into the manifest's `generator`.
pub const GENERATOR_NAME: &str = "stbg-pack";

/// What packaging decided: the manifest and the instance buffers it names.
#[derive(Debug, Clone)]
pub struct Plan {
    /// The finished manifest.
    pub manifest: Manifest,
    /// Instance buffer bytes by package path (`instances/<id>_<chunk>.bin`).
    pub buffers: BTreeMap<String, Vec<u8>>,
}

/// Transforms of each instance set, grouped by the chunk their origin falls in.
type Groups = BTreeMap<(usize, ChunkCoord), Vec<WorldTransform>>;

/// Builds the manifest and buffers for `handoff`, whose instance sets' world transforms are
/// `placements` by set id.
///
/// # Errors
/// When an instance set has no transforms or names an unknown mesh, or the grid is unusable.
pub fn plan(
    handoff: &Handoff,
    placements: &BTreeMap<String, Vec<WorldTransform>>,
) -> Result<Plan, String> {
    // Group geometry by chunk, size every chunk, then rebase meshes and instances onto it.
    let size = handoff.world.chunk_size_m;
    if !(size.is_finite() && size > 0.0) {
        return Err("world.chunk_size_m must be a positive number".into());
    }
    let (mut boxes, groups) = group(handoff, placements, size)?;
    for mesh in &handoff.meshes {
        let coord = ChunkCoord::containing(mesh.position[0], mesh.position[2], size);
        let b = Aabb::translated(mesh.bounds_min, mesh.bounds_max, mesh.position);
        merge(&mut boxes, coord, b);
    }
    let chunks = chunks_from(&boxes, size);
    let meshes = place_meshes(handoff, &chunks, size);
    let (sets, buffers) = place_instances(handoff, &groups, &chunks);
    let manifest = assemble(handoff, chunks, meshes, sets);
    Ok(Plan { manifest, buffers })
}

/// Adds `b` to the box of `coord`.
fn merge(boxes: &mut BTreeMap<ChunkCoord, Aabb>, coord: ChunkCoord, b: Aabb) {
    // The first box for a chunk starts it; later ones grow it.
    boxes
        .entry(coord)
        .and_modify(|have| *have = have.union(&b))
        .or_insert(b);
}

/// The chunk an instance transform's origin falls in.
fn coord_of(t: &WorldTransform, size: f64) -> ChunkCoord {
    ChunkCoord::containing(t[3], t[11], size)
}

/// Groups every instance by set and chunk, and returns the instances' world boxes per chunk.
fn group(
    handoff: &Handoff,
    placements: &BTreeMap<String, Vec<WorldTransform>>,
    size: f64,
) -> Result<(BTreeMap<ChunkCoord, Aabb>, Groups), String> {
    let mut boxes = BTreeMap::new();
    let mut groups = Groups::new();
    for (index, set) in handoff.instances.iter().enumerate() {
        let transforms = placements
            .get(&set.id)
            .ok_or_else(|| format!("instances[{}]: no transforms loaded", set.id))?;
        let (lo, hi) = species_bounds(handoff, set)?;
        for t in transforms {
            let coord = coord_of(t, size);
            merge(&mut boxes, coord, Aabb::transformed(lo, hi, t));
            groups.entry((index, coord)).or_default().push(*t);
        }
    }
    Ok((boxes, groups))
}

/// The object-space bounds of a set's best mesh, which size each instance.
fn species_bounds(
    handoff: &Handoff,
    set: &PlacedInstances,
) -> Result<([f32; 3], [f32; 3]), String> {
    // The first LOD is the largest, so it bounds what the set draws.
    let first = set
        .mesh_lods
        .first()
        .ok_or_else(|| format!("instances[{}].mesh_lods is empty", set.id))?;
    handoff
        .meshes
        .iter()
        .find(|m| &m.id == first)
        .map(|m| (m.bounds_min, m.bounds_max))
        .ok_or_else(|| {
            format!(
                "instances[{}].mesh_lods names unknown mesh `{first}`",
                set.id
            )
        })
}

/// One chunk per box: origin at the square's centre and the middle height, bounds local.
fn chunks_from(boxes: &BTreeMap<ChunkCoord, Aabb>, size: f64) -> BTreeMap<ChunkCoord, Chunk> {
    boxes
        .iter()
        .map(|(coord, b)| {
            let [x, z] = coord.centre(size);
            let origin: WorldPos = [x, b.mid_y(), z];
            let (bounds_min, bounds_max) = b.local(origin);
            let chunk = Chunk {
                id: coord.id(),
                origin,
                bounds_min,
                bounds_max,
            };
            (*coord, chunk)
        })
        .collect()
}

/// The meshes with their chunk and chunk-local offset.
fn place_meshes(handoff: &Handoff, chunks: &BTreeMap<ChunkCoord, Chunk>, size: f64) -> Vec<Mesh> {
    handoff
        .meshes
        .iter()
        .map(|m| {
            let chunk = &chunks[&ChunkCoord::containing(m.position[0], m.position[2], size)];
            // Subtract in f64 before narrowing.
            let offset = std::array::from_fn(|a| (m.position[a] - chunk.origin[a]) as f32);
            Mesh {
                id: m.id.clone(),
                file: m.file.clone(),
                chunk: chunk.id.clone(),
                offset,
                role: m.role,
                render: m.render,
                collision: m.collision,
                surface: m.surface.clone(),
                materials: m.materials.clone(),
                lod_group: m.lod_group.clone(),
                lod: m.lod,
            }
        })
        .collect()
}

/// A world transform relative to a chunk origin, narrowed to float32.
fn rebase(t: &WorldTransform, origin: WorldPos) -> Transform {
    // Only the origin column moves; the basis is unit-scale and narrows as it is.
    std::array::from_fn(|i| match i {
        3 => (t[3] - origin[0]) as f32,
        7 => (t[7] - origin[1]) as f32,
        11 => (t[11] - origin[2]) as f32,
        _ => t[i] as f32,
    })
}

/// The instance sets per chunk and the buffer bytes they name.
fn place_instances(
    handoff: &Handoff,
    groups: &Groups,
    chunks: &BTreeMap<ChunkCoord, Chunk>,
) -> (Vec<InstanceSet>, BTreeMap<String, Vec<u8>>) {
    let mut sets = Vec::new();
    let mut buffers = BTreeMap::new();
    for ((index, coord), transforms) in groups {
        let (set, chunk) = (&handoff.instances[*index], &chunks[coord]);
        let local: Vec<Transform> = transforms.iter().map(|t| rebase(t, chunk.origin)).collect();
        let id = format!("{}_{}", set.id, chunk.id);
        let file = format!("instances/{id}.bin");
        buffers.insert(file.clone(), instances::encode(&local));
        sets.push(InstanceSet {
            id,
            species: set.species.clone(),
            file,
            chunk: chunk.id.clone(),
            count: u32::try_from(local.len()).expect("count fits in u32"),
            mesh_lods: set.mesh_lods.clone(),
            impostor: set.impostor.clone(),
        });
    }
    (sets, buffers)
}

/// Joins the handoff's pass-through parts with the packager's own.
fn assemble(
    handoff: &Handoff,
    chunks: BTreeMap<ChunkCoord, Chunk>,
    meshes: Vec<Mesh>,
    instances: Vec<InstanceSet>,
) -> Manifest {
    Manifest {
        format: FORMAT_NAME.into(),
        format_version: FORMAT_VERSION.into(),
        min_runtime_version: READER_VERSION.into(),
        generator: crate::manifest::Generator {
            name: GENERATOR_NAME.into(),
            version: env!("CARGO_PKG_VERSION").into(),
        },
        track: handoff.track.clone(),
        world: handoff.world.clone(),
        chunks: chunks.into_values().collect(),
        surfaces: handoff.surfaces.clone(),
        materials: handoff.materials.clone(),
        meshes,
        lod_groups: handoff.lod_groups.clone(),
        instances,
        racing_line: handoff.racing_line.clone(),
        timing: handoff.timing.clone(),
        spawns: handoff.spawns.clone(),
        cameras: handoff.cameras.clone(),
        lighting: handoff.lighting.clone(),
        terrain: handoff.terrain.clone(),
        road_surface: handoff.road_surface.clone(),
        vegetation: handoff.vegetation.clone(),
    }
}

#[cfg(test)]
#[path = "build_tests.rs"]
mod tests;
