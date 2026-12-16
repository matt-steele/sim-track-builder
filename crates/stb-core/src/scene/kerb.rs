//! Kerb meshes (T-020, MESH-2): one strip per run of kerb along each road edge, on
//! the same cross-sections as the road, so the kerb's inner edge is the road's own
//! edge and its outer edge is where the ground beyond starts, with no seam either side.
//!
//! The road keeps its full width. [`outer_edges`] says where the kerbs end on each
//! side, which is where the grass and the land start; [`kerb_nodes`] fills the strip
//! between with `KERB` collision meshes whose profile rises between the two edges.

use super::Surface;
use crate::kerb::{KerbBands, KerbCross, KerbShape};
use crate::kn5::{Mesh, Node, Vertex};
use crate::mesh::ground_mesh;
use crate::pit::Side;
use crate::track::{Centreline, Frame};

/// Strips across a kerb, enough for its hump to look round.
pub const KERB_STRIPS: usize = 6;
/// Metres along the kerb per texture repeat: one red and one white block.
pub const KERB_STRIPE_TILE_M: f64 = 2.0;
/// Closest two columns may be, as a share of the kerb's width; nearer ones merge.
const MIN_COLUMN_GAP: f64 = 1e-6;
/// Narrowest a kerb row may be and still slope its normals, metres.
const MIN_SLOPED_WIDTH_M: f64 = 1e-6;

/// The lateral positions where the ground beyond the road starts at `frame`: the
/// kerbs' outer edges, or the road edges where there is no kerb. `(right, left)`, so
/// the first is the lower (negative) lateral, as a ribbon's range is given.
#[must_use]
pub fn outer_edges(kerbs: &KerbBands, frame: &Frame) -> (f64, f64) {
    let s = frame.distance;
    (
        -(frame.half_width_right + kerbs.width_at(Side::Right, s)),
        frame.half_width_left + kerbs.width_at(Side::Left, s),
    )
}

/// The kerb on `side` at `frame`, if any.
fn cross(kerbs: &KerbBands, side: Side, frame: &Frame) -> Option<KerbCross> {
    kerbs.cross_at(side, frame.distance)
}

/// The runs of rows with a kerb on `side`, as `(first, last)` row numbers that count
/// on past the end of the lap (row `i` is frame `i % len`). Each run includes the
/// kerb-free row before and after it, where it tapers to nothing; a kerb right round
/// the lap is one run from row 0 to row `len`. On an open road (`kerbs.closed` false,
/// which only the 3D preview draws) runs never wrap past the last row.
fn runs(line: &Centreline, kerbs: &KerbBands, side: Side) -> Vec<(usize, usize)> {
    let n = line.len();
    let on: Vec<bool> = line
        .frames()
        .iter()
        .map(|f| cross(kerbs, side, f).is_some())
        .collect();
    if !kerbs.closed {
        return open_runs(&on);
    }
    // Start the scan on a kerb-free row, so no run is split by the lap's end.
    let Some(free) = on.iter().position(|o| !o) else {
        return vec![(0, n)];
    };
    let mut found = Vec::new();
    let mut start = None;
    for row in free..=free + n {
        match (on[row % n], start) {
            (true, None) => start = Some(row - 1),
            (false, Some(first)) => {
                found.push((first, row));
                start = None;
            }
            _ => {}
        }
    }
    found
}

/// The runs of an open road's rows flagged `on`, as [`runs`] gives them, but cut at
/// the road's ends: a run touching the first or last row starts or stops there.
fn open_runs(on: &[bool]) -> Vec<(usize, usize)> {
    let mut found = Vec::new();
    let mut start = None;
    for (row, &here) in on.iter().enumerate() {
        match (here, start) {
            (true, None) => start = Some(row.saturating_sub(1)),
            (false, Some(first)) => {
                found.push((first, row));
                start = None;
            }
            _ => {}
        }
    }
    if let Some(first) = start {
        found.push((first, on.len() - 1));
    }
    found
}

/// One kerb vertex, `t` across from the road edge (0) out to its outer edge (1).
fn vertex(frame: &Frame, side: Side, kerb: Option<&KerbCross>, t: f64, lap: f64) -> Vertex {
    let width = kerb.map_or(0.0, |k| k.width_m);
    // Lateral position: the road edge, then outward by the kerb's width at t = 1.
    let (edge, outward) = match side {
        Side::Left => (frame.half_width_left, 1.0),
        Side::Right => (-frame.half_width_right, -1.0),
    };
    // At t = 0 exactly the road edge, so the kerb shares the road ribbon's vertex.
    let lateral = if t <= 0.0 {
        edge
    } else {
        edge + outward * width * t
    };
    let base = frame.normal_at(lateral);
    let (rise, normal) = match kerb {
        Some(k) if width > MIN_SLOPED_WIDTH_M => {
            // d(rise)/d(lateral): t grows outward, which is `outward` in lateral. The
            // ground under a kerb is level across (it is past the road's banking).
            let dlat = outward / width;
            let tilt = k.height_m * k.shape.slope(t) * dlat;
            (k.rise_at(t), (base - frame.side * tilt).normalized())
        }
        _ => (0.0, base),
    };
    Vertex {
        position: (frame.ground_point(lateral) + base * rise).to_f32(),
        normal: normal.to_f32(),
        uv: kerb.map_or([t as f32, (lap / KERB_STRIPE_TILE_M) as f32], |k| {
            k.shape.uv(t, lap)
        }),
        tangent: frame.side.to_f32(),
    }
}

