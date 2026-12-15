//! Engine-free preparation of a `.kn5` for drawing (VIZ visual checks): the node tree is
//! flattened into world-space meshes with one flat colour each, so the Godot side only has
//! to copy arrays into an `ArrayMesh`. Flat unlit colours keep screenshots identical
//! across GPUs and drivers, which is what lets CI compare them against goldens.

use std::path::Path;

use stb_core::kn5::{IDENTITY, Kn5, Mesh, Node, NodeKind, read_kn5};

/// Colour for a mesh whose name matches no known surface (a mid grey).
pub const DEFAULT_COLOUR: [f32; 3] = [0.5, 0.5, 0.5];

/// Surface keys found in mesh names and the colour each is drawn in. Order matters only
/// for names that hold two keys (the first match wins).
pub const SURFACE_COLOURS: [(&str, [f32; 3]); 6] = [
    ("ROAD", [0.25, 0.25, 0.27]),
    ("GRASS", [0.20, 0.50, 0.20]),
    ("KERB", [0.80, 0.15, 0.15]),
    ("SAND", [0.80, 0.70, 0.45]),
    ("WALL", [0.70, 0.70, 0.72]),
    ("PIT", [0.35, 0.35, 0.40]),
];

/// One mesh ready to draw: world-space vertices, a triangle list and a colour.
#[derive(Debug, Clone, PartialEq)]
pub struct DrawMesh {
    /// The node's name, for diagnostics.
    pub name: String,
    /// Vertex positions in world space, metres, Y up.
    pub positions: Vec<[f32; 3]>,
    /// Unit normals in world space, one per position.
    pub normals: Vec<[f32; 3]>,
    /// Triangle list indices into `positions`.
    pub indices: Vec<u32>,
    /// Flat colour from the surface the mesh name mentions.
    pub colour: [f32; 3],
}

/// The flat colour for a mesh name: the first surface key it contains, else the default.
#[must_use]
pub fn surface_colour(name: &str) -> [f32; 3] {
    // Names look like `01ROAD1`; match case-insensitively so `road` works too.
    let upper = name.to_ascii_uppercase();
    SURFACE_COLOURS
        .iter()
        .find(|(key, _)| upper.contains(key))
        .map_or(DEFAULT_COLOUR, |(_, colour)| *colour)
}

/// `a * b` for row-major 4x4 matrices with row vectors (`p' = p * M`): `a` applied first.
#[must_use]
pub fn mat_mul(a: &[f32; 16], b: &[f32; 16]) -> [f32; 16] {
    let mut out = [0.0; 16];
    for row in 0..4 {
        for col in 0..4 {
            // Dot the row of `a` with the column of `b`.
            out[row * 4 + col] = (0..4).map(|k| a[row * 4 + k] * b[k * 4 + col]).sum();
        }
    }
    out
}

/// Moves a point by the matrix, translation in the last row.
fn transform_point(m: &[f32; 16], p: [f32; 3]) -> [f32; 3] {
    let col = |c: usize| p[0] * m[c] + p[1] * m[4 + c] + p[2] * m[8 + c] + m[12 + c];
    [col(0), col(1), col(2)]
}

/// Turns a direction by the matrix's rotation part and renormalises (scale is uniform in our files).
fn transform_dir(m: &[f32; 16], d: [f32; 3]) -> [f32; 3] {
    let col = |c: usize| d[0] * m[c] + d[1] * m[4 + c] + d[2] * m[8 + c];
    let v = [col(0), col(1), col(2)];
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    // A degenerate normal stays as it is rather than becoming NaN.
    if len > f32::EPSILON {
        [v[0] / len, v[1] / len, v[2] / len]
    } else {
        v
    }
}

/// Converts one mesh node under `world` into a [`DrawMesh`].
fn draw_mesh(name: &str, mesh: &Mesh, world: &[f32; 16]) -> DrawMesh {
    DrawMesh {
        name: name.to_owned(),
        positions: mesh
            .vertices
            .iter()
            .map(|v| transform_point(world, v.position))
            .collect(),
        normals: mesh
            .vertices
            .iter()
            .map(|v| transform_dir(world, v.normal))
            .collect(),
        indices: mesh.indices.iter().map(|&i| u32::from(i)).collect(),
        colour: surface_colour(name),
    }
}

/// Collects the drawable meshes under `node`, carrying the parent's transform down.
fn collect(node: &Node, parent: &[f32; 16], out: &mut Vec<DrawMesh>) {
    // Inactive nodes hide their whole subtree.
    if !node.active {
        return;
    }
    let world = match &node.kind {
        NodeKind::Dummy { matrix } => mat_mul(matrix, parent),
        NodeKind::Mesh(mesh) => {
            // Hidden meshes (collision only) and non-renderable ones are not drawn.
            if mesh.visible && mesh.renderable {
                out.push(draw_mesh(&node.name, mesh, parent));
            }
            *parent
        }
    };
    for child in &node.children {
        collect(child, &world, out);
    }
}

/// Every drawable mesh of the file in world space, in file order.
#[must_use]
pub fn flatten(kn5: &Kn5) -> Vec<DrawMesh> {
    let mut out = Vec::new();
    collect(&kn5.root, &IDENTITY, &mut out);
    out
}

