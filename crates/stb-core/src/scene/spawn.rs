//! Standing the spawn dummies on the ground the export has built (T-070).
//!
//! The markers are first placed on the road's surface as the centreline describes
//! it. That is right for the grid on the road, but a pit box beside a road with no
//! pit lane sits on the grass or the land, whose height the centreline does not
//! know (the land blends away from the road, the banking stops at the edge), so on
//! a hilly track such a box could end up inside the ground. Here every spawn is
//! lifted to a set height above the collision ground actually under it.

use crate::kn5::probe::{SurfaceProbe, is_ground_mesh};
use crate::kn5::{Node, NodeKind};
use crate::math::Vec3;

/// Height the spawns stand above the collision ground, metres. Kunos's Mugello
/// stands its grid 0.63 m, pit boxes 0.71 m and hotlap start 0.56 m above it;
/// the AC track guide says 1 to 2 m and warns that too low can cause problems.
pub const SPAWN_CLEARANCE_M: f64 = 0.6;
/// Name prefixes of the dummies a car spawns at: grid slots, pit boxes, hotlap start.
const SPAWN_PREFIXES: [&str; 3] = ["AC_START_", "AC_PIT_", "AC_HOTLAP_START_"];
/// Index of the translation's height (Y) in a row-major node matrix.
const MATRIX_Y: usize = 13;
/// Index of the translation's X in a row-major node matrix; Z is two further on.
const MATRIX_X: usize = 12;

/// Whether `name` is a dummy a car spawns at.
#[must_use]
pub fn is_spawn_marker(name: &str) -> bool {
    SPAWN_PREFIXES.iter().any(|prefix| name.starts_with(prefix))
}

/// The collision ground of the nodes `ground` (the road, grass, runoff, land and pit
/// lane meshes the export built), ready for [`stand_spawns`].
#[must_use]
pub fn ground_probe(ground: &[Node]) -> SurfaceProbe {
    SurfaceProbe::from_nodes(ground, is_ground_mesh)
}

/// Lifts every spawn dummy in `markers` (root-level nodes, so their matrices are in
/// world space) to `clearance` metres above the ground under it. Where several
/// layers are under it, the one nearest its placed height counts; with no ground
/// under it, it is raised `clearance` from where it was placed. Other markers
/// (timing gates) stay where they are.
pub fn stand_spawns(markers: &mut [Node], ground: &SurfaceProbe, clearance: f64) {
    for node in markers.iter_mut().filter(|n| is_spawn_marker(&n.name)) {
        let NodeKind::Dummy { matrix } = &mut node.kind else {
            continue;
        };
        // Probe straight down (or up) from the placed point; keep the heading and tilt.
        let placed = Vec3::new(
            f64::from(matrix[MATRIX_X]),
            f64::from(matrix[MATRIX_Y]),
            f64::from(matrix[MATRIX_X + 2]),
        );
        let ground_y = ground.nearest_height(placed).unwrap_or(placed.y);
        matrix[MATRIX_Y] = (ground_y + clearance) as f32;
    }
}

#[cfg(test)]
mod tests;
