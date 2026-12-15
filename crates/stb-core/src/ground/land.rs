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

mod holes;
mod seams;
mod sources;

use std::collections::HashMap;
use std::fmt;

use spade::handles::FixedVertexHandle;
use spade::{ConstrainedDelaunayTriangulation, HasPosition, InsertionError, Point2, Triangulation};

use super::fill::Buckets;
use super::{GroundMesh, GroundVertex, Landform, SurfaceKind};
use crate::layout::PlanPoint;
use crate::terrain::{BlendSpec, DEFAULT_MAX_BLEND_M, DEFAULT_MAX_SLOPE};

pub use holes::HoleIndex;
pub use seams::{NearestSeam, SeamIndex, conform};

/// How far the land reaches past the road, pit lane and areas, metres.
pub const LAND_MARGIN_M: f64 = 100.0;
/// Spacing of the land's grid points, metres: fine enough for a 10 m terrain point
/// and the blend, coarse enough that a large circuit stays a few hundred thousand vertices.
pub const LAND_SPACING_M: f64 = 4.0;
/// Land beyond a seam kept at the seam's height, metres (as the terrain conform step).
pub const LAND_SHOULDER_M: f64 = 2.0;
/// Narrowest distance past the shoulder over which the land blends to its natural
/// height, metres (the design's `blendM`).
pub const LAND_BLEND_M: f64 = 20.0;
/// Widest the blend may grow beside a road far above or below the natural ground, metres.
pub const LAND_MAX_BLEND_M: f64 = DEFAULT_MAX_BLEND_M;
/// Steepest embankment the land aims for (rise over run).
pub const LAND_MAX_SLOPE: f64 = DEFAULT_MAX_SLOPE;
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
}

/// Why the land could not be built.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LandError {
    /// A spacing, margin, shoulder or blend is not a usable number.
    BadSpec,
    /// There is nothing for the land to meet.
    NoSeams,
    /// The land would need more than [`MAX_LAND_NODES`] grid nodes.
    TooLarge,
    /// A vertex could not be triangulated (not finite, or far too large).
    Triangulation(InsertionError),
}

impl fmt::Display for LandError {
    /// A one-line description for logs and the UI.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // One message per case.
        match self {
            Self::BadSpec => write!(f, "the land's spacing, margin and blend must be positive"),
            Self::NoSeams => write!(f, "the land has no road to meet"),
            Self::TooLarge => write!(f, "the land would need more than {MAX_LAND_NODES} points"),
            Self::Triangulation(e) => write!(f, "the land could not be triangulated ({e:?})"),
        }
    }
}

impl std::error::Error for LandError {}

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
            && self.shoulder_m.is_finite()
            && self.shoulder_m >= 0.0
            && self.max_blend_m.is_finite()
            && self.max_slope.is_finite();
        if ok { Ok(()) } else { Err(LandError::BadSpec) }
    }
}

/// The seam vertices, each position once (a later chain's height wins), and the
/// segments joining them as index pairs, in chain order.
fn seam_nodes(seams: &[Vec<GroundVertex>]) -> (Vec<Node>, Vec<[usize; 2]>) {
    let mut nodes: Vec<Node> = Vec::new();
    let mut at: HashMap<(u64, u64), usize> = HashMap::new();
    let mut segments = Vec::new();
    for chain in seams {
        let mut previous: Option<usize> = None;
        for v in chain {
            let key = (v.x.to_bits(), v.y.to_bits());
            let index = *at.entry(key).or_insert_with(|| {
                nodes.push(Node {
                    position: Point2::new(v.x, v.y),
                    height_m: v.height_m,
                    seam: true,
                });
                nodes.len() - 1
            });
            nodes[index].height_m = v.height_m;
            if let Some(p) = previous.filter(|&p| p != index) {
                segments.push([p, index]);
            }
            previous = Some(index);
        }
    }
    (nodes, segments)
}

/// The grid's first and last multiples of `spacing_m` covering `lo`..`hi` plus `margin_m`.
fn grid_range(lo: f64, hi: f64, spec: &LandSpec) -> (i64, i64) {
    (
        ((lo - spec.margin_m) / spec.spacing_m).floor() as i64,
        ((hi + spec.margin_m) / spec.spacing_m).ceil() as i64,
    )
}

