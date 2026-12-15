//! Making the terrain meet the road: level under the road and its shoulders,
//! then blend smoothly back into the natural ground (ENV-1 "always meets the track").

use std::ops::RangeInclusive;

use super::blend::{
    BlendAccumulator, BlendSpec, DEFAULT_BLEND_M, DEFAULT_MAX_BLEND_M, DEFAULT_MAX_SLOPE,
    DEFAULT_SHOULDER_M,
};
use super::{GridSpec, Heightfield};
use crate::math::Vec3;
use crate::surface::CrossProfile;
use crate::track::Frame;

/// One point on the road's centre line, in world metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RoadSample {
    /// Centre of the road surface (Y is the road's height there).
    pub position: Vec3,
    /// Half the road's width at this point, metres.
    pub half_width_m: f64,
    /// Rise per metre across the road towards its left (banking), as on [`Frame`].
    /// Beyond the edges the ground meets the nearer edge's height.
    pub cross_slope: f64,
    /// The road's cross-section on top of the banking, zero at the centre, as on [`Frame`].
    pub profile: CrossProfile,
}

impl RoadSample {
    /// The sample for a road frame: its centre, its mean half-width, its banking and its profile.
    #[must_use]
    pub fn from_frame(frame: &Frame) -> Self {
        Self {
            position: frame.position,
            half_width_m: frame.width() / 2.0,
            cross_slope: frame.cross_slope,
            profile: frame.profile,
        }
    }
}

/// How the ground meets the road.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConformSpec {
    /// Ground beyond the road edge kept at road height, metres.
    pub shoulder_m: f64,
    /// Narrowest distance past the shoulder over which the ground blends back to its own
    /// height, metres.
    pub blend_m: f64,
    /// Widest that distance may grow beside a road far above or below the ground, metres.
    pub max_blend_m: f64,
    /// Steepest embankment grade (rise over run); zero or less keeps the blend at `blend_m`.
    pub max_slope: f64,
    /// How far the ground sits under the road surface, so the two never flicker
    /// through each other in the viewport, metres.
    pub sink_m: f64,
}

impl Default for ConformSpec {
    /// A 2 m shoulder, a 20 m blend that widens up to 100 m to keep within a 0.6 grade,
    /// and the ground 5 cm under the road.
    fn default() -> Self {
        Self {
            shoulder_m: DEFAULT_SHOULDER_M,
            blend_m: DEFAULT_BLEND_M,
            max_blend_m: DEFAULT_MAX_BLEND_M,
            max_slope: DEFAULT_MAX_SLOPE,
            sink_m: 0.05,
        }
    }
}

impl ConformSpec {
    /// The blend's settings for the road's edges.
    fn blend(&self) -> BlendSpec {
        // The widest blend is capped, so a careless setting cannot make the search huge.
        BlendSpec {
            shoulder_m: self.shoulder_m,
            blend_m: self.blend_m,
            max_blend_m: self.max_blend_m,
            max_slope: self.max_slope,
        }
        .capped()
    }
}

/// Allowance for a road edge's height beyond its centre's, besides banking, metres
/// (the cross-section profile's rise), for working out how far a segment reaches.
const EDGE_PROFILE_ALLOWANCE_M: f64 = 1.0;

/// How far past its edge a road segment can affect the ground, metres: the blend's reach
/// for the segment's edge heights over the natural ground's `natural` (low, high) range.
fn segment_reach_m(blend: &BlendSpec, a: &RoadSample, b: &RoadSample, natural: (f64, f64)) -> f64 {
    let slope = a.cross_slope.abs().max(b.cross_slope.abs());
    let spread = a.half_width_m.max(b.half_width_m) * slope + EDGE_PROFILE_ALLOWANCE_M;
    let low = a.position.y.min(b.position.y) - spread;
    let high = a.position.y.max(b.position.y) + spread;
    blend.reach_for((low, high), natural)
}

