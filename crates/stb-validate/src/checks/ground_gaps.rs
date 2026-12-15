//! The ground has no gaps: wherever a collision mesh ends with more ground just past
//! its edge, that ground is at the same height, so the road, the runoff and the land
//! meet with nothing for a wheel to drop into or catch on.
//!
//! An open edge is a triangle edge no other triangle shares. Most are fine: the
//! outer border of the land has nothing past it, and a T-junction (one mesh's long
//! edge against another's short ones, as where runoff meets the road) has ground at
//! the very same height just past it. So each open edge is probed a hair beyond its
//! middle, and only ground there at a different height (up to [`MAX_STEP_M`], beyond
//! which it is another level, such as a road under a bridge) counts as a gap.

use std::collections::HashMap;

use stb_core::math::Vec3;

use super::parsed_kn5s;
use crate::check::{Check, Finding, Severity};
use crate::road_surface::RoadSurface;
use crate::track::TrackFolder;

/// Ground closer in height than this past an open edge meets it, metres.
pub const GAP_TOLERANCE_M: f64 = 0.05;
/// Ground further above or below than this is another level, not a gap, metres.
pub const MAX_STEP_M: f64 = 1.0;
/// How far past the middle of an open edge the probe looks, metres.
const PROBE_M: f64 = 0.02;
/// Least upward share of a triangle's normal for it to be ground; steeper ones are walls.
const MIN_UP: f64 = 0.25;
/// Corners closer than this are one point when matching shared edges, metres.
const WELD_M: f64 = 1e-3;
/// Shortest edge on the ground that has a direction to probe across, metres.
const MIN_EDGE_M: f64 = 1e-6;

/// Checks the collision meshes meet with no gaps or steps.
pub struct GroundGaps;

impl Check for GroundGaps {
    fn id(&self) -> &'static str {
        "ground-gaps"
    }

    fn description(&self) -> &'static str {
        "the road, runoff and land meet with no gaps or steps"
    }

    fn run(&self, track: &TrackFolder) -> Vec<Finding> {
        // Models that fail to parse are the kn5 check's to report.
        let ground = RoadSurface::ground_from_kn5s(parsed_kn5s(track).map(|(_, k)| k));
        let gaps = find_gaps(&ground);
        report(&gaps).into_iter().collect()
    }
}

/// A place where ground past an open edge is at another height.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Gap {
    /// The middle of the open edge.
    at: Vec3,
    /// How far above or below the edge the ground past it is, metres.
    step_m: f64,
}

/// An open edge: its two ends and the third corner of its triangle.
type OpenEdge = (Vec3, Vec3, Vec3);

/// A corner snapped to [`WELD_M`] steps, so shared edges match exactly.
type Key = (i64, i64, i64);

/// Every gap in `ground`.
fn find_gaps(ground: &RoadSurface) -> Vec<Gap> {
    open_edges(ground.triangles())
        .into_iter()
        .filter_map(|edge| probe(ground, edge))
        .collect()
}

/// The edges of ground (not wall) triangles that no other ground triangle shares.
fn open_edges(triangles: &[[Vec3; 3]]) -> Vec<OpenEdge> {
    // Count each edge by its snapped ends, in either direction, keeping the last user.
    let mut uses: HashMap<(Key, Key), (usize, OpenEdge)> = HashMap::new();
    for tri in triangles.iter().filter(|t| is_floor(t)) {
        for k in 0..3 {
            let (a, b, opposite) = (tri[k], tri[(k + 1) % 3], tri[(k + 2) % 3]);
            let (ka, kb) = (key(a), key(b));
            let id = if ka < kb { (ka, kb) } else { (kb, ka) };
            let entry = uses.entry(id).or_insert((0, (a, b, opposite)));
            entry.0 += 1;
        }
    }
    uses.into_values()
        .filter(|(count, _)| *count == 1)
        .map(|(_, edge)| edge)
        .collect()
}

/// Whether a triangle faces up (or down) enough to be ground rather than a wall.
fn is_floor(tri: &[Vec3; 3]) -> bool {
    // The normal's vertical share; a degenerate triangle has no normal and is skipped.
    let normal = (tri[1] - tri[0]).cross(tri[2] - tri[0]);
    let length = normal.length();
    length > 0.0 && normal.y.abs() >= MIN_UP * length
}

/// `p` snapped to [`WELD_M`] steps.
fn key(p: Vec3) -> Key {
    // Truncation to whole steps is the point; track coordinates fit easily.
    let snap = |v: f64| (v / WELD_M).round() as i64;
    (snap(p.x), snap(p.y), snap(p.z))
}

/// The gap past an open edge, or `None` when nothing is there (a border), the ground
/// there meets it, or the ground there is another level.
fn probe(ground: &RoadSurface, (a, b, opposite): OpenEdge) -> Option<Gap> {
    // Step across the edge on the ground, away from its own triangle.
    let mid = a.lerp(b, 0.5);
    let (dx, dz) = (b.x - a.x, b.z - a.z);
    let run = dx.hypot(dz);
    if run < MIN_EDGE_M {
        return None;
    }
    let (mut nx, mut nz) = (-dz / run, dx / run);
    if nx * (opposite.x - mid.x) + nz * (opposite.z - mid.z) > 0.0 {
        (nx, nz) = (-nx, -nz);
    }
    // The nearest ground in height past the edge decides.
    let step_m = ground
        .heights_at(mid.x + nx * PROBE_M, mid.z + nz * PROBE_M)
        .into_iter()
        .map(|h| (h - mid.y).abs())
        .min_by(f64::total_cmp)?;
    (step_m > GAP_TOLERANCE_M && step_m <= MAX_STEP_M).then_some(Gap { at: mid, step_m })
}

/// One error for all the gaps, naming how many, the biggest and where it is.
fn report(gaps: &[Gap]) -> Option<Finding> {
    let worst = gaps.iter().max_by(|a, b| a.step_m.total_cmp(&b.step_m))?;
    Some(Finding::new(
        Severity::Error,
        None,
        format!(
            "the ground has {} gap(s) where meshes don't meet, up to {:.2} m (near x {:.1}, z {:.1}); \
             wheels can catch or drop through",
            gaps.len(),
            worst.step_m,
            worst.at.x,
            worst.at.z
        ),
    ))
}

#[cfg(test)]
mod tests;
