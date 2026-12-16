//! Ribs across kerbs (T-233): each rib is a small raised block on the kerb's surface,
//! built as its own closed shell of top, ends and sides, sunk a little below the surface
//! so no crack shows. Blocks never share vertices with the kerb or the road, so ribs
//! need no extra road cross-sections, and the export and the preview draw the same ones.

use super::{KERB_STRIPE_TILE_M, columns, cross, vertex};
use crate::kerb::{KerbBands, KerbCross, KerbSpan};
use crate::kn5::{Mesh, Vertex};
use crate::mesh::ground_mesh;
use crate::pit::Side;
use crate::track::{Centreline, Frame};

/// How far below the kerb's surface a rib's walls reach, metres, so the curve of the
/// road between two cross-sections never opens a gap under a rib.
const RIB_SKIRT_M: f64 = 0.01;

/// The `(start, end)` distances of every rib of `span`, metres along the lap: ribs start
/// at the kerb's start and repeat by their spacing while they end within the kerb.
fn rib_stretches(span: &KerbSpan) -> Vec<(f64, f64)> {
    let Some(ribs) = span.shape.ribs() else {
        return Vec::new();
    };
    let count = ((span.length_m - ribs.width_m) / ribs.spacing_m).floor() + 1.0;
    (0..count.max(0.0) as usize)
        .map(|i| {
            let start = span.start_s + i as f64 * ribs.spacing_m;
            (start, start + ribs.width_m)
        })
        .collect()
}

/// One end of a rib: the kerb's cross-section there and where its columns lie.
struct Row {
    /// The road frame at the rib's edge.
    frame: Frame,
    /// The kerb at that place.
    kerb: KerbCross,
    /// Distance along the lap, for the texture.
    s: f64,
}

/// A rib's end at lap distance `s`, if a kerb on `side` is there.
fn row_at(line: &Centreline, kerbs: &KerbBands, side: Side, s: f64) -> Option<Row> {
    let frame = line.sample_at(s);
    let kerb = cross(kerbs, side, &frame)?;
    Some(Row { frame, kerb, s })
}

/// The kerb's surface at `t` across, for `row`, with `lift` metres added upwards.
fn surface(row: &Row, side: Side, t: f64, lift: f64) -> Vertex {
    let mut v = vertex(
        &row.frame,
        side,
        Some(&row.kerb),
        t,
        row.s / KERB_STRIPE_TILE_M,
    );
    v.position[1] += lift as f32;
    v
}

/// A rib's vertices and triangles, built then appended to a mesh buffer.
struct Block {
    /// The block's own vertices.
    vertices: Vec<Vertex>,
    /// Triangles over them (three indices each, local to the block).
    indices: Vec<u16>,
}

impl Block {
    /// Adds the quad `a b c d` (in order round it), facing along `facing`.
    fn quad(&mut self, quad: [Vertex; 4], facing: [f64; 3]) {
        let base = self.vertices.len() as u16;
        let flat = Vertex {
            normal: facing.map(|c| c as f32),
            ..quad[0]
        };
        let faced = quad.map(|v| Vertex {
            normal: flat.normal,
            ..v
        });
        // Wind the triangles so they face `facing`.
        let [p0, p1, p2] = [0, 1, 2].map(|i| faced[i].position.map(f64::from));
        let n = [
            (p1[1] - p0[1]) * (p2[2] - p0[2]) - (p1[2] - p0[2]) * (p2[1] - p0[1]),
            (p1[2] - p0[2]) * (p2[0] - p0[0]) - (p1[0] - p0[0]) * (p2[2] - p0[2]),
            (p1[0] - p0[0]) * (p2[1] - p0[1]) - (p1[1] - p0[1]) * (p2[0] - p0[0]),
        ];
        let toward = n[0] * facing[0] + n[1] * facing[1] + n[2] * facing[2] >= 0.0;
        self.vertices.extend(faced);
        let tris: [[u16; 3]; 2] = if toward {
            [[0, 1, 2], [0, 2, 3]]
        } else {
            [[0, 2, 1], [0, 3, 2]]
        };
        self.indices.extend(tris.iter().flatten().map(|i| base + i));
    }
}