/// The closest road found so far for one node.
#[derive(Debug, Clone, Copy)]
struct Nearest {
    /// Horizontal distance beyond the road edge (negative on the road), metres.
    beyond_edge_m: f64,
    /// Road height at the closest point, metres.
    road_height_m: f64,
    /// Horizontal distance to the road's centre line, metres.
    centre_distance_m: f64,
    /// Index of the road segment this is the closest point on.
    segment: usize,
}

/// What the road does to one node: the road it lies on or nearest to, and the blend
/// of every road edge near it.
#[derive(Debug, Clone, Copy, Default)]
struct Cover {
    /// The closest road found so far.
    nearest: Option<Nearest>,
    /// Every road edge beside the node, blended (used when the node is off the road).
    blend: BlendAccumulator,
}

/// Levels and blends the ground along the road polyline `samples` (consecutive
/// samples form segments; repeat the first sample at the end for a closed loop).
/// Ground farther than `shoulder_m + blend_m` from the road is untouched.
pub fn conform_to_road(hf: &mut Heightfield, samples: &[RoadSample], spec: &ConformSpec) {
    // Find what covers each node, then set its height from that.
    let covers = cover_nodes(hf, samples, spec);
    let blend = spec.blend();
    let cols = hf.spec().cols;
    for (i, cover) in covers.iter().enumerate() {
        let Some(n) = cover.nearest else { continue };
        let (col, row) = (i % cols, i / cols);
        let natural = hf.height(col, row);
        if n.beyond_edge_m <= 0.0 {
            // On the road: the road's own height, just under its surface.
            hf.set_height(col, row, n.road_height_m - spec.sink_m);
        } else {
            // Beside it: the natural ground blended into every road edge near it.
            hf.set_height(col, row, cover.blend.height(&blend, natural));
        }
    }
}

/// For every node, the nearest road segment within the blend's reach of the road edge
/// and the blend of every segment edge near it. Visits only the nodes in each
/// segment's padded bounding box.
fn cover_nodes(hf: &Heightfield, samples: &[RoadSample], conform: &ConformSpec) -> Vec<Cover> {
    let spec = *hf.spec();
    let blend = conform.blend();
    let natural = hf.height_range();
    let mut best: Vec<Cover> = vec![Cover::default(); spec.cols * spec.rows];
    // A loop repeats its first sample at the end, so its last segment meets its first.
    let ring = Ring {
        segments: samples.len().saturating_sub(1),
        closed: samples.len() > 2 && samples[0].position == samples[samples.len() - 1].position,
    };
    for (segment, pair) in samples.windows(2).enumerate() {
        let (a, b) = (pair[0], pair[1]);
        let reach_m = segment_reach_m(&blend, &a, &b, natural);
        let pad = a.half_width_m.max(b.half_width_m) + reach_m;
        let lo = [
            a.position.x.min(b.position.x) - pad,
            a.position.z.min(b.position.z) - pad,
        ];
        let hi = [
            a.position.x.max(b.position.x) + pad,
            a.position.z.max(b.position.z) + pad,
        ];
        let Some((cols, rows)) = node_box(&spec, lo, hi) else {
            continue;
        };
        for row in rows {
            for col in cols.clone() {
                let p = hf.node_position(col, row);
                let found = segment_distance(&a, &b, p.x, p.z, segment);
                if found.beyond_edge_m > reach_m {
                    continue;
                }
                let slot = &mut best[row * spec.cols + col];
                if found.beyond_edge_m > 0.0 {
                    // The edge pulls the ground towards the road's height (just under it).
                    let seam_height = found.road_height_m - conform.sink_m;
                    slot.blend.add(
                        &blend,
                        found.beyond_edge_m,
                        seam_height,
                        hf.height(col, row),
                    );
                }
                if slot.nearest.is_none_or(|s| closer(&found, &s, ring)) {
                    slot.nearest = Some(found);
                }
            }
        }
    }
    best
}

/// How the road's segments join up, for telling a bend of one road from a crossing.
#[derive(Debug, Clone, Copy)]
struct Ring {
    /// Number of segments.
    segments: usize,
    /// Whether the last segment meets the first (a closed loop).
    closed: bool,
}

