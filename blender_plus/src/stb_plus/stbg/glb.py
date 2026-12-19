"""A glTF 2.0 binary (`.glb`) for one mesh with one material, written without a library.

The `.stbg` spec wants meshes as GLB in object space (Y up, right-handed: the kn5 frame
needs no conversion), float32 vertices and 32-bit indices (no AC1 16-bit limit). The
runtime owns the shader, so the only material data in the file is its name; the
handoff maps that name to a material intent.
"""

from __future__ import annotations

import json
import struct
from dataclasses import dataclass

import numpy as np

MAGIC = 0x46546C67
"""`glTF` as a little-endian u32."""
VERSION = 2
"""glTF container version."""
CHUNK_JSON = 0x4E4F534A
"""Chunk type `JSON`."""
CHUNK_BIN = 0x004E4942
"""Chunk type `BIN\\0`."""
ALIGN = 4
"""Chunks are padded to this many bytes."""
FLOAT32 = 5126
"""glTF component type of float32."""
UINT32 = 5125
"""glTF component type of uint32."""
ARRAY_BUFFER = 34962
"""Buffer view target of vertex data."""
ELEMENT_ARRAY_BUFFER = 34963
"""Buffer view target of indices."""
GENERATOR = "stb-plus .stbg handoff"
"""`asset.generator` of every file written."""


def _padded(data: bytes, fill: bytes) -> bytes:
    """`data` extended with `fill` to a multiple of `ALIGN` bytes."""
    return data + fill * (-len(data) % ALIGN)


def _accessor(view: int, count: int, kind: str, component: int) -> dict[str, object]:
    """One accessor over buffer view `view`."""
    return {"bufferView": view, "componentType": component, "count": count, "type": kind}


@dataclass(frozen=True)
class MeshArrays:
    """A triangle mesh as arrays: positions (n, 3), normals (n, 3), UVs (n, 2), indices."""

    positions: np.ndarray
    normals: np.ndarray
    uvs: np.ndarray
    indices: np.ndarray


def _scene(arrays: tuple[np.ndarray, ...], material: str) -> dict[str, object]:
    """The glTF JSON for position, normal, UV and index arrays stored back to back."""
    pos, nor, tex, tri = arrays
    views, offset = [], 0
    targets = (ARRAY_BUFFER, ARRAY_BUFFER, ARRAY_BUFFER, ELEMENT_ARRAY_BUFFER)
    for array, target in zip(arrays, targets, strict=True):
        views.append(
            {"buffer": 0, "byteOffset": offset, "byteLength": array.nbytes, "target": target}
        )
        offset += array.nbytes
    count = len(pos)
    first = _accessor(0, count, "VEC3", FLOAT32)
    if count:
        first |= {"min": pos.min(0).tolist(), "max": pos.max(0).tolist()}
    attributes = {"POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2}
    return {
        "asset": {"version": "2.0", "generator": GENERATOR},
        "scene": 0,
        "scenes": [{"nodes": [0]}],
        "nodes": [{"mesh": 0}],
        "meshes": [{"primitives": [{"attributes": attributes, "indices": 3, "material": 0}]}],
        "materials": [{"name": material}],
        "buffers": [{"byteLength": offset}],
        "bufferViews": views,
        "accessors": [
            first,
            _accessor(1, len(nor), "VEC3", FLOAT32),
            _accessor(2, len(tex), "VEC2", FLOAT32),
            _accessor(3, len(tri), "SCALAR", UINT32),
        ],
    }


def glb_bytes(mesh: MeshArrays, material: str) -> bytes:
    """The GLB of one triangle mesh with one material.

    `indices` is a flat array of vertex numbers, three per triangle. Raises ValueError
    when the arrays disagree on the vertex count, an index is out of range or the index
    count is not a multiple of three.
    """
    pos = np.ascontiguousarray(mesh.positions, dtype="<f4").reshape(-1, 3)
    nor = np.ascontiguousarray(mesh.normals, dtype="<f4").reshape(-1, 3)
    tex = np.ascontiguousarray(mesh.uvs, dtype="<f4").reshape(-1, 2)
    tri = np.ascontiguousarray(mesh.indices, dtype="<u4").ravel()
    if len(nor) != len(pos) or len(tex) != len(pos):
        raise ValueError("positions, normals and UVs must have the same vertex count")
    if len(tri) % 3 or (len(tri) and int(tri.max()) >= len(pos)):
        raise ValueError("indices must be whole triangles of existing vertices")
    arrays = (pos, nor, tex, tri)
    return _container(_scene(arrays, material), b"".join(a.tobytes() for a in arrays))


def _container(document: dict[str, object], body: bytes) -> bytes:
    """The GLB file around a JSON document and its binary buffer."""
    text = _padded(json.dumps(document, separators=(",", ":")).encode("utf-8"), b" ")
    binary = _padded(body, b"\0")
    total = 12 + 8 + len(text) + 8 + len(binary)
    return (
        struct.pack("<III", MAGIC, VERSION, total)
        + struct.pack("<II", len(text), CHUNK_JSON)
        + text
        + struct.pack("<II", len(binary), CHUNK_BIN)
        + binary
    )
