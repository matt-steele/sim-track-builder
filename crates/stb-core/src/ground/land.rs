//! The land mesh (ground model, L 2/4): the natural ground ([`Landform`]) round the
//! road, the pit lane and the drivable areas, out to a margin past them all. It
//! replaces the fixed grass bands.
//!
//! The land is worked out last, so it meets everything before it exactly:
//! - Every seam (a road edge, the pit lane's outline, an area's outer boundary) is a
//!   chain of constraint edges in one constrained Delaunay triangulation, with the
//!   seam's own vertices and heights, so the land shares those vertices and there is
//!   no gap or lip. Where two seams cross, the new vertex takes the height along the
//!   seam inserted later (the road goes last, so it wins).
//! - A grid of points [`LAND_SPACING_M`] apart fills the rest, kept clear of the
//!   holes and of the seam vertices. Every other row is shifted half a spacing (a
//!   staggered grid), so no four points lie on one circle: a square grid's cells
//!   are all such ties, which sent each of the triangulation's in-circle tests down
//!   its slow exact path and made the land a third of a large export (T-029).
//! - A grid point's height is the natural ground blended into every seam near it:
//!   held at a seam's height out to a shoulder, then eased back over a width that grows
//!   with the seam's height above or below the ground, so a high road gets a gentle
//!   embankment (see [`seams::conform`] and [`crate::terrain::BlendSpec`]).
//! - Triangles inside a hole (road, pit lane, area) are left out.

mod decks;
mod edge;
mod error;
mod grid;
mod holes;
mod seams;
mod sources;

use std::collections::HashMap;

use spade::handles::FixedVertexHandle;
use spade::{ConstrainedDelaunayTriangulation, HasPosition, Point2, Triangulation};

use super::pslg::planar_graph_with;
use super::{GroundMesh, GroundVertex, Landform, SurfaceKind};
use crate::layout::PlanPoint;
use crate::terrain::{
    BlendSpec, DEFAULT_BLEND_M, DEFAULT_GAP_FILL_M, DEFAULT_MAX_BLEND_M, DEFAULT_MAX_SLOPE,
    DEFAULT_SHOULDER_M,
};

use decks::{END_TIE_SHARE, Shaping};
use grid::grid_nodes;
#[cfg(test)]
use grid::{grid_point, grid_range, grid_row, shaped_rows};

pub use decks::Deck;
pub use error::LandError;
pub use holes::HoleIndex;
pub use seams::{NearestSeam, SeamIndex, conform};
pub use sources::{open_road_rings, open_road_seams};

/// How far the land reaches past the road, pit lane and areas, metres.
pub const LAND_MARGIN_M: f64 = 100.0;
/// How far the land runs on past the playable box (where the boundary wall stands),
/// falling away, metres (T-217).
pub const LAND_SKIRT_M: f64 = 60.0;
/// How far the land has sunk by the end of the skirt, metres: the boundary wall's
/// height (6 m) and 2 m more, so past the wall the world visibly falls away by more
/// than the wall stands.
pub const LAND_SKIRT_DROP_M: f64 = 8.0;
/// Spacing of the land's grid points, metres: fine enough for a 10 m terrain point
/// and the blend, coarse enough that a large circuit stays a few hundred thousand vertices.
pub const LAND_SPACING_M: f64 = 4.0;
/// Land beyond a seam kept at the seam's height, metres (as the terrain conform step).
pub const LAND_SHOULDER_M: f64 = DEFAULT_SHOULDER_M;
/// Narrowest distance past the shoulder over which the land blends to its natural
/// height, metres (the design's `blendM`).
pub const LAND_BLEND_M: f64 = DEFAULT_BLEND_M;
/// Widest the blend may grow beside a road far above or below the natural ground, metres.
pub const LAND_MAX_BLEND_M: f64 = DEFAULT_MAX_BLEND_M;
/// Steepest embankment the land aims for (rise over run).
pub const LAND_MAX_SLOPE: f64 = DEFAULT_MAX_SLOPE;
/// Widest gap between two seams the land grades straight across, metres.
pub const LAND_GAP_FILL_M: f64 = DEFAULT_GAP_FILL_M;
/// Share of a spacing that odd grid rows are shifted east.
pub const ROW_SHIFT: f64 = 0.5;
/// Most grid nodes the land may have, which bounds memory and export time (a 8 km
/// square at the default spacing).
pub const MAX_LAND_NODES: usize = 4_000_000;

/// How the land is built.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LandSpec {
    /// How far past the seams the land reaches, metres.
    pub margin_m: f64,
    /// Grid point spacing, metres.
    pub spacing_m: f64,
    /// Width held at a seam's height, metres.
    pub shoulder_m: f64,
    /// Narrowest width of the blend back to the natural height, metres.
    pub blend_m: f64,
    /// Widest the blend may grow to keep the embankment gentle, metres.
    pub max_blend_m: f64,
    /// Steepest embankment grade (rise over run); zero or less keeps the blend at `blend_m`.
    pub max_slope: f64,
    /// Widest gap between two seams graded straight across, metres; zero turns it off.
    pub gap_fill_m: f64,
    /// Width of the falling skirt past the margin, metres; zero leaves the edge level.
    pub skirt_m: f64,
    /// How far the land has sunk by the skirt's end, metres.
    pub skirt_drop_m: f64,
}