impl Ring {
    /// Whether segments `a` and `b` are the same or neighbours along the road.
    fn neighbours(self, a: usize, b: usize) -> bool {
        let gap = a.abs_diff(b);
        gap <= 1 || (self.closed && gap + 1 == self.segments)
    }
}

/// Whether `found` should replace `best` as a node's road: the nearer road wins,
/// except where both cover the node. Neighbouring segments of one road cover a node
/// near their joint; the nearer centre wins there, because on a steep road the
/// lower neighbour would pull the ground well below the surface. Where two stretches
/// that are not neighbours cover it (a crossing), the lower road wins so the ground
/// passes under the bridge rather than up to its deck.
fn closer(found: &Nearest, best: &Nearest, ring: Ring) -> bool {
    // Both on top of the node: a bend of one road, or a crossing.
    if found.beyond_edge_m <= 0.0 && best.beyond_edge_m <= 0.0 {
        if ring.neighbours(found.segment, best.segment) {
            return found.centre_distance_m < best.centre_distance_m;
        }
        return found.road_height_m < best.road_height_m;
    }
    found.beyond_edge_m < best.beyond_edge_m
}

/// The node columns and rows inside the world box `lo`..`hi` (X, Z), or `None`
/// when the box misses the grid.
fn node_box(
    spec: &GridSpec,
    lo: [f64; 2],
    hi: [f64; 2],
) -> Option<(RangeInclusive<usize>, RangeInclusive<usize>)> {
    // The first node at or after each low edge to the last at or before each high edge, on the grid.
    let (c0, r0) = spec.to_grid(lo[0], lo[1]);
    let (c1, r1) = spec.to_grid(hi[0], hi[1]);
    let span = |a: f64, b: f64, n: usize| {
        let last = (n - 1) as f64;
        (b >= 0.0 && a <= last).then(|| a.ceil().max(0.0) as usize..=b.floor().min(last) as usize)
    };
    Some((span(c0, c1, spec.cols)?, span(r0, r1, spec.rows)?))
}

/// Distance from ground point `gx`, `gz` to the road between `a` and `b`, beyond
/// the road edge, with the road height at the closest point.
fn segment_distance(a: &RoadSample, b: &RoadSample, gx: f64, gz: f64, segment: usize) -> Nearest {
    // Project onto the segment in the ground plane, clamped to its ends.
    let (dx, dz) = (b.position.x - a.position.x, b.position.z - a.position.z);
    let len2 = dx * dx + dz * dz;
    let along = if len2 > 0.0 {
        (((gx - a.position.x) * dx + (gz - a.position.z) * dz) / len2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    // Interpolate the road's centre height, width and banking at that point.
    let cx = a.position.x + dx * along;
    let cz = a.position.z + dz * along;
    let lerp = |p: f64, q: f64| p + (q - p) * along;
    let half = lerp(a.half_width_m, b.half_width_m);
    let centre = lerp(a.position.y, b.position.y);
    let slope = lerp(a.cross_slope, b.cross_slope);
    let profile = a.profile.lerp(&b.profile, along);
    // Offset towards the road's left (`UP × forward` is (z, 0, -x) for a heading (x, 0, z)),
    // with the banking and profile held at the edge beyond it.
    let len = len2.sqrt();
    let lateral = if len > 0.0 {
        ((gx - cx) * dz - (gz - cz) * dx) / len
    } else {
        0.0
    };
    let on_road = lateral.clamp(-half, half);
    let centre_distance_m = (gx - cx).hypot(gz - cz);
    Nearest {
        beyond_edge_m: centre_distance_m - half,
        road_height_m: centre + slope * on_road + profile.height_at(on_road, half, half),
        centre_distance_m,
        segment,
    }
}

#[cfg(test)]
mod embankment_tests;
#[cfg(test)]
mod steep_tests;
#[cfg(test)]
mod tests;
