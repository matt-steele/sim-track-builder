//! Serialises a [`Kn5`] to `.kn5` version 6 bytes.

use super::binary::{ByteWriter, Kn5Error};
use super::model::{Kn5, Material, Mesh, Node, NodeKind, Texture};
use super::{MAGIC, MAX_MESH_VERTICES, VERSION};

/// Writes a whole `.kn5` file to bytes.
///
/// # Errors
/// [`Kn5Error::TooManyVertices`] if any mesh exceeds 65,535 vertices.
pub fn write_kn5(kn5: &Kn5) -> Result<Vec<u8>, Kn5Error> {
    // Header: magic, version, and the extra int that version 6 carries.
    let mut w = ByteWriter::default();
    w.buf.extend_from_slice(MAGIC);
    w.i32(VERSION);
    w.i32(0);
    // Textures, then materials, then the node tree from the root.
    w.i32(kn5.textures.len() as i32);
    kn5.textures.iter().for_each(|t| write_texture(&mut w, t));
    w.i32(kn5.materials.len() as i32);
    kn5.materials.iter().for_each(|m| write_material(&mut w, m));
    write_node(&mut w, &kn5.root)?;
    Ok(w.buf)
}

/// Writes one texture: type, name, byte size and raw bytes.
fn write_texture(w: &mut ByteWriter, t: &Texture) {
    w.i32(t.kind);
    w.string(&t.name);
    w.i32(t.data.len() as i32);
    w.buf.extend_from_slice(&t.data);
}

/// Writes one material with its properties and samplers.
fn write_material(w: &mut ByteWriter, m: &Material) {
    // Name, shader and render state.
    w.string(&m.name);
    w.string(&m.shader);
    w.u8(m.blend_mode);
    w.u8(u8::from(m.alpha_tested));
    w.i32(m.depth_mode);
    // Each property is a name, a scalar and 36 bytes of vectors.
    w.i32(m.properties.len() as i32);
    for p in &m.properties {
        w.string(&p.name);
        w.f32(p.value);
        w.f32s(&p.v2);
        w.f32s(&p.v3);
        w.f32s(&p.v4);
    }
    // Each sampler is a shader slot name, a slot index and a texture name.
    w.i32(m.samplers.len() as i32);
    for s in &m.samplers {
        w.string(&s.name);
        w.i32(s.slot);
        w.string(&s.texture);
    }
}

/// Writes a node and, depth first, all of its children.
fn write_node(w: &mut ByteWriter, node: &Node) -> Result<(), Kn5Error> {
    // Common header: type, name, child count, active flag.
    let node_type = match node.kind {
        NodeKind::Dummy { .. } => 1,
        NodeKind::Mesh(_) => 2,
    };
    w.i32(node_type);
    w.string(&node.name);
    w.i32(node.children.len() as i32);
    w.u8(u8::from(node.active));
    // Type-specific payload.
    match &node.kind {
        NodeKind::Dummy { matrix } => w.f32s(matrix),
        NodeKind::Mesh(mesh) => write_mesh(w, &node.name, mesh)?,
    }
    // Children follow their parent directly.
    for child in &node.children {
        write_node(w, child)?;
    }
    Ok(())
}

/// Writes a mesh payload: flags, vertices, indices, material and bounds.
fn write_mesh(w: &mut ByteWriter, name: &str, m: &Mesh) -> Result<(), Kn5Error> {
    // Indices are u16, so refuse meshes that cannot be addressed.
    if m.vertices.len() > MAX_MESH_VERTICES {
        return Err(Kn5Error::TooManyVertices(name.to_owned()));
    }
    w.u8(u8::from(m.cast_shadows));
    w.u8(u8::from(m.visible));
    w.u8(u8::from(m.transparent));
    // 44 bytes per vertex: position, normal, uv, tangent.
    w.i32(m.vertices.len() as i32);
    for v in &m.vertices {
        w.f32s(&v.position);
        w.f32s(&v.normal);
        w.f32s(&v.uv);
        w.f32s(&v.tangent);
    }
    w.i32(m.indices.len() as i32);
    m.indices
        .iter()
        .for_each(|i| w.buf.extend_from_slice(&i.to_le_bytes()));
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