impl Default for LandSpec {
    /// The named defaults above.
    fn default() -> Self {
        Self {
            margin_m: LAND_MARGIN_M,
            spacing_m: LAND_SPACING_M,
            shoulder_m: LAND_SHOULDER_M,
            blend_m: LAND_BLEND_M,
            max_blend_m: LAND_MAX_BLEND_M,
            max_slope: LAND_MAX_SLOPE,
            gap_fill_m: LAND_GAP_FILL_M,
            skirt_m: LAND_SKIRT_M,
            skirt_drop_m: LAND_SKIRT_DROP_M,
        }
    }
}

/// What the land has to meet and leave out.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LandSources {
    /// Chains of vertices the land meets exactly; consecutive vertices are joined
    /// (repeat the first at the end to close a ring). Later chains win where they cross.
    pub seams: Vec<Vec<GroundVertex>>,
    /// Places the land leaves out, each a set of rings under the even-odd rule.
    pub holes: Vec<Vec<Vec<PlanPoint>>>,
    /// Bridge decks the land passes under, kept clear below them (T-129).
    pub decks: Vec<Deck>,
}

/// A vertex in the land's triangulation.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Node {
    /// Plan position, metres.
    position: Point2<f64>,
    /// Height, metres.
    height_m: f64,
    /// Whether it lies on a seam (its height is the seam's).
    seam: bool,
}

impl HasPosition for Node {
    type Scalar = f64;

    /// The plan position.
    fn position(&self) -> Point2<f64> {
        self.position
    }
}

/// The triangulation the land is built in.
type Cdt = ConstrainedDelaunayTriangulation<Node>;

impl LandSpec {
    /// The blend's settings for the seams.
    #[must_use]
    pub fn blend(&self) -> BlendSpec {
        BlendSpec {
            shoulder_m: self.shoulder_m,
            blend_m: self.blend_m,
            max_blend_m: self.max_blend_m,
            max_slope: self.max_slope,
            gap_fill_m: self.gap_fill_m,
        }
    }

    /// Checks every size is a positive finite number (the shoulder may be zero).
    ///
    /// # Errors
    /// [`LandError::BadSpec`] otherwise.
    pub fn check(&self) -> Result<(), LandError> {
        let positive = |v: f64| v.is_finite() && v > 0.0;
        let ok = positive(self.margin_m)
            && positive(self.spacing_m)
            && positive(self.blend_m)
            && self.skirt_m.is_finite()
            && self.skirt_m >= 0.0
            && self.skirt_drop_m.is_finite()
            && self.skirt_drop_m >= 0.0
            && self.shoulder_m.is_finite()
            && self.blend().is_valid();
        if ok { Ok(()) } else { Err(LandError::BadSpec) }
    }
}

/// The seams as triangulation nodes and the constraint segments between them. The
/// seams first become a planar graph ([`planar_graph_with`]), so where two meet, touch or
/// nearly overlap they share a vertex and no two segments cross: `spade` panics when it
/// has to split constraints that almost coincide, as a long pit taper's seam along the
/// track's own edge does (T-224). A shared vertex takes the later seam's height.
fn seam_nodes(seams: &[Vec<GroundVertex>]) -> (Vec<Node>, Vec<[usize; 2]>) {
    // Step 1: every segment is a ring of its own, in order, so later seams stack on top.
    let rings: Vec<Vec<GroundVertex>> = seams
        .iter()
        .flat_map(|chain| chain.windows(2).map(|w| vec![w[0], w[1]]))
        .collect();
    // Step 2: the graph's vertices are the nodes, its edges the segments.
    let graph = planar_graph_with(&rings, true);
    let nodes = graph
        .nodes
        .iter()
        .map(|v| Node {
            position: Point2::new(v.x, v.y),
            height_m: v.height_m,
            seam: true,
        })
        .collect();
    (nodes, graph.edges)
}

/// Every seam segment with its two ends' positions and heights.
fn segments_of(sources: &LandSources) -> Vec<[GroundVertex; 2]> {
    sources
        .seams
        .iter()
        .flat_map(|chain| chain.windows(2).map(|w| [w[0], w[1]]))
        .collect()
}