/// Reads a `.kn5` from disk and flattens it.
///
/// # Errors
/// The file cannot be read or is not a valid `.kn5`; the message says which.
pub fn load_file(path: &Path) -> Result<Vec<DrawMesh>, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let kn5 = read_kn5(&bytes).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(flatten(&kn5))
}

#[cfg(test)]
mod tests {
    use super::*;
    use stb_core::kn5::{Material, Vertex, write_kn5};

    /// A one-triangle mesh with the given visibility.
    fn triangle(visible: bool) -> Mesh {
        let v = |x: f32| Vertex {
            position: [x, 0.0, 0.0],
            normal: [0.0, 1.0, 0.0],
            ..Vertex::default()
        };
        Mesh {
            cast_shadows: false,
            visible,
            transparent: false,
            vertices: vec![v(0.0), v(1.0), v(2.0)],
            indices: vec![0, 1, 2],
            material: 0,
            layer: 0,
            lod_in: 0.0,
            lod_out: 0.0,
            bounds_center: [0.0; 3],
            bounds_radius: 1.0,
            renderable: true,
        }
    }

    /// A translation matrix (last row).
    fn shift(x: f32, y: f32, z: f32) -> [f32; 16] {
        let mut m = IDENTITY;
        m[12..15].copy_from_slice(&[x, y, z]);
        m
    }

    #[test]
    fn surface_colour_matches_keys_and_falls_back() {
        // Each key maps to its colour, case-insensitively; unknown names are grey.
        assert_eq!(surface_colour("01ROAD1"), SURFACE_COLOURS[0].1);
        assert_eq!(surface_colour("12grass3"), SURFACE_COLOURS[1].1);
        assert_eq!(surface_colour("tree"), DEFAULT_COLOUR);
    }

    #[test]
    fn mat_mul_applies_the_left_matrix_first() {
        // Moving by 1 then by 2 along X lands at 3, and identity changes nothing.
        let m = mat_mul(&shift(1.0, 0.0, 0.0), &shift(2.0, 0.0, 0.0));
        assert_eq!(m[12], 3.0);
        assert_eq!(mat_mul(&IDENTITY, &m), m);
    }

    #[test]
    fn transform_dir_keeps_unit_length_and_survives_zero() {
        // A pure translation leaves a direction alone; a zero vector does not become NaN.
        assert_eq!(
            transform_dir(&shift(5.0, 5.0, 5.0), [0.0, 1.0, 0.0]),
            [0.0, 1.0, 0.0]
        );
        assert_eq!(transform_dir(&IDENTITY, [0.0; 3]), [0.0; 3]);
        // Scaling by 2 is undone by the renormalise.
        let mut scale = IDENTITY;
        scale[5] = 2.0;
        assert_eq!(transform_dir(&scale, [0.0, 1.0, 0.0]), [0.0, 1.0, 0.0]);
    }

    #[test]
    fn flatten_applies_parent_transforms_and_skips_hidden() {
        // A shifted dummy holds one visible and one hidden mesh, and an inactive subtree.
        let mut group = Node::dummy("group", shift(10.0, 0.0, 0.0));
        group.children.push(Node::mesh("01ROAD1", triangle(true)));
        group.children.push(Node::mesh("1WALL1", triangle(false)));
        let mut off = Node::mesh("off", triangle(true));
        off.active = false;
        group.children.push(off);
        let mut kn5 = Kn5::default();
        kn5.root.children.push(group);
        let meshes = flatten(&kn5);
        assert_eq!(meshes.len(), 1);
        assert_eq!(meshes[0].name, "01ROAD1");
        // Shifted by the group, indices widened.
        assert_eq!(meshes[0].positions[1], [11.0, 0.0, 0.0]);
        assert_eq!(meshes[0].indices, vec![0, 1, 2]);
        assert_eq!(meshes[0].colour, SURFACE_COLOURS[0].1);
    }

    #[test]
    fn load_file_reads_a_written_kn5_and_reports_errors() {
        // Round trip through a real file, then a missing file and a garbage file.
        let dir = tempfile::tempdir().unwrap();
        let mut kn5 = Kn5::default();
        // Meshes must point at a material to be written.
        kn5.materials.push(Material {
            name: "m".to_owned(),
            shader: "ksPerPixel".to_owned(),
            blend_mode: 0,
            alpha_tested: false,
            depth_mode: 0,
            properties: Vec::new(),
            samplers: Vec::new(),
        });
        kn5.root
            .children
            .push(Node::mesh("01ROAD1", triangle(true)));
        let path = dir.path().join("t.kn5");
        std::fs::write(&path, write_kn5(&kn5).unwrap()).unwrap();
        assert_eq!(load_file(&path).unwrap().len(), 1);
        assert!(
            load_file(&dir.path().join("missing.kn5"))
                .unwrap_err()
                .contains("cannot read")
        );
        let bad = dir.path().join("bad.kn5");
        std::fs::write(&bad, b"nope").unwrap();
        assert!(load_file(&bad).is_err());
    }
}
