//! Outlines made safe to triangulate (T-143): every place where two outline edges
//! cross, touch or run along each other becomes a shared vertex, so the edges handed
//! to the triangulation never cross. This is a planar straight-line graph (PSLG).
//!
//! Letting the triangulation split crossing edges itself (`spade`'s
//! `add_constraint_and_split`) panicked when several outlines crossed at nearly the
//! same place, as the default run-off areas of two back-to-back hairpins do. Here the
//! crossings are found first in plain geometry, near-equal points are merged, and
//! only then are the pieces added.

use std::collections::HashMap;

use super::outline::GroundVertex;
use crate::layout::PlanPoint;

/// Points closer than this are one vertex, metres. Far below any outline's sample
/// spacing, far above floating-point noise on a track a few kilometres across.
pub const MERGE_M: f64 = 1e-4;

/// A vertex of the graph: plan position and height.
pub type GraphNode = GroundVertex;

/// The outlines as a planar graph: vertices and the edges between them.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PlanarGraph {
    /// The vertices, each at a distinct position.
    pub nodes: Vec<GraphNode>,
    /// Edges as pairs of vertex indices. No two edges cross; each appears once.
    pub edges: Vec<[usize; 2]>,
}

/// One outline edge: its ends, which ring it came from, and where it must be split.
#[derive(Debug, Clone)]
struct Segment {
    /// Start vertex.
    a: GroundVertex,
    /// End vertex.
    b: GroundVertex,
    /// Index of its ring; a later ring's height wins where two edges meet.
    ring: usize,
    /// Split points: fraction along the edge and the vertex there.
    splits: Vec<(f64, GroundVertex)>,
}

/// The vertex a fraction `t` along the edge from `a` to `b`, height mixed linearly.
fn lerp(a: GroundVertex, b: GroundVertex, t: f64) -> GroundVertex {
    GroundVertex {
        x: a.x + (b.x - a.x) * t,
        y: a.y + (b.y - a.y) * t,
        height_m: a.height_m + (b.height_m - a.height_m) * t,
    }
}

/// The 2D cross product of `u` and `v`.
fn cross(u: PlanPoint, v: PlanPoint) -> f64 {
    u.0 * v.1 - u.1 * v.0
}

/// Where `p` lies along the edge from `a` to `b` (as a fraction), if it is within
/// [`MERGE_M`] of the edge's interior.
fn on_segment(point: PlanPoint, a: GroundVertex, b: GroundVertex) -> Option<f64> {
    let dir = (b.x - a.x, b.y - a.y);
    let length2 = dir.0 * dir.0 + dir.1 * dir.1;
    if length2 <= MERGE_M * MERGE_M {
        return None;
    }
    // The fraction of the foot of the perpendicular, then its distance from the point.
    let along = ((point.0 - a.x) * dir.0 + (point.1 - a.y) * dir.1) / length2;
    let foot = (a.x + dir.0 * along, a.y + dir.1 * along);
    let near = (foot.0 - point.0).hypot(foot.1 - point.1) <= MERGE_M;
    let margin = MERGE_M / length2.sqrt();
    (near && along > margin && along < 1.0 - margin).then_some(along)
}

/// The fractions along `s` and `o` where their interiors properly cross, if they do.
fn crossing(s: &Segment, o: &Segment) -> Option<(f64, f64)> {
    let ds = (s.b.x - s.a.x, s.b.y - s.a.y);
    let d_o = (o.b.x - o.a.x, o.b.y - o.a.y);
    let denom = cross(ds, d_o);
    // Parallel edges never cross properly; touching is found by `on_segment`.
    if denom.abs() <= f64::EPSILON * ds.0.hypot(ds.1) * d_o.0.hypot(d_o.1) {
        return None;
    }
    let gap = (o.a.x - s.a.x, o.a.y - s.a.y);
    let (along_s, along_o) = (cross(gap, d_o) / denom, cross(gap, ds) / denom);
    let inside = |f: f64| f > 0.0 && f < 1.0;
    (inside(along_s) && inside(along_o)).then_some((along_s, along_o))
}

/// Records every meeting of edges `i` and `j`: a proper crossing splits both at one
/// shared vertex (height from the later ring), and an end lying on the other edge
/// splits that edge there.
fn meet(segments: &mut [Segment], i: usize, j: usize) {
    let (s, o) = (segments[i].clone(), segments[j].clone());
    if let Some((t, u)) = crossing(&s, &o) {
        // The later ring's height wins, as the triangulation always did.
        let at = if o.ring >= s.ring {
            lerp(o.a, o.b, u)
        } else {
            lerp(s.a, s.b, t)
        };
        segments[i].splits.push((t, at));
        segments[j].splits.push((u, at));
        return;
    }
    // Ends of one edge that touch the other's interior (T-junctions, overlaps).
    for end in [o.a, o.b] {
        if let Some(t) = on_segment(end.plan(), s.a, s.b) {
            segments[i].splits.push((t, end));
        }
    }
    for end in [s.a, s.b] {
        if let Some(u) = on_segment(end.plan(), o.a, o.b) {
            segments[j].splits.push((u, end));
        }
    }
}

