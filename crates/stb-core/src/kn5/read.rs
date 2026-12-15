//! Parses `.kn5` bytes into a [`Kn5`]. Used to re-read every export and to
//! load tracks back into the app for preview.

use super::MAGIC;
use super::binary::{ByteReader, Kn5Error};
use super::model::{
    Kn5, Material, MaterialProperty, Mesh, Node, NodeKind, Sampler, Texture, Vertex,
};

/// Reads a whole `.kn5` file. Versions 5 and 6 are accepted.
///
/// # Errors
/// Any [`Kn5Error`] if the bytes are truncated, malformed, contain skinned
/// meshes, or have bytes left after the node tree.
pub fn read_kn5(data: &[u8]) -> Result<Kn5, Kn5Error> {
    // Header: magic, version, and the extra int after version 5.
    let mut r = ByteReader::new(data);
    if r.bytes(MAGIC.len())? != MAGIC {
        return Err(Kn5Error::BadMagic);
    }
    if r.i32()? > 5 {
        r.i32()?;
    }
    // Textures and materials are flat lists; the node tree is recursive.
    let textures = read_list(&mut r, "texture", 12, read_texture)?;
    let materials = read_list(&mut r, "material", 18, read_material)?;
    let root = read_node(&mut r)?;
    // A well-formed file ends exactly after the tree.
    if r.remaining() > 0 {
        return Err(Kn5Error::TrailingBytes(r.remaining()));
    }
    Ok(Kn5 {
        textures,
        materials,
        root,
    })
}

/// Reads an `i32` count followed by that many items.
fn read_list<T>(
    r: &mut ByteReader,
    what: &'static str,
    min_item_bytes: usize,
    item: fn(&mut ByteReader) -> Result<T, Kn5Error>,
) -> Result<Vec<T>, Kn5Error> {
    let n = r.count(what, min_item_bytes)?;
    (0..n).map(|_| item(r)).collect()
}

/// Reads one texture.
fn read_texture(r: &mut ByteReader) -> Result<Texture, Kn5Error> {
    let kind = r.i32()?;
    let name = r.string()?;
    let size = r.count("texture byte", 1)?;
    let data = r.bytes(size)?.to_vec();
    Ok(Texture { kind, name, data })
}

/// Reads one material with its properties and samplers.
fn read_material(r: &mut ByteReader) -> Result<Material, Kn5Error> {
    Ok(Material {
        name: r.string()?,
        shader: r.string()?,
        blend_mode: r.u8()?,
        alpha_tested: r.u8()? != 0,
        depth_mode: r.i32()?,
        properties: read_list(r, "property", 44, read_property)?,
        samplers: read_list(r, "sampler", 12, read_sampler)?,
    })
}

/// Reads one material property: name, scalar and 36 bytes of vectors.
fn read_property(r: &mut ByteReader) -> Result<MaterialProperty, Kn5Error> {
    Ok(MaterialProperty {
        name: r.string()?,
        value: r.f32()?,
        v2: r.f32s()?,
        v3: r.f32s()?,
        v4: r.f32s()?,
    })
}

/// Reads one texture sampler binding.
fn read_sampler(r: &mut ByteReader) -> Result<Sampler, Kn5Error> {
    Ok(Sampler {
        name: r.string()?,
        slot: r.i32()?,
        texture: r.string()?,
    })
}

/// Reads a node and, depth first, all of its children.
fn read_node(r: &mut ByteReader) -> Result<Node, Kn5Error> {
    // Common header.
    let node_type = r.i32()?;
    let name = r.string()?;
    let child_count = r.count("child", 13)?;
    let active = r.u8()? != 0;
    // Type-specific payload.
    let kind = match node_type {
        1 => NodeKind::Dummy { matrix: r.f32s()? },
        2 => NodeKind::Mesh(Box::new(read_mesh(r)?)),
        other => return Err(Kn5Error::UnsupportedNode(other)),
    };
    let children = (0..child_count)
        .map(|_| read_node(r))
        .collect::<Result<_, _>>()?;
    Ok(Node {
        name,
        active,
        kind,
        children,
    })
}

/// Reads a mesh payload.
fn read_mesh(r: &mut ByteReader) -> Result<Mesh, Kn5Error> {
    // Flags, then 44-byte vertices and u16 indices.
    let (cast_shadows, visible, transparent) = (r.u8()? != 0, r.u8()? != 0, r.u8()? != 0);
    let vertices = read_list(r, "vertex", 44, read_vertex)?;
    let index_count = r.count("index", 2)?;
    let indices = r
        .bytes(index_count * 2)?
        .chunks_exact(2)
        .map(|b| u16::from_le_bytes([b[0], b[1]]))
        .collect();
    // Material, layer, LOD, bounds and renderable flag.
    Ok(Mesh {
        cast_shadows,
        visible,
        transparent,
        vertices,
        indices,
        material: r.i32()?,
        layer: r.i32()?,
        lod_in: r.f32()?,
        lod_out: r.f32()?,
        bounds_center: r.f32s()?,
        bounds_radius: r.f32()?,
        renderable: r.u8()? != 0,
    })
}

/// Reads one 44-byte vertex.
fn read_vertex(r: &mut ByteReader) -> Result<Vertex, Kn5Error> {
    Ok(Vertex {
        position: r.f32s()?,
        normal: r.f32s()?,
        uv: r.f32s()?,
        tangent: r.f32s()?,
    })
}
