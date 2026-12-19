"""A minimal glTF 2.0 binary writer for one mesh (the species LOD meshes).

The .stbg format asks for `.glb` meshes with named materials, float32 vertices and
32-bit indices (docs/stbg/0.1.0/FORMAT.md). A species mesh is one primitive with
positions, normals, UVs and triangles; its material is only a name, which the
manifest maps to a material of the package (no texture is embedded).
UVs are written as glTF has them (v down from the top), which is how the shapes keep them.
"""

from __future__ import annotations

import json
import struct
from dataclasses import dataclass

import numpy as np

from stb_plus.scatter import Shape

GLB_MAGIC = 0x46546C67
"""The ASCII word "glTF"."""
GLB_VERSION = 2
"""glTF container version."""
JSON_CHUNK, BIN_CHUNK = 0x4E4F534A, 0x004E4942
"""Chunk types "JSON" and "BIN"."""
FLOAT, UNSIGNED_INT = 5126, 5125
"""glTF component type codes."""
ARRAY_BUFFER, ELEMENT_ARRAY_BUFFER = 34962, 34963
"""glTF buffer view targets."""
ALIGN = 4
"""Chunk lengths are padded to this many bytes."""


@dataclass(frozen=True)
class MeshNames:
    """The names a .glb carries: its mesh, its one material and the tool that wrote it."""

    mesh: str
    material: str
    generator: str


def glb_bytes(shape: Shape, names: MeshNames) -> bytes:
    """The .glb file of `shape` as a mesh called `names.mesh` with one named material.

    The shape needs normals. Raises ValueError without them or with no triangles.
    """
    if shape.normals is None or len(shape.triangles) == 0:
        raise ValueError(f"{names.mesh}: a glb needs normals and at least one triangle")
    # Step 1: the binary chunk: positions, normals, UVs, indices, each 4-byte aligned already.
    arrays = [
        (shape.positions.astype("<f4"), FLOAT, "VEC3", ARRAY_BUFFER),
        (shape.normals.astype("<f4"), FLOAT, "VEC3", ARRAY_BUFFER),
        (shape.uvs.astype("<f4"), FLOAT, "VEC2", ARRAY_BUFFER),
        (shape.triangles.astype("<u4").reshape(-1), UNSIGNED_INT, "SCALAR", ELEMENT_ARRAY_BUFFER),
    ]
    blob = b"".join(array.tobytes() for array, *_ in arrays)
    # Step 2: the JSON that describes it.
    document = _document(arrays, names, len(blob))
    text = json.dumps(document, separators=(",", ":")).encode("utf-8")
    text += b" " * (-len(text) % ALIGN)
    blob += b"\0" * (-len(blob) % ALIGN)
    # Step 3: header and the two chunks.
    total = 12 + 8 + len(text) + 8 + len(blob)
    return (
        struct.pack("<III", GLB_MAGIC, GLB_VERSION, total)
        + struct.pack("<II", len(text), JSON_CHUNK) + text
        + struct.pack("<II", len(blob), BIN_CHUNK) + blob
    )  # fmt: skip


def _document(
    arrays: list[tuple[np.ndarray, int, str, int]], names: MeshNames, blob_length: int
) -> dict[str, object]:
    """The glTF JSON for the four arrays laid one after another in the binary chunk."""
    views, accessors, offset = [], [], 0
    for index, (array, component, kind, target) in enumerate(arrays):
        views.append(
            {"buffer": 0, "byteOffset": offset, "byteLength": array.nbytes, "target": target}
        )
        entry: dict[str, object] = {
            "bufferView": index, "componentType": component, "type": kind,
            "count": array.shape[0] if kind != "SCALAR" else array.size,
        }  # fmt: skip
        if kind == "VEC3" and index == 0:
            entry["min"], entry["max"] = array.min(axis=0).tolist(), array.max(axis=0).tolist()
        accessors.append(entry)
        offset += array.nbytes
    primitive = {
        "attributes": {"POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2},
        "indices": 3,
        "material": 0,
    }
    return {
        "asset": {"version": "2.0", "generator": names.generator},
        "scene": 0,
        "scenes": [{"nodes": [0]}],
        "nodes": [{"mesh": 0, "name": names.mesh}],
        "meshes": [{"name": names.mesh, "primitives": [primitive]}],
        "materials": [{"name": names.material, "doubleSided": True}],
        "buffers": [{"byteLength": blob_length}],
        "bufferViews": views,
        "accessors": accessors,
    }