/// The plan position of grid point `(i, j)`: column `i`, row `j`, with odd rows
/// shifted half a spacing east (the staggered grid, see the module notes).
fn grid_point(i: i64, j: i64, spacing_m: f64) -> PlanPoint {
    let shift = if j.rem_euclid(2) == 1 { ROW_SHIFT } else { 0.0 };
    ((i as f64 + shift) * spacing_m, j as f64 * spacing_m)
}

/// The grid points outside every hole and at least half a spacing from every seam
/// vertex, with their conformed heights.
fn grid_nodes(
    sources: &LandSources,
    seam: &[Node],
    land: &Landform,
    spec: &LandSpec,
) -> Result<Vec<Node>, LandError> {
    // The grid covers the seams' box plus the margin, on whole multiples of the spacing.
    let plans: Vec<PlanPoint> = seam.iter().map(|n| (n.position.x, n.position.y)).collect();
    let (lo, hi) = plans.iter().fold(
        (
            (f64::INFINITY, f64::INFINITY),
            (f64::NEG_INFINITY, f64::NEG_INFINITY),
        ),
        |(lo, hi), p| {
            (
                (lo.0.min(p.0), lo.1.min(p.1)),
                (hi.0.max(p.0), hi.1.max(p.1)),
            )
        },
    );
    let (i0, i1) = grid_range(lo.0, hi.0, spec);
    let (j0, j1) = grid_range(lo.1, hi.1, spec);
    let count = (i1 - i0 + 1).saturating_mul(j1 - j0 + 1);
    if usize::try_from(count).map_or(true, |n| n > MAX_LAND_NODES) {
        return Err(LandError::TooLarge);
    }
    let holes = HoleIndex::new(&sources.holes, spec.spacing_m);
    let near = Buckets::new(&plans, spec.spacing_m);
    let blend = spec.blend();
    let index = SeamIndex::new(segments_of(sources), blend.reach_m());
    let mut nodes = Vec::new();
    for j in j0..=j1 {
        for i in i0..=i1 {
            let p = grid_point(i, j, spec.spacing_m);
            if holes.contains(p) || near.any_near(p, spec.spacing_m / 2.0) {
                continue;
            }
            let height_m = conform(&index, p, land.height_at(p), &blend);
            nodes.push(Node {
                position: Point2::new(p.0, p.1),
                height_m,
                seam: false,
            });
        }
    }
    Ok(nodes)
}

/// Every seam segment with its two ends' positions and heights.
fn segments_of(sources: &LandSources) -> Vec<[GroundVertex; 2]> {
    sources
        .seams
        .iter()
        .flat_map(|chain| chain.windows(2).map(|w| [w[0], w[1]]))
        .collect()
}

/// The height at `p` on the segment from `a` to `b`, mixed by how far along it lies.
fn height_along(a: Node, b: Node, p: Point2<f64>) -> f64 {
    let (dx, dy) = (b.position.x - a.position.x, b.position.y - a.position.y);
    let t = ((p.x - a.position.x) * dx + (p.y - a.position.y) * dy) / (dx * dx + dy * dy);
    a.height_m + (b.height_m - a.height_m) * t.clamp(0.0, 1.0)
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
    // Seam vertices first (so their indices are their handles), then the grid.
    spec.check()?;
    let (mut nodes, segments) = seam_nodes(&sources.seams);
    if segments.is_empty() {
        return Err(LandError::NoSeams);
    }
    nodes.extend(grid_nodes(sources, &nodes, land, spec)?);
    let mut cdt = Cdt::bulk_load_cdt(nodes, Vec::new()).map_err(LandError::Triangulation)?;
    // Seams in order, so a later seam's height wins where two cross.
    for [from, to] in segments {
        let (from, to) = (
            FixedVertexHandle::from_index(from),
            FixedVertexHandle::from_index(to),
        );
        let (a, b) = (*cdt.vertex(from).data(), *cdt.vertex(to).data());
        cdt.add_constraint_and_split(from, to, |p| Node {
            position: p,
            height_m: height_along(a, b, p),
            seam: true,
        });
    }
    let holes = HoleIndex::new(&sources.holes, spec.spacing_m);
    Ok(compact(&cdt, &holes))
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
mod grid_tests;
#[cfg(test)]
mod tests;
