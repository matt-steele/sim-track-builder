//! A wall's footprint on the ground: cross-sections along its stretch, each with
//! the point on its road-facing face and the point on its far face, in the AC1
//! world (Y up). The heights here are the road edge's, a first guess the scene
//! replaces with the ground actually built under each point.

use super::span::{WallFit, on_lap};
use super::spec::Wall;
use crate::layout::{Layout, offset_point, to_world};
use crate::math::Vec3;

/// Most a wall's cross-sections may be apart along the centreline, metres. Short
/// enough that a wall follows a tight turn smoothly.
pub const WALL_STEP_M: f64 = 1.0;

/// One cross-section of a wall.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WallSection {
    /// The foot of the road-facing face, at the road edge's height.
    pub near: Vec3,
    /// The foot of the far face, at the road edge's height.
    pub far: Vec3,
    /// Distance along the wall's road-facing face from its start, metres (for textures).
    pub along_m: f64,
}

/// The cross-sections of `wall`, which lies as `fit` on `layout`. `edge_height(s)`
/// is the height of the wall's road edge at centreline distance `s` (on the lap).
/// `clear_m(s)` is how far beyond the road edge the wall's side is already taken up
/// at `s` (by a kerb, T-176): the wall never stands closer than that, whatever its
/// gap, so it never stands on a kerb.
#[must_use]
pub fn wall_sections(
    wall: &Wall,
    fit: &WallFit,
    layout: &Layout,
    edge_height: &dyn Fn(f64) -> f64,
    clear_m: &dyn Fn(f64) -> f64,
) -> Vec<WallSection> {
    let sign = wall.side.sign();
    let mut sections: Vec<WallSection> = Vec::new();
    for s in fit.span.distances(WALL_STEP_M.min(fit.span.length_m())) {
        // Step 1: the road edge here, and the wall's two faces beyond it.
        let s = on_lap(s, layout);
        let sample = layout.track_at(s);
        let near_m = sample.edge_m(wall.side) + fit.gap_at(s).max(clear_m(s));
        let far_m = near_m + wall.kind.thickness_m();
        let height = edge_height(s);
        let point = |lateral: f64| {
            let (x, y) = offset_point(&sample.pose, sign * lateral);
            to_world(x, y) + Vec3::new(0.0, height, 0.0)
        };
        let (near, far) = (point(near_m), point(far_m));
        // Step 2: the texture distance runs along the face actually seen.
        let along_m = sections
            .last()
            .map_or(0.0, |prev| prev.along_m + (near - prev.near).length());
        sections.push(WallSection { near, far, along_m });
    }
    sections
}

#[cfg(test)]
mod tests;
