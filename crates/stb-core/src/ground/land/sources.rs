//! Gathering what the land must meet from the built road, kerbs, pit lane and areas.
//! Each seam uses exactly the vertices its own mesh is built from (the road ribbon's
//! edge points, or the kerb's outer edge points where there is a kerb, and the area
//! mesh's outer boundary), so the land shares them and the ground is watertight.

use std::collections::{HashMap, HashSet};

use super::LandSources;
use crate::ground::{AreaOutline, GroundMesh, GroundVertex};
use crate::kerb::KerbBands;
use crate::layout::PlanPoint;
use crate::math::Vec3;
use crate::pit::Side;
use crate::track::{Centreline, Frame};

/// The outline vertex for world point `p` (plan north is `-z`).
fn vertex(p: Vec3) -> GroundVertex {
    GroundVertex {
        x: p.x,
        y: -p.z,
        height_m: p.y,
    }
}

/// A road edge's points, as the road ribbon builds them: `left` picks the left edge.
fn edge(frames: &[Frame], left: bool) -> Vec<GroundVertex> {
    outer_edge(frames, &KerbBands::default(), left)
}

/// Where the ground starts beside a road, one point per frame: the kerbs' outer edge
/// as the kerb meshes build it (the road edge plus the kerb's width, outward), or the
/// road edge where there is no kerb. `left` picks the left side.
fn outer_edge(frames: &[Frame], kerbs: &KerbBands, left: bool) -> Vec<GroundVertex> {
    frames
        .iter()
        .map(|f| {
            // The same sums the kerb mesh makes for its outer column, so they match exactly.
            let lateral = if left {
                f.half_width_left + kerbs.width_at(Side::Left, f.distance)
            } else {
                -f.half_width_right - kerbs.width_at(Side::Right, f.distance)
            };
            vertex(f.ground_point(lateral))
        })
        .collect()
}

/// The inner column vertices across `frame` for a ribbon of `strips` strips, as the
/// ribbon spaces them: from the left edge to the right when `from_left`, else back.
fn across(frame: &Frame, strips: usize, from_left: bool) -> Vec<GroundVertex> {
    // Columns run from the right edge (low) to the left edge (high); the edges are left out.
    let (low, high) = (-frame.half_width_right, frame.half_width_left);
    let mut inner: Vec<GroundVertex> = (1..strips)
        .map(|c| vertex(frame.ground_point(low + (high - low) * c as f64 / strips as f64)))
        .collect();
    if from_left {
        inner.reverse();
    }
    inner
}

/// The plan positions of `vertices`.
fn plans(vertices: &[GroundVertex]) -> Vec<PlanPoint> {
    vertices.iter().map(GroundVertex::plan).collect()
}

impl LandSources {
    /// Adds a closed circuit's road with its `kerbs` (measured along `road`'s lap):
    /// each side's outer edge loop is a seam, and the two loops together are one hole
    /// (inside exactly one loop is on the road or a kerb).
    pub fn add_circuit(&mut self, road: &Centreline, kerbs: &KerbBands) {
        let mut rings = Vec::new();
        for left in [true, false] {
            let ring = outer_edge(road.frames(), kerbs, left);
            rings.push(plans(&ring));
            // The seam closes back to its first vertex.
            let mut seam = ring.clone();
            seam.extend(ring.first().copied());
            self.seams.push(seam);
        }
        self.holes.push(rings);
    }

    /// Adds an open road (the pit lane) built with `strips` strips across: its outline
    /// (left edge, the end across, the right edge back, the start across) is one seam
    /// and one hole. The ends carry the ribbon's own column vertices.
    pub fn add_open_road(&mut self, lane: &Centreline, strips: usize) {
        let frames = lane.frames();
        let mut ring = edge(frames, true);
        ring.extend(
            frames
                .last()
                .map(|f| across(f, strips, true))
                .unwrap_or_default(),
        );
        ring.extend(edge(frames, false).into_iter().rev());
        ring.extend(
            frames
                .first()
                .map(|f| across(f, strips, false))
                .unwrap_or_default(),
        );
        self.holes.push(vec![plans(&ring)]);
        let mut seam = ring.clone();
        seam.extend(ring.first().copied());
        self.seams.push(seam);
    }

    /// Adds the drivable areas: the outside of `mesh` (the solved areas) is a seam,
    /// except where it runs along the road (the areas' seams, already met by the road
    /// edge), and each outline is a hole of its own.
    pub fn add_areas(&mut self, mesh: &GroundMesh, outlines: &[AreaOutline]) {
        // The areas' road seams, by exact position (the mesh copies outline vertices).
        let on_road: HashSet<(u64, u64)> = outlines
            .iter()
            .flat_map(|o| o.seam.iter())
            .map(|v| (v.x.to_bits(), v.y.to_bits()))
            .collect();
        let key = |i: usize| (mesh.vertices[i].x.to_bits(), mesh.vertices[i].y.to_bits());
        for [a, b] in outside_edges(mesh) {
            if !(on_road.contains(&key(a)) && on_road.contains(&key(b))) {
                self.seams.push(vec![mesh.vertices[a], mesh.vertices[b]]);
            }
        }
        for o in outlines {
            self.holes.push(vec![plans(&o.ring())]);
        }
    }
}

/// The edges on the outside of `mesh` (used by one triangle only), in a stable order.
fn outside_edges(mesh: &GroundMesh) -> Vec<[usize; 2]> {
    // Count each undirected edge's uses, keeping the order edges were first seen.
    let mut uses: HashMap<(usize, usize), u32> = HashMap::new();
    let mut order = Vec::new();
    for tri in &mesh.triangles {
        for k in 0..3 {
            let (a, b) = (tri[k], tri[(k + 1) % 3]);
            let count = uses.entry((a.min(b), a.max(b))).or_default();
            if *count == 0 {
                order.push([a, b]);
            }
            *count += 1;
        }
    }
    order
        .into_iter()
        .filter(|[a, b]| uses[&((*a).min(*b), (*a).max(*b))] == 1)
        .collect()
}

#[cfg(test)]
mod tests;
