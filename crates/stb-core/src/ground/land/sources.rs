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
use crate::terrain::{Overpasses, RoadSample};
use crate::track::{Centreline, Frame};

/// The outline vertex for world point `p` (plan north is `-z`).
fn vertex(p: Vec3) -> GroundVertex {
    GroundVertex {
        x: p.x,
        y: -p.z,
        height_m: p.y,
    }
}

/// Where the ground starts beside a road, one point per frame: the kerbs' outer edge
/// as the kerb meshes build it (the road edge plus the kerb's width, outward), or the
/// road edge where there is no kerb. `left` picks the left side.
pub(super) fn outer_edge(frames: &[Frame], kerbs: &KerbBands, left: bool) -> Vec<GroundVertex> {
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
pub(super) fn across(frame: &Frame, strips: usize, from_left: bool) -> Vec<GroundVertex> {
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
pub(super) fn plans(vertices: &[GroundVertex]) -> Vec<PlanPoint> {
    vertices.iter().map(GroundVertex::plan).collect()
}

impl LandSources {
    /// Adds a closed circuit's road with its `kerbs` (measured along `road`'s lap):
    /// each side's outer edge loop is a seam, and the two loops together are one hole
    /// (inside exactly one loop is on the road or a kerb). Where the road passes over
    /// itself (T-129), the bridge deck is neither: see [`Self::add_bridged`].
    pub fn add_circuit(&mut self, road: &Centreline, kerbs: &KerbBands) {
        let frames = road.frames();
        let (left, right) = (
            outer_edge(frames, kerbs, true),
            outer_edge(frames, kerbs, false),
        );
        let mut samples: Vec<RoadSample> = frames.iter().map(RoadSample::from_frame).collect();
        samples.extend(samples.first().copied());
        let overpasses = Overpasses::find(&samples);
        if overpasses.any() {
            self.add_bridged(&left, &right, &overpasses);
            return;
        }
        let mut rings = Vec::new();
        for ring in [left, right] {
            rings.push(plans(&ring));
            // The seam closes back to its first vertex.
            let mut seam = ring.clone();
            seam.extend(ring.first().copied());
            self.seams.push(seam);
        }
        self.holes.push(rings);
    }

    /// Adds a circuit whose outer edges are `left` and `right` and whose bridge decks
    /// are `overpasses` (T-129): each stretch on the ground has its two edges as seams
    /// and its outline as a hole; each deck, with the frame on the ground either side,
    /// goes to [`LandSources::decks`] for the land to pass under.
    fn add_bridged(
        &mut self,
        left: &[GroundVertex],
        right: &[GroundVertex],
        overpasses: &Overpasses,
    ) {
        // Frames `first` and on, `count` of them, round the loop.
        let n = left.len();
        let pick = |ring: &[GroundVertex], first: usize, count: usize| -> Vec<GroundVertex> {
            (0..count).map(|k| ring[(first + k) % n]).collect()
        };
        for (first, count) in overpasses.runs(false) {
            let (l, r) = (pick(left, first, count), pick(right, first, count));
            let mut outline = plans(&l);
            outline.extend(plans(&r).into_iter().rev());
            self.holes.push(vec![outline]);
            self.seams.extend([l, r]);
        }
        for (first, count) in overpasses.runs(true) {
            let (l, r) = (
                pick(left, first + n - 1, count + 2),
                pick(right, first + n - 1, count + 2),
            );
            self.decks
                .push(l.into_iter().zip(r).map(|(a, b)| [a, b]).collect());
        }
    }

    /// Adds the drivable areas: the outside of `mesh` (the solved areas) is a seam,
    /// except where it runs along the road (the areas' seams, already met by the road
    /// edge), and each outline is a hole of its own.
    pub fn add_areas(&mut self, mesh: &GroundMesh, outlines: &[AreaOutline]) {
        self.add_areas_beside(mesh, outlines, &[]);
    }

    /// [`Self::add_areas`] for areas cut out of a road whose seams are `roads` (the pit
    /// lane's stretches on the ground, T-212): an edge of the areas along one of those is
    /// the road's own seam, already added, so it is not added again.
    pub fn add_areas_beside(
        &mut self,
        mesh: &GroundMesh,
        outlines: &[AreaOutline],
        roads: &[Vec<GroundVertex>],
    ) {
        // The areas' road seams, by exact position (the mesh copies outline vertices).
        let on_road: HashSet<(u64, u64)> = outlines
            .iter()
            .flat_map(|o| o.seam.iter())
            .map(|v| (v.x.to_bits(), v.y.to_bits()))
            .collect();
        let key = |i: usize| (mesh.vertices[i].x.to_bits(), mesh.vertices[i].y.to_bits());
        for [a, b] in outside_edges(mesh) {
            let on_edge = on_road.contains(&key(a)) && on_road.contains(&key(b));
            let (va, vb) = (mesh.vertices[a], mesh.vertices[b]);
            if !on_edge && !along::along_any_chain(va, vb, roads) {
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

mod along;
mod open;

pub use open::{open_road_rings, open_road_seams};

#[cfg(test)]
mod tests;