/// Every edge of every line, without zero-length edges. A closed line (a ring) also
/// has the edge from its last vertex back to its first.
fn segments_of(lines: &[Vec<GroundVertex>], closed: bool) -> Vec<Segment> {
    let mut segments = Vec::new();
    for (ring, vertices) in lines.iter().enumerate() {
        let edges = if closed {
            vertices.len()
        } else {
            vertices.len().saturating_sub(1)
        };
        for (k, &a) in vertices.iter().enumerate().take(edges) {
            let b = vertices[(k + 1) % vertices.len()];
            if (b.x - a.x).hypot(b.y - a.y) > MERGE_M {
                segments.push(Segment {
                    a,
                    b,
                    ring,
                    splits: Vec::new(),
                });
            }
        }
    }
    segments
}

/// Finds every meeting between edges. Edges are swept in order of their west end,
/// so only edges whose east-west extents overlap are compared.
fn find_meetings(segments: &mut [Segment]) {
    let west = |s: &Segment| s.a.x.min(s.b.x);
    let east = |s: &Segment| s.a.x.max(s.b.x);
    let mut order: Vec<usize> = (0..segments.len()).collect();
    order.sort_by(|&i, &j| west(&segments[i]).total_cmp(&west(&segments[j])));
    for (k, &i) in order.iter().enumerate() {
        let reach = east(&segments[i]) + MERGE_M;
        for &j in &order[k + 1..] {
            // Sorted by west end: once one starts past this edge, all later ones do.
            if west(&segments[j]) > reach {
                break;
            }
            let (si, sj) = (&segments[i], &segments[j]);
            let (low_i, high_i) = (si.a.y.min(si.b.y), si.a.y.max(si.b.y));
            let (low_j, high_j) = (sj.a.y.min(sj.b.y), sj.a.y.max(sj.b.y));
            if low_j <= high_i + MERGE_M && low_i <= high_j + MERGE_M {
                meet(segments, i, j);
            }
        }
    }
}

/// Merges near-equal vertices: each position maps to the first vertex within
/// [`MERGE_M`], looked up in a grid of cells that size.
#[derive(Default)]
struct NodeIndex {
    /// The graph being built.
    graph: PlanarGraph,
    /// Vertex indices by grid cell.
    cells: HashMap<(i64, i64), Vec<usize>>,
    /// Whether a vertex that meets an existing one gives it its height (a later line
    /// wins), instead of keeping the first one's.
    later_wins: bool,
}

impl NodeIndex {
    /// The grid cell holding `p`.
    #[allow(clippy::cast_possible_truncation)]
    fn cell(p: PlanPoint) -> (i64, i64) {
        (
            (p.0 / MERGE_M).floor() as i64,
            (p.1 / MERGE_M).floor() as i64,
        )
    }

    /// The index of the vertex at `v`, adding it if no vertex is that close.
    fn index(&mut self, v: GroundVertex) -> usize {
        let (cx, cy) = Self::cell(v.plan());
        // Search the cell and its neighbours for an existing vertex.
        for dx in -1..=1 {
            for dy in -1..=1 {
                for &n in self.cells.get(&(cx + dx, cy + dy)).into_iter().flatten() {
                    let m = self.graph.nodes[n];
                    if (m.x - v.x).hypot(m.y - v.y) <= MERGE_M {
                        if self.later_wins {
                            self.graph.nodes[n].height_m = v.height_m;
                        }
                        return n;
                    }
                }
            }
        }
        self.graph.nodes.push(v);
        let n = self.graph.nodes.len() - 1;
        self.cells.entry((cx, cy)).or_default().push(n);
        n
    }
}

/// The outlines `rings` as a planar graph: vertices merged, every edge split where
/// it meets another, so no two edges cross. Rings are in stacking order: where two
/// edges cross, the new vertex takes the height along the later ring's edge.
#[must_use]
pub fn planar_graph(rings: &[Vec<GroundVertex>]) -> PlanarGraph {
    build_graph(rings, true, false)
}

/// Open chains (road edges, boundaries) as a planar graph, as [`planar_graph`] does
/// for rings, except that where chains share a vertex the later chain's height wins
/// (the land's seams, T-239).
#[must_use]
pub fn planar_chains(chains: &[Vec<GroundVertex>]) -> PlanarGraph {
    build_graph(chains, false, true)
}

/// The graph of `lines`, closing each when `closed`; `later_wins` is [`NodeIndex`]'s.
fn build_graph(lines: &[Vec<GroundVertex>], closed: bool, later_wins: bool) -> PlanarGraph {
    let mut segments = segments_of(lines, closed);
    find_meetings(&mut segments);
    // Line vertices first, in order, so a line's own heights win at its corners.
    let mut index = NodeIndex {
        later_wins,
        ..NodeIndex::default()
    };
    for v in lines.iter().flatten() {
        index.index(*v);
    }
    let mut seen = std::collections::HashSet::new();
    for mut s in segments {
        // Walk each edge from its start through its splits to its end.
        s.splits.sort_by(|p, q| p.0.total_cmp(&q.0));
        let chain = std::iter::once(s.a)
            .chain(s.splits.into_iter().map(|(_, v)| v))
            .chain(std::iter::once(s.b));
        let ids: Vec<usize> = chain.map(|v| index.index(v)).collect();
        for pair in ids.windows(2) {
            let key = (pair[0].min(pair[1]), pair[0].max(pair[1]));
            if pair[0] != pair[1] && seen.insert(key) {
                index.graph.edges.push([pair[0], pair[1]]);
            }
        }
    }
    index.graph
}

#[cfg(test)]
mod tests;
