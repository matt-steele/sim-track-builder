//! In-memory model of a `.kn5` file: textures, materials and the node tree.

/// A whole `.kn5` file.
#[derive(Debug, Clone, PartialEq)]
pub struct Kn5 {
    /// File version (5 or 6). Kept so a file re-reads and re-writes unchanged.
    pub version: i32,
    /// The extra header `i32` that versions above 5 carry (0 in every file seen so far).
    pub header_extra: i32,
    /// Embedded textures, usually DDS files, referenced by name from samplers.
    pub textures: Vec<Texture>,
    /// Materials, referenced by index from each mesh.
    pub materials: Vec<Material>,
    /// The root of the node tree.
    pub root: Node,
}

impl Default for Kn5 {
    /// An empty version 6 file with an identity root.
    fn default() -> Self {
        Self {
            version: super::VERSION,
            header_extra: 0,
            textures: Vec::new(),
            materials: Vec::new(),
            root: Node::default(),
        }
    }
}

/// One embedded texture.
#[derive(Debug, Clone, PartialEq)]
pub struct Texture {
    /// Texture type flag as stored in the file (1 in every file seen so far).
    pub kind: i32,
    /// File name, such as `road.dds`; samplers refer to it by this name.
    pub name: String,
    /// The raw texture file bytes (a whole DDS file).
    pub data: Vec<u8>,
}

/// A material: an AC shader name plus its properties and texture samplers.
#[derive(Debug, Clone, PartialEq)]
pub struct Material {
    /// Material name, unique within the file.
    pub name: String,
    /// AC shader name, such as `ksPerPixel`.
    pub shader: String,
    /// Blend mode: 0 opaque, 1 alpha blend, 2 alpha to coverage.
    pub blend_mode: u8,
    /// Whether alpha testing is on.
    pub alpha_tested: bool,
    /// Depth mode: 0 normal, 1 no depth test, 2 depth test without writing.
    pub depth_mode: i32,
    /// Shader properties such as `ksDiffuse`.
    pub properties: Vec<MaterialProperty>,
    /// Texture bindings such as `txDiffuse`.
    pub samplers: Vec<Sampler>,
}

/// One shader property. Most only use `value`; the vectors are kept for round trips.
#[derive(Debug, Clone, PartialEq)]
pub struct MaterialProperty {
    /// Property name, such as `ksAmbient`.
    pub name: String,
    /// Scalar value.
    pub value: f32,
    /// Two-component value.
    pub v2: [f32; 2],
    /// Three-component value.
    pub v3: [f32; 3],
    /// Four-component value.
    pub v4: [f32; 4],
}

impl MaterialProperty {
    /// A scalar property with the vector values zeroed.
    #[must_use]
    pub fn scalar(name: &str, value: f32) -> Self {
        // Only the scalar matters to AC's simple shaders, so zero the rest.
        Self {
            name: name.to_owned(),
            value,
            v2: [0.0; 2],
            v3: [0.0; 3],
            v4: [0.0; 4],
        }
    }
}

/// A texture binding on a material.
#[derive(Debug, Clone, PartialEq)]
pub struct Sampler {
    /// Shader sampler name, such as `txDiffuse`.
    pub name: String,
    /// Texture slot index.
    pub slot: i32,
    /// Name of the texture in [`Kn5::textures`].
    pub texture: String,
}

/// One node of the tree: a transform (dummy) or a mesh, with children.
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    /// Node name. Gameplay names such as `AC_START_0` or `1ROAD` drive AC's behaviour.
    pub name: String,
    /// Whether the node is active.
    pub active: bool,
    /// What the node holds.
    pub kind: NodeKind,
    /// Child nodes, in file order.
    pub children: Vec<Node>,
}

impl Default for Node {
    /// An active identity transform with no name and no children.
    fn default() -> Self {
        Self::dummy("", IDENTITY)
    }
}

