"""Writer for AC1 `.kn5` model files (version 6): the mirror of `stb_plus.core.kn5`.

Every record is encoded from the parsed values, never copied from `Node.raw`, so a
change to a value (a physics mesh's render flags) reaches the file, and the round
trip test proves the encoding: reading then writing each fixture gives back its
exact bytes. The layout is in sim-track-builder's `claude_log/archive/AC1_FORMAT_NOTES.md`.
"""

from __future__ import annotations

import numpy as np

from stb_plus.core.binary import FormatError, Writer
from stb_plus.core.kn5 import (
    MAGIC,
    MAX_DEPTH,
    NODE_DUMMY,
    NODE_MESH,
    PROPERTY_EXTRA_BYTES,
    SUPPORTED_VERSION,
    VERTEX_FLOATS,
    Kn5,
    Material,
    Mesh,
    Node,
    Texture,
)

MAX_MESH_VERTICES = 0xFFFF
"""Most vertices one mesh can address with 16-bit indices (AC1 limit, NFR-7)."""
MATRIX_SHAPE = (4, 4)
"""Shape of a dummy's transform."""


def write_kn5(kn5: Kn5) -> bytes:
    """The bytes of `kn5` as a version 6 file.

    Raises FormatError on anything the format cannot hold: another version, a mesh
    over 65,535 vertices, an index past its mesh, a material id past the material
    list, a property tail of the wrong size, or a tree deeper than the reader accepts.
    """
    # Step 1: header; version 6 carries one extra int32 after the version.
    if kn5.version != SUPPORTED_VERSION:
        raise FormatError(f"kn5 version {kn5.version} cannot be written")
    out = Writer()
    out.raw(MAGIC)
    out.i32(kn5.version)
    out.i32(kn5.extra or 0)
    # Step 2: textures, materials, then the node tree depth first.
    out.i32(len(kn5.textures))
    for texture in kn5.textures:
        _texture(out, texture)
    out.i32(len(kn5.materials))
    for material in kn5.materials:
        _material(out, material)
    _node(out, kn5.root, len(kn5.materials))
    return out.getvalue()


def _texture(out: Writer, texture: Texture) -> None:
    """Writes one texture record: kind, name, byte size, bytes."""
    out.i32(texture.kind)
    out.string(texture.name)
    out.i32(len(texture.data))
    out.raw(texture.data)


def _material(out: Writer, material: Material) -> None:
    """Writes one material record."""
    # Name, shader and flags.
    out.string(material.name)
    out.string(material.shader)
    out.u8(material.blend_mode)
    out.u8(int(material.alpha_tested))
    out.i32(material.depth_mode)
    # Float properties, each with its 36-byte tail (zeros for a property built in code).
    out.i32(len(material.properties))
    for key, value in material.properties.items():
        tail = material.property_tails.get(key, bytes(PROPERTY_EXTRA_BYTES))
        if len(tail) != PROPERTY_EXTRA_BYTES:
            raise FormatError(f"material {material.name!r}: tail of {key} is {len(tail)} bytes")
        out.string(key)
        out.f32(value)
        out.raw(tail)
    # Samplers: name, slot (its position when not given) and texture name.
    out.i32(len(material.samplers))
    for slot, (sampler, texture) in enumerate(material.samplers.items()):
        out.string(sampler)
        out.i32(material.sampler_slots.get(sampler, slot))
        out.string(texture)


def _node(out: Writer, node: Node, materials: int, depth: int = 0) -> None:
    """Writes a node record and, recursively, its children."""
    # Step 1: the common head, refusing what the reader would refuse.
    if depth > MAX_DEPTH:
        raise FormatError(f"node tree deeper than {MAX_DEPTH}")
    out.i32(node.kind)
    out.string(node.name)
    out.i32(len(node.children))
    out.u8(int(node.active))
    # Step 2: the payload for this node type.
    if node.kind == NODE_DUMMY and node.matrix is not None:
        out.array(_checked_shape(node.matrix, MATRIX_SHAPE, node.name), "f4")
    elif node.kind == NODE_MESH and node.mesh is not None:
        _mesh(out, node.name, node.mesh, materials)
    else:
        raise FormatError(f"node {node.name!r}: type {node.kind} without its payload")
    # Step 3: children follow their parent's record.
    for child in node.children:
        _node(out, child, materials, depth + 1)


def _mesh(out: Writer, name: str, mesh: Mesh, materials: int) -> None:
    """Writes a static mesh payload after checking it fits the format."""
    # Step 1: checks the format itself cannot express.
    vertices = _checked_shape(mesh.vertices, (len(mesh.vertices), VERTEX_FLOATS), name)
    indices = np.asarray(mesh.indices, dtype=np.int64)
    if len(vertices) > MAX_MESH_VERTICES:
        raise FormatError(f"mesh {name!r} has {len(vertices)} vertices, over {MAX_MESH_VERTICES}")
    if len(indices) and not 0 <= int(indices.min()) <= int(indices.max()) < len(vertices):
        raise FormatError(f"mesh {name!r} has an index outside its {len(vertices)} vertices")
    if not 0 <= mesh.material_id < materials:
        raise FormatError(f"mesh {name!r} uses material {mesh.material_id} of {materials}")
    # Step 2: flags, vertices, indices, then material, layer, LODs, sphere, renderable.
    out.pack("BBB", int(mesh.cast_shadows), int(mesh.visible), int(mesh.transparent))
    out.i32(len(vertices))
    out.array(vertices, "f4")
    out.i32(len(indices))
    out.array(indices, "u2")
    out.i32(mesh.material_id)
    out.i32(mesh.layer)
    out.pack("ff", mesh.lod_in, mesh.lod_out)
    out.pack("ffff", *mesh.sphere)
    out.u8(int(mesh.renderable))


def _checked_shape(values: np.ndarray, shape: tuple[int, ...], name: str) -> np.ndarray:
    """`values` as an array, or FormatError when its shape is not `shape`."""
    array = np.asarray(values)
    if array.shape != shape:
        raise FormatError(f"node {name!r}: shape {array.shape}, expected {shape}")
    return array