/// The block for the rib from `a` to `b`, across the columns `across` (0 to 1 from the
/// road edge to the kerb's outer edge) of a kerb on `side`, `height` high.
fn block(a: &Row, b: &Row, side: Side, across: &[f64], height: f64) -> Block {
    let mut out = Block {
        vertices: Vec::new(),
        indices: Vec::new(),
    };
    let top = |row: &Row, t: f64| surface(row, side, t, height);
    let foot = |row: &Row, t: f64| surface(row, side, t, -RIB_SKIRT_M);
    let up = [0.0, 1.0, 0.0];
    for w in across.windows(2) {
        let (t0, t1) = (w[0], w[1]);
        out.quad([top(a, t0), top(a, t1), top(b, t1), top(b, t0)], up);
        // The ends square to the road, facing back and forward.
        let (back, front) = (dir(&a.frame, -1.0), dir(&b.frame, 1.0));
        out.quad([foot(a, t0), foot(a, t1), top(a, t1), top(a, t0)], back);
        out.quad([foot(b, t0), foot(b, t1), top(b, t1), top(b, t0)], front);
    }
    // The two sides, at the road edge and the kerb's outer edge.
    for (t, sign) in [(0.0, -1.0), (1.0, 1.0)] {
        let toward = if side == Side::Left { sign } else { -sign };
        let facing = dir_side(&a.frame, toward);
        out.quad([foot(a, t), foot(b, t), top(b, t), top(a, t)], facing);
    }
    out
}

/// A unit vector along the road (`sign` +1 forward, -1 back) as plain numbers.
fn dir(frame: &Frame, sign: f64) -> [f64; 3] {
    let f = frame.heading() * sign;
    [f.x, f.y, f.z]
}

/// A unit vector across the road (`sign` +1 towards the left edge) as plain numbers.
fn dir_side(frame: &Frame, sign: f64) -> [f64; 3] {
    let s = frame.side * sign;
    [s.x, s.y, s.z]
}

/// The rib meshes of every kerb in `kerbs` along `line`, using material `material`,
/// each with at most `max_vertices` vertices.
#[must_use]
pub(super) fn rib_meshes(
    line: &Centreline,
    kerbs: &KerbBands,
    material: i32,
    max_vertices: usize,
) -> Vec<Mesh> {
    let mut meshes = Vec::new();
    for side in [Side::Left, Side::Right] {
        let across = columns(kerbs, side);
        let mut pending = Block {
            vertices: Vec::new(),
            indices: Vec::new(),
        };
        for span in kerbs.spans.iter().filter(|k| k.side == side) {
            let Some(ribs) = span.shape.ribs() else {
                continue;
            };
            for (from, to) in rib_stretches(span) {
                let rows = (
                    row_at(line, kerbs, side, from),
                    row_at(line, kerbs, side, to),
                );
                let (Some(a), Some(b)) = rows else { continue };
                // Where two kerbs overlap, only the wider one's ribs show.
                if a.kerb.shape.ribs() != Some(ribs) {
                    continue;
                }
                let one = block(&a, &b, side, &across, ribs.height_m);
                if pending.vertices.len() + one.vertices.len() > max_vertices {
                    meshes.push(flush(&mut pending, material));
                }
                let base = pending.vertices.len() as u16;
                pending.vertices.extend(one.vertices);
                pending.indices.extend(one.indices.iter().map(|i| base + i));
            }
        }
        if !pending.vertices.is_empty() {
            meshes.push(flush(&mut pending, material));
        }
    }
    meshes
}

/// The mesh of everything in `pending`, which is emptied.
fn flush(pending: &mut Block, material: i32) -> Mesh {
    let vertices = std::mem::take(&mut pending.vertices);
    let indices = std::mem::take(&mut pending.indices);
    ground_mesh(vertices, indices, material)
}

#[cfg(test)]
mod tests;
