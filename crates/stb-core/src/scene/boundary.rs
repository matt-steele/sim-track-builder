//! The boundary wall (T-091): a tall concrete wall round the edge of the land, so a
//! car can never leave the built world. It is four straight walls, one per side of
//! the land's bounding box, drawn and collided like any other wall (`WALL` meshes).
//! Where two sides meet each runs on past the corner by a wall's thickness, so the
//! corner has no gap.

use super::wall::WallBuild;
use crate::ground::{GroundMesh, LAND_SKIRT_M, LAND_SPACING_M};
use crate::layout::to_world;
use crate::wall::{WallKind, WallSection};

/// What the boundary wall is made of.
pub const BOUNDARY_KIND: WallKind = WallKind::Concrete;
/// How tall it stands above the ground, metres: too high for any car to clear.
pub const BOUNDARY_HEIGHT_M: f64 = 6.0;
/// Metres between the cross-sections along a side (the land's grid spacing, so the
/// wall follows every row of ground the land has).
pub const BOUNDARY_WALL_STEP_M: f64 = LAND_SPACING_M;
/// How far inside the land's bounding box the wall's outer face stands, metres. The
/// land's outer rows are staggered by half a spacing, so one spacing keeps the whole
/// wall on built ground.
pub const BOUNDARY_INSET_M: f64 = LAND_SPACING_M;

/// The land must sink past the wall by at least the wall's height (T-217).
const _: () = assert!(crate::ground::LAND_SKIRT_DROP_M >= BOUNDARY_HEIGHT_M);

/// How many straight walls close the boundary: one per side of the land's box.
pub const BOUNDARY_SIDES: usize = 4;

/// The land's playable box in plan metres: `(min x, min y, max x, max y)`, or `None`
/// for a land with no vertices. The land's own box less its falling skirt (T-217),
/// which runs on past the wall.
fn bounds(land: &GroundMesh) -> Option<PlanBox> {
    // Step 1: widen a box over every vertex.
    let all: Option<PlanBox> = land.vertices.iter().fold(None, |acc, v| {
        Some(acc.map_or((v.x, v.y, v.x, v.y), |(x0, y0, x1, y1)| {
            (x0.min(v.x), y0.min(v.y), x1.max(v.x), y1.max(v.y))
        }))
    });
    // Step 2: take the skirt off every side.
    all.map(|(x0, y0, x1, y1)| {
        (
            x0 + LAND_SKIRT_M,
            y0 + LAND_SKIRT_M,
            x1 - LAND_SKIRT_M,
            y1 - LAND_SKIRT_M,
        )
    })
}

/// One straight side: cross-sections from `from` to `to` (plan points of the wall's
/// road-facing face), the far face lying `outward` (a unit plan vector) beyond it.
fn side(from: (f64, f64), to: (f64, f64), outward: (f64, f64)) -> WallBuild {
    // Step 1: how many steps cover the side, at least one.
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let length = dx.hypot(dy);
    let steps = (length / BOUNDARY_WALL_STEP_M).ceil().max(1.0) as usize;
    let thickness = BOUNDARY_KIND.thickness_m();
    // Step 2: the face's point and the far face's, each at ground level 0 (the
    // export stands them on the ground it built).
    let sections = (0..=steps)
        .map(|i| {
            let t = i as f64 / steps as f64;
            let (x, y) = (from.0 + dx * t, from.1 + dy * t);
            WallSection {
                near: to_world(x, y),
                far: to_world(x + outward.0 * thickness, y + outward.1 * thickness),
                along_m: length * t,
            }
        })
        .collect();
    WallBuild {
        kind: BOUNDARY_KIND,
        height_m: BOUNDARY_HEIGHT_M,
        sections,
        layers: 0,
        ad: false,
        // The land falls away past it, so the player never needs to see it (T-217).
        hidden: true,
    }
}

/// A box in plan metres: `(min x, min y, max x, max y)`.
pub type PlanBox = (f64, f64, f64, f64);

/// The four walls round `land`, each a [`WallBuild`]; none for an empty land.
#[must_use]
pub fn boundary_walls(land: &GroundMesh) -> Vec<WallBuild> {
    bounds(land).map_or_else(Vec::new, boundary_walls_in)
}

/// The four walls round the plan box `edge`, which is the land's edge.
#[must_use]
pub fn boundary_walls_in(edge: PlanBox) -> Vec<WallBuild> {
    let (x0, y0, x1, y1) = edge;
    // Step 1: the road-facing faces stand one thickness inside the outer inset line,
    // so the far faces end on it.
    let pull = BOUNDARY_INSET_M + BOUNDARY_KIND.thickness_m();
    let (west, east) = (x0 + pull, x1 - pull);
    let (south, north) = (y0 + pull, y1 - pull);
    // Step 2: extend each side past the corners by a thickness so they overlap.
    let over = BOUNDARY_KIND.thickness_m();
    vec![
        side((west - over, south), (east + over, south), (0.0, -1.0)),
        side((east, south - over), (east, north + over), (1.0, 0.0)),
        side((east + over, north), (west - over, north), (0.0, 1.0)),
        side((west, north + over), (west, south - over), (-1.0, 0.0)),
    ]
}

#[cfg(test)]
mod tests;
