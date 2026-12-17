//! Making the terrain meet the road: level under the road and its shoulders,
//! then blend smoothly back into the natural ground (ENV-1 "always meets the track").

use super::Heightfield;
use super::blend::{
    BlendSpec, DEFAULT_BLEND_M, DEFAULT_MAX_BLEND_M, DEFAULT_MAX_SLOPE, DEFAULT_SHOULDER_M,
};
use super::fill::{DEFAULT_GAP_FILL_M, facing};
use super::overpass::OVERPASS_CLEARANCE_M;
use super::shape::SeamShape;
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
    /// The hold and falloff of the land beside this sample, when the road was fitted to the
    /// terrain (T-228); `None` keeps the blend's own shoulder and width.
    pub shape: Option<SeamShape>,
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
            shape: None,
        }
    }

    /// This sample with the land beside it shaped by `shape`.
    #[must_use]
    pub fn with_shape(self, shape: Option<SeamShape>) -> Self {
        Self { shape, ..self }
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
    /// Widest gap between two stretches of road graded straight across, metres; zero
    /// lets the ground between them fall back towards its own height.
    pub gap_fill_m: f64,
    /// How far the ground sits under the road surface, so the two never flicker
    /// through each other in the viewport, metres.
    pub sink_m: f64,
}

impl Default for ConformSpec {
    /// A 2 m shoulder, a 20 m blend that widens up to 100 m to keep within a 0.6 grade,
    /// gaps up to 60 m between roads graded straight across, and the ground 5 cm under the road.
    fn default() -> Self {
        Self {
            shoulder_m: DEFAULT_SHOULDER_M,
            blend_m: DEFAULT_BLEND_M,
            max_blend_m: DEFAULT_MAX_BLEND_M,
            max_slope: DEFAULT_MAX_SLOPE,
            gap_fill_m: DEFAULT_GAP_FILL_M,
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
            gap_fill_m: self.gap_fill_m,
        }
        .capped()
    }
}

/// Allowance for a road edge's height beyond its centre's, besides banking, metres
/// (the cross-section profile's rise), for working out how far a segment reaches.
const EDGE_PROFILE_ALLOWANCE_M: f64 = 1.0;

/// How far past its edge a road segment's own blend can affect the ground, metres, for
/// the segment's edge heights over the natural ground's `natural` (low, high) range
/// (the gap fill sees the road's chords instead; see `road.rs`).
fn segment_reach_m(blend: &BlendSpec, a: &RoadSample, b: &RoadSample, natural: (f64, f64)) -> f64 {
    let slope = a.cross_slope.abs().max(b.cross_slope.abs());
    let spread = a.half_width_m.max(b.half_width_m) * slope + EDGE_PROFILE_ALLOWANCE_M;
    let low = a.position.y.min(b.position.y) - spread;
    let high = a.position.y.max(b.position.y) + spread;
    // A segment with its own hold and falloff reaches exactly that far (T-228).
    let shaped = [a.shape, b.shape]
        .into_iter()
        .flatten()
        .map(|s| s.reach_m());
    shaped
        .reduce(f64::max)
        .unwrap_or_else(|| blend.own_reach_for((low, high), natural))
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
    /// Unit plan vector (X, Z) from the node towards the closest centre-line point.
    toward: (f64, f64),
    /// Plan length of the road segment, metres.
    length_m: f64,
    /// How squarely the segment faces the node (see [`facing`]).
    facing: f64,
    /// Index of the road segment this is the closest point on.
    segment: usize,
    /// The hold and falloff beside the segment, if it has its own (T-228).
    shape: Option<SeamShape>,
    /// The rise per metre outward across the edge nearest the node (T-228).
    slope: f64,
}

/// The rise per metre away from the road beyond the edge nearest a node at `lateral` (positive
/// left): the banking `slope` plus the profile's own at that edge, signed outward.
fn outward_slope(slope: f64, profile: &CrossProfile, lateral: f64, half: f64) -> f64 {
    let edge = half.copysign(lateral);
    let rise_left = slope + profile.slope_at(edge, half, half);
    rise_left * lateral.signum()
}

/// Levels and blends the ground along the road polyline `samples` (consecutive
/// samples form segments; repeat the first sample at the end for a closed loop).
/// Ground beyond every segment's reach is untouched. Where the road passes over
/// itself, the bridge deck shapes no ground and the ground stays clear under it (T-129).
///
/// Each node's new height depends only on its own natural height and the road, so
/// the rows are split into bands worked on side by side on up to
/// [`std::thread::available_parallelism`] threads (T-183), which end before this
/// returns. The result is the same as working node by node.
///
/// # Panics
/// Only if working out a node panics; the panic is carried to the caller.
pub fn conform_to_road(hf: &mut Heightfield, samples: &[RoadSample], spec: &ConformSpec) {
    conform_to_roads(hf, &[samples], spec);
}

