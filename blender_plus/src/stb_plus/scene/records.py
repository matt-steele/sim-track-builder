"""kn5 textures, materials, meshes and models as records Blender stores exactly.

A record is a dict of ints, floats, bools, strings and flat lists of one of those, the
values a Blender ID property holds without loss (floats are kept as doubles, so every
float32 read from a kn5 comes back the same). Bytes go as hex strings. Mesh vertices
become four float32 arrays (`split_vertices`): positions for the mesh itself, normals,
UVs and tangents for point attributes.
"""

from __future__ import annotations

from typing import Any

import numpy as np

from stb_plus.core import Material, Mesh, Texture

RECORD_KEY = "kn5"
"""ID property under which every Game datablock keeps its record."""
VERTEX_COLUMNS = {
    "position": slice(0, 3),
    "normal": slice(3, 6),
    "uv": slice(6, 8),
    "tangent": slice(8, 11),
}
"""Columns of a kn5 vertex (11 float32 values), by the part of the vertex they hold."""
VERTEX_WIDTH = 11
"""Floats per kn5 static-mesh vertex."""
TAIL_BYTES = 36
"""Bytes after each material property's float (vec2, vec3, vec4); zeros when built in code."""

Record = dict[str, Any]
"""One datablock's record: plain values only."""


def model_record(file: str, order: int, version: int, extra: int | None) -> Record:
    """The record of one kn5 file: its name in `models.ini`, its place and its header."""
    record: Record = {"file": file, "order": order, "version": version}
    # why: an ID property cannot hold None; a missing key means the header had no extra.
    if extra is not None:
        record["extra"] = extra
    return record


def texture_record(texture: Texture, model: str, index: int) -> Record:
    """The record of a texture (its bytes live in the image's packed file)."""
    return {"model": model, "index": index, "name": texture.name, "kind": texture.kind}


def texture_from_record(record: Record, data: bytes) -> Texture:
    """The texture a record and its packed bytes describe."""
    return Texture(int(record["kind"]), str(record["name"]), data)


def material_record(material: Material, model: str, index: int) -> Record:
    """The record of a material, properties and samplers as parallel lists in kn5 order."""
    properties = list(material.properties)
    samplers = list(material.samplers)
    zeros = bytes(TAIL_BYTES)
    return {
        "model": model,
        "index": index,
        "name": material.name,
        "shader": material.shader,
        "blendMode": material.blend_mode,
        "alphaTested": material.alpha_tested,
        "depthMode": material.depth_mode,
        "properties": properties,
        "values": [float(material.properties[key]) for key in properties],
        "tails": [material.property_tails.get(key, zeros).hex() for key in properties],
        "samplers": samplers,
        "slots": [material.sampler_slots.get(key, slot) for slot, key in enumerate(samplers)],
        "textures": [material.samplers[key] for key in samplers],
    }


def material_from_record(record: Record) -> Material:
    """The material a record describes; every slot and tail comes back explicit."""
    properties = [str(key) for key in record["properties"]]
    samplers = [str(key) for key in record["samplers"]]
    return Material(
        name=str(record["name"]),
        shader=str(record["shader"]),
        blend_mode=int(record["blendMode"]),
        alpha_tested=bool(record["alphaTested"]),
        depth_mode=int(record["depthMode"]),
        properties=dict(zip(properties, map(float, record["values"]), strict=True)),
        samplers=dict(zip(samplers, map(str, record["textures"]), strict=True)),
        property_tails={
            key: bytes.fromhex(str(tail))
            for key, tail in zip(properties, record["tails"], strict=True)
        },
        sampler_slots=dict(zip(samplers, map(int, record["slots"]), strict=True)),
    )


def mesh_record(mesh: Mesh) -> Record:
    """A mesh's flags, layer, LODs and sphere (its vertices and material live elsewhere)."""
    return {
        "castShadows": mesh.cast_shadows,
        "visible": mesh.visible,
        "transparent": mesh.transparent,
        "layer": mesh.layer,
        "lodIn": float(mesh.lod_in),
        "lodOut": float(mesh.lod_out),
        "sphere": [float(value) for value in mesh.sphere],
        "renderable": mesh.renderable,
    }


def mesh_from_record(
    record: Record, vertices: np.ndarray, indices: np.ndarray, material_id: int
) -> Mesh:
    """The mesh a record, its joined vertices, its indices and its material index describe."""
    sphere = tuple(float(value) for value in record["sphere"])
    if len(sphere) != 4:
        raise ValueError(f"a mesh sphere has 4 values, not {len(sphere)}")
    return Mesh(
        cast_shadows=bool(record["castShadows"]),
        visible=bool(record["visible"]),
        transparent=bool(record["transparent"]),
        vertices=vertices,
        indices=indices,
        material_id=material_id,
        layer=int(record["layer"]),
        lod_in=float(record["lodIn"]),
        lod_out=float(record["lodOut"]),
        sphere=(sphere[0], sphere[1], sphere[2], sphere[3]),
        renderable=bool(record["renderable"]),
    )


def split_vertices(vertices: np.ndarray) -> dict[str, np.ndarray]:
    """kn5 vertices (n, 11) as float32 arrays by part: position, normal, uv and tangent."""
    array = np.asarray(vertices, dtype=np.float32).reshape(-1, VERTEX_WIDTH)
    return {
        part: np.ascontiguousarray(array[:, columns]) for part, columns in VERTEX_COLUMNS.items()
    }


def joined_vertices(parts: dict[str, np.ndarray]) -> np.ndarray:
    """The (n, 11) float32 kn5 vertices from `split_vertices`' parts.

    Raises ValueError when a part is missing or the parts disagree on the count.
    """
    missing = sorted(set(VERTEX_COLUMNS) - set(parts))
    if missing:
        raise ValueError(f"vertex parts missing: {missing}")
    count = len(parts["position"])
    out = np.empty((count, VERTEX_WIDTH), dtype=np.float32)
    for part, columns in VERTEX_COLUMNS.items():
        width = columns.stop - columns.start
        values = np.asarray(parts[part], dtype=np.float32)
        if values.shape != (count, width):
            raise ValueError(f"vertex part {part} has shape {values.shape}, not {(count, width)}")
        out[:, columns] = values
    return out
