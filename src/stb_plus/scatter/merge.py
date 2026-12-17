"""Merging placed instances into few meshes: one per kind per centreline chunk.

Thousands of small objects would cost a draw call each; merged, a chunk of track
costs one per kind (the brief's "merged scatter" against draw-call limits). A
chunk too big for 16-bit indices is cut into parts at whole instances.
"""

from __future__ import annotations

from dataclasses import dataclass, field

import numpy as np

from stb_plus.core import MAX_MESH_VERTICES
from stb_plus.scatter.place import Placement
from stb_plus.scatter.shapes import Shape, make_shape

GROUP_FORMAT = "polish_scatter_{}"
"""Name of the kn5 group holding one kind's meshes. No leading digits: graphics only."""
MESH_FORMAT = "polish_scatter_{}_{:03d}"
"""Name of one kind's mesh in one chunk."""
PART_FORMAT = "{}_{}"
"""Name of a further part of a chunk too big for one mesh."""


@dataclass(frozen=True)
class ScatterMesh:
    """One merged mesh in the kn5 frame.

    Attributes:
        name: unique node name.
        kind: the rule's kind.
        texture: the pack texture role it draws with.
        chunk: centreline chunk number.
        lod_out_m: distance it stops drawing at, metres.
        instances: how many instances it holds.
        positions: (v, 3) vertices.
        triangles: (t, 3) vertex indices.
        uvs: (v, 2) texture coordinates.

    """

    name: str
    kind: str
    texture: str
    chunk: int
    lod_out_m: float
    instances: int
    positions: np.ndarray = field(repr=False)
    triangles: np.ndarray = field(repr=False)
    uvs: np.ndarray = field(repr=False)


def group_name(kind: str) -> str:
    """The kn5 group name of `kind`'s meshes."""
    return GROUP_FORMAT.format(kind)


def merge(placement: Placement, tile_m: float) -> list[ScatterMesh]:
    """`placement`'s instances merged by chunk, in chunk order; `tile_m` sizes the UVs."""
    rule = placement.rule
    shapes = [make_shape(rule.shape, v, tile_m) for v in range(rule.variants)]
    meshes = []
    for chunk in np.unique(placement.chunk):
        chosen = np.flatnonzero(placement.chunk == chunk)
        name = MESH_FORMAT.format(rule.kind, int(chunk))
        for part, members in enumerate(_parts(chosen, placement.variant, shapes)):
            positions, triangles, uvs = _combine(placement, members, shapes)
            meshes.append(
                ScatterMesh(
                    name if part == 0 else PART_FORMAT.format(name, part),
                    rule.kind,
                    rule.texture,
                    int(chunk),
                    rule.lod_out_m,
                    len(members),
                    positions,
                    triangles,
                    uvs,
                )
            )
    return meshes


def _parts(chosen: np.ndarray, variant: np.ndarray, shapes: list[Shape]) -> list[np.ndarray]:
    """`chosen` instance indices cut into runs that each fit in one mesh."""
    sizes = np.array([len(shapes[v].positions) for v in variant[chosen]])
    parts, start, total = [], 0, 0
    for index, size in enumerate(sizes):
        if total + size > MAX_MESH_VERTICES:
            parts.append(chosen[start:index])
            start, total = index, 0
        total += size
    parts.append(chosen[start:])
    return parts


def _combine(
    placement: Placement, members: np.ndarray, shapes: list[Shape]
) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
    """(positions, triangles, uvs) of `members`, each shape turned, scaled and moved."""
    positions, triangles, uvs = [], [], []
    offset = 0
    for index in members:
        shape = shapes[placement.variant[index]]
        # Turn about +y, scale, then move to the base point.
        c, s = np.cos(placement.yaw[index]), np.sin(placement.yaw[index])
        turn = np.array([[c, 0.0, -s], [0.0, 1.0, 0.0], [s, 0.0, c]])
        positions.append(
            shape.positions @ turn.T * placement.scale[index] + placement.positions[index]
        )
        triangles.append(shape.triangles + offset)
        uvs.append(shape.uvs)
        offset += len(shape.positions)
    return np.concatenate(positions), np.concatenate(triangles), np.concatenate(uvs)
