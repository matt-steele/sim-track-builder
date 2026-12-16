//! Trees in the 3D preview (T-043): one card mesh per species, drawn once for every
//! tree of that species with a transform each (a Godot `MultiMesh`), so thousands of
//! trees cost one mesh and a flat list of numbers instead of a mesh per tree.
//!
//! The card mesh is the export's tree (`stb_core::scenery::add_tree`) at unit size,
//! standing on the origin; each transform turns, stretches and places it, standing on
//! the ground the preview shows, as the export stands each tree on its ground.

use stb_core::scenery::{TREE_SINK_M, Tree, TreeSpecies, add_tree};

use super::{MeshArrays, TerrainSession};

/// Numbers per tree in [`TerrainSession::tree_transforms`]: a 3 × 4 matrix, row by
/// row, as Godot's `MultiMesh.buffer` takes a 3D transform.
pub const TRANSFORM_FLOATS: usize = 12;

/// The card mesh of `species` at unit size: its foot on the origin, 1 m tall and 1 m
/// wide, unturned. Each card is drawn from both sides, as Assetto Corsa draws tree
/// cards (the export's cards are single-sided), so its triangles are repeated with the
/// other winding; the normals stay bent out from the trunk, which lights both sides.
#[must_use]
pub fn tree_card_arrays(species: TreeSpecies) -> MeshArrays {
    // Step 1: a unit tree whose sunk foot lands on the origin.
    let unit = Tree {
        id: 0,
        species,
        at: (0.0, 0.0),
        base_m: 0.0,
        height_m: 1.0 - TREE_SINK_M,
        width_m: 1.0,
        yaw_rad: 0.0,
    };
    let (mut vertices, mut indices) = (Vec::new(), Vec::new());
    add_tree(&unit, TREE_SINK_M, &mut vertices, &mut indices);
    // Step 2: Godot winds the other way, so (a, c, b) is the front and the
    // export's own (a, b, c) the back.
    let list: Vec<i32> = indices.into_iter().map(i32::from).collect();
    let front = list.chunks_exact(3).flat_map(|t| [t[0], t[2], t[1]]);
    MeshArrays {
        positions: vertices.iter().map(|v| v.position).collect(),
        normals: vertices.iter().map(|v| v.normal).collect(),
        uvs: vertices.iter().map(|v| v.uv).collect(),
        indices: front.chain(list.iter().copied()).collect(),
    }
}

/// The transform that turns the unit card mesh into `tree` with its foot `ground_y`
/// high: turned by its yaw, as wide as its crown and as tall as the tree plus the
/// sink, its foot sunk under the ground. Godot's `MultiMesh` row order.
#[must_use]
pub fn tree_transform(tree: &Tree, ground_y: f64) -> [f32; TRANSFORM_FLOATS] {
    // The export turns card k to yaw + kπ/3 from world +X towards +Z, which is a
    // turn of -yaw about +Y in Godot's right-handed axes.
    let (sin, cos) = (-tree.yaw_rad).sin_cos();
    let (w, h) = (tree.width_m, tree.height_m + TREE_SINK_M);
    let origin = [tree.at.0, ground_y - TREE_SINK_M, -tree.at.1];
    [
        cos * w,
        0.0,
        sin * w,
        origin[0],
        0.0,
        h,
        0.0,
        origin[1],
        -sin * w,
        0.0,
        cos * w,
        origin[2],
    ]
    .map(|v| v as f32)
}

impl TerrainSession {
    /// Sets the trees drawn round the track (T-043). They change no ground.
    pub fn set_trees(&mut self, trees: Vec<Tree>) {
        self.trees = trees;
    }

    /// How many trees are set.
    #[must_use]
    pub fn tree_count(&self) -> usize {
        self.trees.len()
    }

    /// The transforms of every tree of `species`, [`TRANSFORM_FLOATS`] numbers each,
    /// standing on the shown ground (on their own guessed base before there is any).
    #[must_use]
    pub fn tree_transforms(&self, species: TreeSpecies) -> Vec<f32> {
        let ground = |t: &Tree| {
            self.shown
                .as_ref()
                .map_or(t.base_m, |g| g.sample(t.at.0, -t.at.1))
        };
        self.trees
            .iter()
            .filter(|t| t.species == species)
            .flat_map(|t| tree_transform(t, ground(t)))
            .collect()
    }
}

#[cfg(test)]
mod tests;