impl Node {
    /// A transform node with the given row-major 4x4 matrix and no children.
    #[must_use]
    pub fn dummy(name: &str, matrix: [f32; 16]) -> Self {
        // Dummies are always active when we create them.
        Self {
            name: name.to_owned(),
            active: true,
            kind: NodeKind::Dummy { matrix },
            children: Vec::new(),
        }
    }

    /// A mesh node with no children.
    #[must_use]
    pub fn mesh(name: &str, mesh: Mesh) -> Self {
        // Mesh nodes never have children in the files we write.
        Self {
            name: name.to_owned(),
            active: true,
            kind: NodeKind::Mesh(Box::new(mesh)),
            children: Vec::new(),
        }
    }

    /// Every node in the tree, depth first, starting with this one.
    #[must_use]
    pub fn walk(&self) -> Vec<&Node> {
        // Pop from an explicit stack, pushing children in reverse so the first is visited next.
        let mut out = Vec::new();
        let mut stack = vec![self];
        while let Some(node) = stack.pop() {
            out.push(node);
            stack.extend(node.children.iter().rev());
        }
        out
    }
}

/// The identity matrix, row-major.
pub const IDENTITY: [f32; 16] = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];

/// The payload of a node.
#[derive(Debug, Clone, PartialEq)]
pub enum NodeKind {
    /// Node type 1: a transform, as a row-major 4x4 matrix (translation in the last row).
    Dummy {
        /// The 16 matrix values in file order.
        matrix: [f32; 16],
    },
    /// Node type 2: a static mesh.
    Mesh(Box<Mesh>),
}

/// A static mesh (node type 2).
// The flags mirror separate bytes in the file, so they stay plain bools.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, PartialEq)]
pub struct Mesh {
    /// Whether the mesh casts shadows.
    pub cast_shadows: bool,
    /// Whether the mesh is drawn. Collision-only meshes can be hidden.
    pub visible: bool,
    /// Whether the mesh is transparent.
    pub transparent: bool,
    /// Vertices; at most [`super::MAX_MESH_VERTICES`].
    pub vertices: Vec<Vertex>,
    /// Triangle list indices into `vertices`.
    pub indices: Vec<u16>,
    /// Index into [`Kn5::materials`].
    pub material: i32,
    /// Render layer.
    pub layer: i32,
    /// Distance in metres at which the mesh starts drawing.
    pub lod_in: f32,
    /// Distance in metres at which the mesh stops drawing.
    pub lod_out: f32,
    /// Bounding sphere centre, metres.
    pub bounds_center: [f32; 3],
    /// Bounding sphere radius, metres.
    pub bounds_radius: f32,
    /// Whether the mesh is renderable.
    pub renderable: bool,
}

/// One mesh vertex (44 bytes in the file).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vertex {
    /// Position, metres.
    pub position: [f32; 3],
    /// Unit normal.
    pub normal: [f32; 3],
    /// Texture coordinates.
    pub uv: [f32; 2],
    /// Unit tangent.
    pub tangent: [f32; 3],
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scalar_property_zeroes_the_vectors() {
        // Only the scalar is set.
        let p = MaterialProperty::scalar("ksDiffuse", 0.5);
        assert_eq!((p.name.as_str(), p.value), ("ksDiffuse", 0.5));
        assert_eq!((p.v2, p.v3, p.v4), ([0.0; 2], [0.0; 3], [0.0; 4]));
    }

    #[test]
    fn mesh_node_wraps_the_mesh() {
        // A mesh node is active, childless and holds the mesh it was given.
        let mesh = Mesh {
            cast_shadows: false,
            visible: true,
            transparent: false,
            vertices: vec![Vertex::default()],
            indices: vec![],
            material: 2,
            layer: 0,
            lod_in: 0.0,
            lod_out: 0.0,
            bounds_center: [0.0; 3],
            bounds_radius: 0.0,
            renderable: true,
        };
        let node = Node::mesh("1ROAD", mesh.clone());
        assert!(node.active && node.children.is_empty());
        assert_eq!(node.kind, NodeKind::Mesh(Box::new(mesh)));
    }
}