/// Whether two vertices of a triangle sit at the same place (a tapered end's rows).
/// Positions are compared exactly on purpose: a tapered end's vertices are computed
/// from the same numbers, so they are bit-for-bit equal.
#[allow(clippy::float_cmp)]
fn degenerate(vertices: &[Vertex], tri: [u16; 3]) -> bool {
    let p = tri.map(|i| vertices[usize::from(i)].position);
    p[0] == p[1] || p[1] == p[2] || p[0] == p[2]
}

/// The shape whose colours row `row` is drawn with: its own kerb's, or on the bare row
/// where a kerb tapers to nothing, the next row's or the one before's, so the taper
/// does not smear a neighbouring colour pattern over it.
fn texture_shape(
    line: &Centreline,
    kerbs: &KerbBands,
    side: Side,
    row: usize,
    own: Option<&KerbCross>,
) -> Option<KerbShape> {
    let near = |r: usize| cross(kerbs, side, line.wrapped(r)).map(|k| k.shape);
    own.map(|k| k.shape.clone())
        .or_else(|| near(row + 1))
        .or_else(|| row.checked_sub(1).and_then(near))
}

/// The mesh for rows `first..=last` of one run on `side`, columns ordered from low
/// lateral to high so the triangles face up like the road's.
fn run_mesh(
    line: &Centreline,
    kerbs: &KerbBands,
    side: Side,
    rows: (usize, usize),
    material: i32,
) -> Mesh {
    let across = columns(kerbs, side);
    let cols = across.len();
    let lap_rows = line.len();
    let mut vertices = Vec::with_capacity(cols * (rows.1 - rows.0 + 1));
    for row in rows.0..=rows.1 {
        let frame = line.wrapped(row);
        // Lap distance keeps counting past the start line, so the stripes run on.
        let lap = frame.distance + line.length() * (row / lap_rows) as f64;
        let kerb = cross(kerbs, side, frame);
        let shape = texture_shape(line, kerbs, side, row, kerb.as_ref());
        for &along in &across {
            // Left kerbs run outward towards high lateral; right ones towards low.
            let t = if side == Side::Left {
                along
            } else {
                1.0 - along
            };
            let mut v = vertex(frame, side, kerb.as_ref(), t, lap);
            if let Some(shape) = &shape {
                v.uv = shape.uv(t, lap);
            }
            vertices.push(v);
        }
    }
    let mut indices = Vec::new();
    for q in 0..rows.1 - rows.0 {
        for strip in 0..cols - 1 {
            let a = (q * cols + strip) as u16;
            let (b, c, d) = (a + 1, a + cols as u16, a + cols as u16 + 1);
            for tri in [[a, c, b], [c, d, b]] {
                if !degenerate(&vertices, tri) {
                    indices.extend(tri);
                }
            }
        }
    }
    ground_mesh(vertices, indices, material)
}

/// Where across a kerb on `side` the mesh has a column, from its low-lateral edge to its
/// high one as a share of the width: [`KERB_STRIPS`] even strips, plus a column at every
/// bend of every kerb's profile there, so an edited profile keeps its corners.
fn columns(kerbs: &KerbBands, side: Side) -> Vec<f64> {
    let even = (0..=KERB_STRIPS).map(|c| c as f64 / KERB_STRIPS as f64);
    // Right kerbs run towards low lateral, so their profile runs the other way.
    let bends = kerbs
        .breaks_across(side)
        .into_iter()
        .map(|t| if side == Side::Left { t } else { 1.0 - t });
    let mut all: Vec<f64> = even.chain(bends).collect();
    all.sort_by(f64::total_cmp);
    all.dedup_by(|a, b| (*a - *b).abs() < MIN_COLUMN_GAP);
    all
}

/// Splits a run into pieces of at most `max_rows` rows that share their border rows.
fn pieces((first, last): (usize, usize), max_rows: usize) -> Vec<(usize, usize)> {
    let step = max_rows.saturating_sub(1).max(1);
    let mut out = Vec::new();
    let mut from = first;
    while from < last {
        let to = (from + step).min(last);
        out.push((from, to));
        from = to;
    }
    out
}

/// The kerb meshes along `line` (a lap whose distances `kerbs` is measured on), left
/// edge then right, each using material `material` and holding at most `max_vertices`
/// vertices. The export names them (`kerb_nodes`); the 3D preview draws them as they are.
#[must_use]
pub fn kerb_meshes(
    line: &Centreline,
    kerbs: &KerbBands,
    material: i32,
    max_vertices: usize,
) -> Vec<Mesh> {
    let mut meshes = Vec::new();
    for side in [Side::Left, Side::Right] {
        let max_rows = max_vertices / columns(kerbs, side).len();
        for run in runs(line, kerbs, side) {
            for rows in pieces(run, max_rows) {
                meshes.push(run_mesh(line, kerbs, side, rows, material));
            }
        }
    }
    // The ribs stand on top of the kerbs, as blocks of their own.
    meshes.extend(ribs::rib_meshes(line, kerbs, material, max_vertices));
    meshes
}

/// The kerb meshes along `line` (the exported lap, whose distances `kerbs` is measured
/// on), left edge then right, named `<sector>KERB<number>` with `counter` numbering
/// them after the meshes before. Each mesh has at most `max_vertices` vertices.
#[must_use]
pub fn kerb_nodes(
    line: &Centreline,
    kerbs: &KerbBands,
    material: i32,
    max_vertices: usize,
    counter: &mut usize,
) -> Vec<Node> {
    kerb_meshes(line, kerbs, material, max_vertices)
        .into_iter()
        .enumerate()
        .map(|(i, mesh)| {
            *counter += 1;
            Node::mesh(&Surface::Kerb.mesh_name(i + 1, *counter), mesh)
        })
        .collect()
}

mod ribs;

#[cfg(test)]
mod edge_tests;
#[cfg(test)]
mod tests;
