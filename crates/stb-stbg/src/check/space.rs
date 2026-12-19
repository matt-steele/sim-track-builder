//! Chunk origins, chunk-local bounds and the extent limit (STBG-3, FORMAT.md: World
//! positions and chunks).

use crate::finding::Finding;
use crate::manifest::{Chunk, Manifest, World};
use crate::world::ChunkCoord;

/// How far a chunk origin may sit from its square's centre, in metres (rounding only).
const ORIGIN_TOLERANCE_M: f64 = 1e-6;

/// Checks every chunk, every mesh offset and the overall extent.
#[must_use]
pub fn check(manifest: &Manifest) -> Vec<Finding> {
    // Per chunk first, then the world-wide extent over all of them.
    let world = &manifest.world;
    let mut findings: Vec<Finding> = manifest
        .chunks
        .iter()
        .flat_map(|chunk| check_chunk(chunk, world))
        .collect();
    for mesh in &manifest.meshes {
        if !within_chunk(mesh.offset, world) {
            findings.push(Finding::error(
                format!("meshes[{}].offset", mesh.id),
                "lies outside its chunk's allowed range",
            ));
        }
    }
    findings.extend(check_extent(&manifest.chunks, world));
    findings
}

/// Checks one chunk: its id, that its origin is its square's centre, and its bounds.
#[must_use]
pub fn check_chunk(chunk: &Chunk, world: &World) -> Vec<Finding> {
    // The id names the square; the origin's X and Z must be that square's centre.
    let at = |field: &str| format!("chunks[{}].{field}", chunk.id);
    let mut findings = Vec::new();
    match ChunkCoord::parse_id(&chunk.id) {
        None => findings.push(Finding::error(at("id"), "must be x<i>_z<k>")),
        Some(coord) => {
            let [cx, cz] = coord.centre(world.chunk_size_m);
            let off_centre = (chunk.origin[0] - cx)
                .abs()
                .max((chunk.origin[2] - cz).abs());
            if off_centre > ORIGIN_TOLERANCE_M {
                findings.push(Finding::error(
                    at("origin"),
                    format!("X and Z must be the square's centre ({cx}, {cz})"),
                ));
            }
        }
    }
    if (0..3).any(|axis| chunk.bounds_min[axis] > chunk.bounds_max[axis]) {
        findings.push(Finding::error(
            at("bounds_min"),
            "is above bounds_max on some axis",
        ));
    }
    if !within_chunk(chunk.bounds_min, world) || !within_chunk(chunk.bounds_max, world) {
        findings.push(Finding::error(
            at("bounds_max"),
            "bounds reach further than chunk_size_m (X, Z) or max_local_height_m (Y)",
        ));
    }
    findings
}

/// Whether a chunk-local point is in range: within `chunk_size_m` on X and Z (half a chunk of
/// overhang past the square) and within `max_local_height_m` on Y.
#[must_use]
pub fn within_chunk(local: [f32; 3], world: &World) -> bool {
    // Compare in f64 so the limits are exact.
    let reach = world.chunk_size_m;
    let [x, y, z] = local.map(f64::from);
    x.abs() <= reach && z.abs() <= reach && y.abs() <= world.max_local_height_m
}

/// Checks that every chunk's world-space bounds fit in the extent limit on X and Z.
#[must_use]
pub fn check_extent(chunks: &[Chunk], world: &World) -> Vec<Finding> {
    // Grow world-space min and max over every chunk's origin plus bounds.
    let mut min = [f64::INFINITY; 2];
    let mut max = [f64::NEG_INFINITY; 2];
    for chunk in chunks {
        for (slot, axis) in [(0, 0), (1, 2)] {
            min[slot] = min[slot].min(chunk.origin[axis] + f64::from(chunk.bounds_min[axis]));
            max[slot] = max[slot].max(chunk.origin[axis] + f64::from(chunk.bounds_max[axis]));
        }
    }
    let span = (max[0] - min[0]).max(max[1] - min[1]);
    if span > world.extent_limit_m {
        return vec![Finding::error(
            "chunks",
            format!(
                "the track spans {span:.0} m, over the {} m extent limit",
                world.extent_limit_m
            ),
        )];
    }
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::example;

    #[test]
    fn check_passes_the_example_and_flags_a_far_mesh_offset() {
        let mut manifest = example();
        assert!(check(&manifest).is_empty());
        manifest.meshes[0].offset = [1500.0, 0.0, 0.0];
        assert_eq!(check(&manifest)[0].at, "meshes[road_x0_z0].offset");
    }

    #[test]
    fn check_chunk_names_id_origin_and_bounds_problems() {
        let manifest = example();
        let world = &manifest.world;
        let mut chunk = manifest.chunks[0].clone();
        chunk.id = "chunk0".into();
        chunk.bounds_min = [10.0, 0.0, 0.0];
        chunk.bounds_max = [5.0, 2500.0, 0.0];
        let at: Vec<String> = check_chunk(&chunk, world)
            .into_iter()
            .map(|f| f.at)
            .collect();
        assert_eq!(
            at,
            [
                "chunks[chunk0].id",
                "chunks[chunk0].bounds_min",
                "chunks[chunk0].bounds_max"
            ]
        );
        let mut moved = manifest.chunks[0].clone();
        moved.origin[0] += 0.5;
        assert!(check_chunk(&moved, world)[0].message.contains("centre"));
        moved.origin = [500.0, 9999.0, 500.0];
        assert!(
            check_chunk(&moved, world).is_empty(),
            "the origin's height is free"
        );
    }

    #[test]
    fn within_chunk_allows_half_a_chunk_of_overhang() {
        let world = example().world;
        assert!(within_chunk([1000.0, -2000.0, -1000.0], &world));
        assert!(!within_chunk([1000.1, 0.0, 0.0], &world));
        assert!(!within_chunk([0.0, 2000.5, 0.0], &world));
    }

    #[test]
    fn check_extent_measures_the_world_span() {
        let manifest = example();
        let mut far = manifest.chunks[0].clone();
        far.origin = [24_500.0, 0.0, 500.0];
        let fits = [manifest.chunks[0].clone(), far.clone()];
        assert!(check_extent(&fits, &manifest.world).is_empty());
        far.origin[0] = 25_500.0;
        let too_wide = [manifest.chunks[0].clone(), far];
        assert!(
            check_extent(&too_wide, &manifest.world)[0]
                .message
                .contains("extent")
        );
    }
}