/// Builds the land round `sources` with the natural ground `land`.
///
/// # Errors
/// A [`LandError`] for a bad spec, no seams, a land too large, or a vertex that
/// cannot be triangulated.
pub fn build_land(
    sources: &LandSources,
    land: &Landform,
    spec: &LandSpec,
) -> Result<GroundMesh, LandError> {
    // How the land's height is worked out, then the ties under the decks (T-129).
    spec.check()?;
    let shaping = shaping(sources, land, spec);
    let mut chains = shaping.ties();
    let ties = chains.len();
    chains.extend(sources.seams.iter().cloned());
    // Seam vertices first (so their indices are their handles), then the grid. The ties
    // go first, so a seam's height wins where one crosses a tie.
    let (mut nodes, segments) = seam_nodes(&chains);
    // No seam with a segment of any length: nothing for the land to meet.
    if !chains[ties..]
        .iter()
        .any(|c| c.windows(2).any(|w| w[0].plan() != w[1].plan()))
    {
        return Err(LandError::NoSeams);
    }
    nodes.extend(grid_nodes(&shaping, &nodes, spec)?);
    let mut cdt = Cdt::bulk_load_cdt(nodes, Vec::new()).map_err(LandError::Triangulation)?;
    // Seams in order, so a later seam's height wins where two cross.
    add_seams(&mut cdt, &segments)?;
    Ok(compact(&cdt, &shaping.holes))
}

/// The height at `p` on the segment from `a` to `b`, mixed by how far along it lies.
fn height_along(a: Node, b: Node, p: Point2<f64>) -> f64 {
    let (dx, dy) = (b.position.x - a.position.x, b.position.y - a.position.y);
    let t = ((p.x - a.position.x) * dx + (p.y - a.position.y) * dy) / (dx * dx + dy * dy);
    a.height_m + (b.height_m - a.height_m) * t.clamp(0.0, 1.0)
}

/// `work`'s result, or `None` if it panicked. `spade` panics when it splits constraints
/// that almost coincide; the land turns that into an error instead of aborting the export.
fn caught<T>(work: impl FnOnce() -> T) -> Option<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)).ok()
}

/// Adds each seam segment to `cdt` as a constraint. The seams are a planar graph, so a
/// segment normally crosses none; one that still does (rounding at a near-miss) is split
/// where it crosses, taking its height along the segment.
///
/// # Errors
/// [`LandError::SeamsCross`] if `spade` cannot split a crossing (it panics).
fn add_seams(cdt: &mut Cdt, segments: &[[usize; 2]]) -> Result<(), LandError> {
    for &[from, to] in segments {
        // Step 1: the handles are the node indices, as the nodes went in first.
        let (from, to) = (
            FixedVertexHandle::from_index(from),
            FixedVertexHandle::from_index(to),
        );
        let (a, b) = (*cdt.vertex(from).data(), *cdt.vertex(to).data());
        // Step 2: add it as it is, or split it where it crosses another.
        if from == to {
            continue;
        }
        if cdt.can_add_constraint(from, to) {
            cdt.add_constraint(from, to);
        } else {
            let split = |p| Node {
                position: p,
                height_m: height_along(a, b, p),
                seam: true,
            };
            caught(|| cdt.add_constraint_and_split(from, to, split))
                .ok_or(LandError::SeamsCross)?;
        }
    }
    Ok(())
}

/// How the land round `sources` is shaped: the seams indexed for the blend, the
/// holes, and the decks to stay clear under.
fn shaping<'a>(sources: &'a LandSources, land: &'a Landform<'a>, spec: &LandSpec) -> Shaping<'a> {
    // Each seam reaches as far as its own height over the natural ground needs.
    let blend = spec.blend();
    let natural = land.height_range();
    let index = SeamIndex::new(segments_of(sources), blend.reach_m(), |[a, b]| {
        blend.reach_for(
            (a.height_m.min(b.height_m), a.height_m.max(b.height_m)),
            natural,
        )
    });
    Shaping {
        index,
        holes: HoleIndex::new(&sources.holes, spec.spacing_m),
        decks: &sources.decks,
        blend,
        land,
        tie_step_m: spec.spacing_m * END_TIE_SHARE,
    }
}

/// The land's triangles (those outside every hole) as a mesh of only the vertices
/// they use. A triangle with a grid corner is land, since no triangle crosses a seam;
/// one with only seam corners is tested by its centre.
fn compact(cdt: &Cdt, holes: &HoleIndex) -> GroundMesh {
    let mut mesh = GroundMesh::default();
    let mut renumber: HashMap<usize, usize> = HashMap::new();
    for face in cdt.inner_faces() {
        let corners = face.vertices();
        let is_land = corners.iter().any(|v| !v.data().seam) || {
            let [a, b, c] = face.positions();
            !holes.contains(((a.x + b.x + c.x) / 3.0, (a.y + b.y + c.y) / 3.0))
        };
        if !is_land {
            continue;
        }
        let triangle = corners.map(|v| {
            *renumber.entry(v.fix().index()).or_insert_with(|| {
                let n = v.data();
                mesh.vertices.push(GroundVertex {
                    x: n.position.x,
                    y: n.position.y,
                    height_m: n.height_m,
                });
                mesh.fixed.push(n.seam);
                mesh.vertices.len() - 1
            })
        });
        mesh.triangles.push(triangle);
        mesh.surfaces.push(SurfaceKind::Grass);
    }
    mesh
}

#[cfg(test)]
mod embankment_tests;
#[cfg(test)]
mod grid_tests;
#[cfg(test)]
mod near_seam_tests;
#[cfg(test)]
mod tests;