/// [`conform_to_road`] for several roads at once (T-182): the main road and the others
/// the export's land also meets, such as a pit lane's stretches on the ground and the edges
/// of drivable areas (a chain of zero-width samples is a seam). Each chain is an open line
/// (repeat the first sample at the end for a loop); the ground meets every one, and the gap
/// fill grades evenly between them, as the export's land does.
///
/// # Panics
/// Only if working out a node panics; the panic is carried to the caller.
pub fn conform_to_roads(hf: &mut Heightfield, chains: &[&[RoadSample]], spec: &ConformSpec) {
    // Index every chain's segments by block once; every band reads the same indexes.
    let blend = spec.blend();
    let roads: Vec<Road> = chains
        .iter()
        .filter(|c| !c.is_empty())
        .map(|c| Road::new(hf.spec(), c, &blend, hf.height_range()))
        .collect();
    let rows = hf.spec().rows;
    let threads = std::thread::available_parallelism()
        .map_or(1, std::num::NonZero::get)
        .clamp(1, rows.max(1));
    let band = rows.div_ceil(threads).max(1);
    let source: &Heightfield = hf;
    let bands: Vec<Vec<(usize, usize, f64)>> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..rows)
            .step_by(band)
            .map(|first| {
                let (roads, blend) = (&roads, &blend);
                scope.spawn(move || {
                    conformed_rows(source, roads, blend, spec, first..(first + band).min(rows))
                })
            })
            .collect();
        workers
            .into_iter()
            .map(|w| match w.join() {
                Ok(rows) => rows,
                Err(panic) => std::panic::resume_unwind(panic),
            })
            .collect()
    });
    // Write the new heights once every band has read the natural ground.
    for (col, row, height) in bands.into_iter().flatten() {
        hf.set_height(col, row, height);
    }
}

/// The new heights of the nodes in `rows` of `hf` that `road` reaches, as
/// `(col, row, height)`: on the road, the road's own height just under its surface;
/// beside it, the natural ground blended into every road edge near it.
fn conformed_rows(
    hf: &Heightfield,
    roads: &[Road<'_>],
    blend: &BlendSpec,
    spec: &ConformSpec,
    rows: std::ops::Range<usize>,
) -> Vec<(usize, usize, f64)> {
    let cols = hf.spec().cols;
    let mut out = Vec::new();
    for row in rows {
        for col in 0..cols {
            if !roads.iter().any(|r| r.reaches(col, row)) {
                continue;
            }
            let ground = hf.height(col, row);
            let p = hf.node_position(col, row);
            // Every road adds to one cover, so the closest wins and the edges blend together.
            let mut cover = Cover::default();
            for road in roads {
                road.cover_into(&mut cover, p, (col, row), ground, blend, spec.sink_m);
            }
            let height = match cover.nearest {
                // On the road: the road's own height, just under its surface.
                Some(n) if n.beyond_edge_m <= 0.0 => n.road_height_m - spec.sink_m,
                // Beside it: the natural ground blended into every road edge near it
                // (unchanged when nothing reached the node).
                _ => cover.blend.height(blend, ground),
            };
            // Under a bridge deck (T-129).
            let deck = roads
                .iter()
                .filter_map(|r| r.deck_over(p, (col, row)))
                .min_by(f64::total_cmp);
            out.push((
                col,
                row,
                deck.map_or(height, |deck| under_deck(height, deck, spec.sink_m)),
            ));
        }
    }
    out
}

/// The ground's height under a bridge deck at `deck_m`, where it would be at
/// `ground_m`: unchanged where it is at least [`OVERPASS_CLEARANCE_M`] below the deck,
/// otherwise it meets the deck as it would any road, `sink_m` under it (as where the
/// ground near a bridge's end, or beside a deck at grade, is that high).
pub(super) fn under_deck(ground_m: f64, deck_m: f64, sink_m: f64) -> f64 {
    if ground_m > deck_m - OVERPASS_CLEARANCE_M {
        deck_m - sink_m
    } else {
        ground_m
    }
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
    let toward = if centre_distance_m > 0.0 {
        ((cx - gx) / centre_distance_m, (cz - gz) / centre_distance_m)
    } else {
        (0.0, 0.0)
    };
    Nearest {
        beyond_edge_m: centre_distance_m - half,
        road_height_m: centre + slope * on_road + profile.height_at(on_road, half, half),
        centre_distance_m,
        toward,
        length_m: len,
        facing: facing((dx, dz), toward),
        segment,
        shape: a.shape,
        slope: outward_slope(slope, &profile, lateral, half),
    }
}

mod index;
mod road;

use road::{Cover, Road};
#[cfg(test)]
use road::{Ring, closer};

#[cfg(test)]
mod embankment_tests;
#[cfg(test)]
mod gap_tests;
#[cfg(test)]
mod roads_tests;
#[cfg(test)]
mod shape_tests;
#[cfg(test)]
mod steep_tests;
#[cfg(test)]
mod tests;
