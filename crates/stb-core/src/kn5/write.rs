//! Serialises a [`Kn5`] to `.kn5` bytes.

use super::binary::{ByteWriter, Kn5Error};
use super::model::{Kn5, Material, Mesh, Node, NodeKind, Texture};
use super::{MAGIC, MAX_MESH_VERTICES, MAX_NODE_DEPTH, MIN_VERSION};

/// Writes a whole `.kn5` file to bytes, using the version stored in `kn5`.
///
/// # Errors
/// - [`Kn5Error::UnsupportedVersion`] for a version this crate cannot write.
/// - [`Kn5Error::TooManyVertices`], [`Kn5Error::IndexOutOfRange`] or
///   [`Kn5Error::NotTriangles`] for a mesh that AC could not draw.
/// - [`Kn5Error::TooDeep`] or [`Kn5Error::TooLarge`] for trees or lists past the format's limits.
pub fn write_kn5(kn5: &Kn5) -> Result<Vec<u8>, Kn5Error> {
    // Header: magic, version, and the extra int that versions above 5 carry.
    if !(MIN_VERSION..=super::VERSION).contains(&kn5.version) {
        return Err(Kn5Error::UnsupportedVersion(kn5.version));
    }
    let mut w = ByteWriter::default();
    w.buf.extend_from_slice(MAGIC);
    w.i32(kn5.version);
    if kn5.version > MIN_VERSION {
        w.i32(kn5.header_extra);
    }
    // Textures, then materials, then the node tree from the root.
    w.len("texture", kn5.textures.len())?;
    for t in &kn5.textures {
        write_texture(&mut w, t)?;
    }
    w.len("material", kn5.materials.len())?;
    for m in &kn5.materials {
        write_material(&mut w, m)?;
    }
    write_node(&mut w, &kn5.root, 1)?;
    Ok(w.buf)
}

/// Writes one texture: type, name, byte size and raw bytes.
fn write_texture(w: &mut ByteWriter, t: &Texture) -> Result<(), Kn5Error> {
    w.i32(t.kind);
    w.string(&t.name)?;
    w.len("texture byte", t.data.len())?;
    w.buf.extend_from_slice(&t.data);
    Ok(())
}

/// Writes one material with its properties and samplers.
fn write_material(w: &mut ByteWriter, m: &Material) -> Result<(), Kn5Error> {
    // Name, shader and render state.
    w.string(&m.name)?;
    w.string(&m.shader)?;
    w.u8(m.blend_mode);
    w.u8(u8::from(m.alpha_tested));
    w.i32(m.depth_mode);
    // Each property is a name, a scalar and 36 bytes of vectors.
    w.len("property", m.properties.len())?;
    for p in &m.properties {
        w.string(&p.name)?;
        w.f32(p.value);
        w.f32s(&p.v2);
        w.f32s(&p.v3);
        w.f32s(&p.v4);
    }
    // Each sampler is a shader slot name, a slot index and a texture name.
    w.len("sampler", m.samplers.len())?;
    for s in &m.samplers {
        w.string(&s.name)?;
        w.i32(s.slot);
        w.string(&s.texture)?;
    }
    Ok(())
}

/// Writes a node at nesting level `depth` (root is 1) and, depth first, its children.
fn write_node(w: &mut ByteWriter, node: &Node, depth: usize) -> Result<(), Kn5Error> {
    // Refuse trees the reader would refuse.
    if depth > MAX_NODE_DEPTH {
        return Err(Kn5Error::TooDeep);
    }
    // Common header: type, name, child count, active flag.
    let node_type = match node.kind {
        NodeKind::Dummy { .. } => 1,
        NodeKind::Mesh(_) => 2,
    };
    w.i32(node_type);
    w.string(&node.name)?;
    w.len("child", node.children.len())?;
    w.u8(u8::from(node.active));
    // Type-specific payload.
    match &node.kind {
        NodeKind::Dummy { matrix } => w.f32s(matrix),
        NodeKind::Mesh(mesh) => write_mesh(w, &node.name, mesh)?,
    }
    // Children follow their parent directly.
    for child in &node.children {
        write_node(w, child, depth + 1)?;
    }
    Ok(())
}

/// Checks a mesh is drawable: under the vertex limit, a whole number of
/// triangles, and every index pointing at a vertex.
fn validate_mesh(name: &str, m: &Mesh) -> Result<(), Kn5Error> {
    if m.vertices.len() > MAX_MESH_VERTICES {
        return Err(Kn5Error::TooManyVertices(name.to_owned()));
    }
    if !m.indices.len().is_multiple_of(3) {
        return Err(Kn5Error::NotTriangles(name.to_owned()));
    }
    if m.indices
        .iter()
        .any(|&i| usize::from(i) >= m.vertices.len())
    {
        return Err(Kn5Error::IndexOutOfRange(name.to_owned()));
    }
    Ok(())
}

/// Writes a mesh payload: flags, vertices, indices, material and bounds.
fn write_mesh(w: &mut ByteWriter, name: &str, m: &Mesh) -> Result<(), Kn5Error> {
    validate_mesh(name, m)?;
    w.u8(u8::from(m.cast_shadows));
    w.u8(u8::from(m.visible));
    w.u8(u8::from(m.transparent));
    // Vertices: position, normal, uv, tangent.
    w.len("vertex", m.vertices.len())?;
    for v in &m.vertices {
        w.f32s(&v.position);
        w.f32s(&v.normal);
        w.f32s(&v.uv);
        w.f32s(&v.tangent);
    }
    w.len("index", m.indices.len())?;
    for i in &m.indices {
        w.buf.extend_from_slice(&i.to_le_bytes());
    }
    // Material, layer, LOD range, bounding sphere and the renderable flag.
    w.i32(m.material);
    w.i32(m.layer);
    w.f32(m.lod_in);
    w.f32(m.lod_out);
    w.f32s(&m.bounds_center);
    w.f32(m.bounds_radius);
    w.u8(u8::from(m.renderable));
    Ok(())
}
