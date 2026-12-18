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
from stb_plus.scatter.shapes import Shape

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
        normals: (v, 3) unit normals when the shapes carry their own, else None.
        lod_in_m: distance it starts drawing at, metres (0: from the camera; far cards
            start where their near cards stop).
        layout: where each instance stands and how it is turned, in mesh order (the
            records the `.blend`'s Geometry Nodes group instances); None when unknown.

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
    normals: np.ndarray | None = field(default=None, repr=False)
    lod_in_m: float = 0.0
    layout: Layout | None = field(default=None, repr=False)


@dataclass(frozen=True)
class Layout:
    """The instances of one merged mesh, in the order their vertices follow.

    Attributes:
        positions: (n, 3) base points in the kn5 frame.
        yaw: (n,) turn about +y, radians.
        scale: (n,) uniform scale.
        variant: (n,) index into the rule's shapes.

    """

    positions: np.ndarray
    yaw: np.ndarray
    scale: np.ndarray
    variant: np.ndarray


def group_name(kind: str) -> str:
    """The kn5 group name of `kind`'s meshes."""
    return GROUP_FORMAT.format(kind)


def merge(placement: Placement, shapes: list[Shape], lod_in_m: float = 0.0) -> list[ScatterMesh]:
    """`placement`'s instances merged by chunk, in chunk order; `shapes` are its variants.

    The meshes draw from `lod_in_m` to the rule's `lod_out_m`.
    """
    rule = placement.rule
    meshes = []
    for chunk in np.unique(placement.chunk):
        chosen = np.flatnonzero(placement.chunk == chunk)
        name = MESH_FORMAT.format(rule.kind, int(chunk))
        for part, members in enumerate(_parts(chosen, placement.variant, shapes)):
            positions, triangles, uvs, normals = _combine(placement, members, shapes)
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
                    normals,
                    lod_in_m,
                    Layout(
                        placement.positions[members],
                        placement.yaw[members],
                        placement.scale[members],
                        placement.variant[members],
                    ),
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
) -> tuple[np.ndarray, np.ndarray, np.ndarray, np.ndarray | None]:
    """(positions, triangles, uvs, normals) of `members`, each shape turned, scaled and moved.

    Normals turn with their shape (a uniform scale leaves them as they are); they are
    None unless every variant carries its own.
    """
    positions, triangles, uvs, normals = [], [], [], []
    own_normals = all(shape.normals is not None for shape in shapes)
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
        if own_normals and shape.normals is not None:
            normals.append(shape.normals @ turn.T)
        offset += len(shape.positions)
    merged = np.concatenate(normals) if own_normals else None
    return np.concatenate(positions), np.concatenate(triangles), np.concatenate(uvs), merged
