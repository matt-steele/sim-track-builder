//! Tree meshes (T-043), as Mugello builds them: each tree is a star of vertical
//! cards crossing at its trunk, cut from the species' cell of the card atlas, and
//! the trees are merged into one mesh per [`TREE_CHUNK_M`] square of ground, split
//! under the vertex limit, so thousands of trees cost a handful of draw calls.
//!
//! Normals are bent up and outwards instead of facing the card, so a tree is lit
//! like a round canopy and never goes black edge-on.

use std::collections::BTreeMap;
use std::f64::consts::PI;

use super::scatter::Tree;
use crate::kn5::{Mesh, Vertex};
use crate::math::Vec3;
use crate::mesh::ground_mesh;
use crate::texture::{TREE_CELL_INSET, tree_cell};

/// Cards in one tree's star.
pub const CARDS_PER_TREE: usize = 3;
/// Vertex columns across a card: its two edges and the trunk.
const COLUMNS: usize = 3;
/// Vertex rows up a card: its foot and its top.
const ROWS: usize = 2;
/// Vertices one tree adds.
pub const TREE_VERTICES: usize = CARDS_PER_TREE * COLUMNS * ROWS;
/// Side of the squares of ground the trees are merged by, metres (as the proposal).
pub const TREE_CHUNK_M: f64 = 200.0;
/// How far a card's foot goes below the ground, metres, so the trunk meets a slope.
pub const TREE_SINK_M: f64 = 0.3;
/// How strongly a bent normal leans outwards at the card's edge.
const NORMAL_OUT: f64 = 1.0;
/// How strongly a bent normal leans up at the card's foot and at its top.
const NORMAL_UP: [f64; ROWS] = [0.35, 1.2];
/// Straight up.
const UP: Vec3 = Vec3::new(0.0, 1.0, 0.0);

/// A chunk of ground: plan `(x, y)` divided by [`TREE_CHUNK_M`].
pub type Chunk = (i64, i64);

/// The chunk a tree at plan point `at` falls in.
#[must_use]
pub fn chunk_of(at: (f64, f64)) -> Chunk {
    (
        (at.0 / TREE_CHUNK_M).floor() as i64,
        (at.1 / TREE_CHUNK_M).floor() as i64,
    )
}

/// Adds `tree`'s cards, its foot at height `ground_y`, to `vertices` and `indices`.
pub fn add_tree(tree: &Tree, ground_y: f64, vertices: &mut Vec<Vertex>, indices: &mut Vec<u16>) {
    let (u0, v0, side) = tree_cell(tree.species);
    let (inset, span) = (TREE_CELL_INSET, side - 2.0 * TREE_CELL_INSET);
    let foot = Vec3::new(tree.at.0, ground_y - TREE_SINK_M, -tree.at.1);
    let height = tree.height_m + TREE_SINK_M;
    for card in 0..CARDS_PER_TREE {
        // Step 1: the card's direction across, evenly turned about the trunk.
        let angle = tree.yaw_rad + PI * card as f64 / CARDS_PER_TREE as f64;
        let across = Vec3::new(angle.cos(), 0.0, angle.sin());
        let first = vertices.len();
        for (row, lean_up) in NORMAL_UP.iter().enumerate() {
            for column in 0..COLUMNS {
                // Step 2: each vertex, its normal leaning out from the trunk and up.
                let share = column as f64 / (COLUMNS - 1) as f64;
                let lateral = (share * 2.0 - 1.0) * tree.width_m / 2.0;
                let up = row as f64 / (ROWS - 1) as f64;
                let p = foot + across * lateral + UP * (height * up);
                let out = across * ((share * 2.0 - 1.0) * NORMAL_OUT);
                let normal = (out + UP * *lean_up).normalized();
                let uv = (u0 + inset + span * share, v0 + inset + span * (1.0 - up));
                vertices.push(Vertex {
                    position: p.to_f32(),
                    normal: normal.to_f32(),
                    uv: [uv.0 as f32, uv.1 as f32],
                    tangent: across.to_f32(),
                });
            }
        }
        // Step 3: two quads, foot row to top row, front face towards the card's normal.
        for column in 0..COLUMNS - 1 {
            let a = first + column;
            let (b, c, d) = (a + 1, a + COLUMNS, a + COLUMNS + 1);
            indices.extend([a, c, b, b, c, d].map(|i| i as u16));
        }
    }
}

/// The trees' meshes, one or more per chunk of ground, in chunk order, each under
/// `limit` vertices, using material `material`. `ground(tree)` is the height of the
/// ground under a tree, or `None` where there is none, which leaves that tree out.
#[must_use]
pub fn tree_meshes(
    trees: &[Tree],
    ground: &dyn Fn(&Tree) -> Option<f64>,
    material: i32,
    limit: usize,
) -> Vec<(Chunk, Mesh)> {
    // Step 1: the trees that stand on something, by chunk, in a fixed order.
    let mut chunks: BTreeMap<Chunk, Vec<(&Tree, f64)>> = BTreeMap::new();
    for tree in trees {
        if let Some(y) = ground(tree) {
            chunks.entry(chunk_of(tree.at)).or_default().push((tree, y));
        }
    }
    // Step 2: each chunk's trees into meshes, a new one whenever the next would pass the limit.
    let per_mesh = (limit / TREE_VERTICES).max(1);
    let mut meshes = Vec::new();
    for (chunk, list) in chunks {
        for part in list.chunks(per_mesh) {
            let (mut vertices, mut indices) = (Vec::new(), Vec::new());
            for (tree, y) in part {
                add_tree(tree, *y, &mut vertices, &mut indices);
            }
            let mut mesh = ground_mesh(vertices, indices, material);
            mesh.cast_shadows = true;
            meshes.push((chunk, mesh));
        }
    }
    meshes
}

#[cfg(test)]
mod tests;
