"""Far LOD cards: a cheaper stand-in of a foliage card for the far draw band (T-118).

A tree card is a few crossed planes, each drawn from both sides. Far away the
eye cannot tell three planes from two, but the GPU still shades every layer of
alpha-tested leaves (the forest's cost is overdraw more than triangles). The far
card keeps two upright planes of the near card, the pair closest to a right angle,
and drops the rest (a top plane, a third side plane). Its planes are the near
card's own vertices and triangles, so where both draw (the overlap at the LOD
switch) they coincide exactly instead of flickering against each other.

It works on any card mesh, from any pack: a "plane" is a set of triangles sharing
vertices. A shape with fewer than two upright planes (a rock, a grass tuft) is its
own far card.
"""

from __future__ import annotations

import numpy as np

from stb_plus.scatter.shapes import Shape

FAR_SUFFIX = "_lod1"
"""Kind (and kn5 group) suffix of a rule's far cards: `tree` -> `tree_lod1`."""
UPRIGHT_MAX_Y = 0.5
"""A plane is upright when its normal's height component is at most this (60 degrees)."""
FAR_PLANES = 2
"""Upright planes a far card keeps."""


def far_card(shape: Shape) -> Shape:
    """The far stand-in of `shape`: its two most nearly square-on upright planes."""
    planes = _planes(shape)
    normals = [_plane_normal(shape, faces) for faces in planes]
    upright = [i for i, n in enumerate(normals) if abs(n[1]) <= UPRIGHT_MAX_Y]
    if len(upright) < FAR_PLANES:
        return shape
    # Step 1: the pair whose normals are closest to a right angle (first pair wins a tie).
    pairs = [(a, b) for k, a in enumerate(upright) for b in upright[k + 1 :]]
    first, second = min(pairs, key=lambda p: abs(float(np.dot(normals[p[0]], normals[p[1]]))))
    # Step 2: those planes' triangles, their vertices renumbered in the original order.
    faces = np.concatenate([planes[first], planes[second]])
    kept = np.unique(shape.triangles[faces])
    renumber = np.full(len(shape.positions), -1)
    renumber[kept] = np.arange(len(kept))
    return Shape(
        shape.positions[kept],
        renumber[shape.triangles[np.sort(faces)]],
        shape.uvs[kept],
        None if shape.normals is None else shape.normals[kept],
    )


def _planes(shape: Shape) -> list[np.ndarray]:
    """The triangle indices of each connected set (triangles linked by shared vertices)."""
    # Union-find over vertices, joining each triangle's corners.
    parent = np.arange(len(shape.positions))
    for a, b, c in shape.triangles:
        for other in (b, c):
            ra, ro = _root(parent, int(a)), _root(parent, int(other))
            parent[max(ra, ro)] = min(ra, ro)
    owner = np.array([_root(parent, int(t[0])) for t in shape.triangles])
    return [np.flatnonzero(owner == key) for key in dict.fromkeys(owner.tolist())]


def _root(parent: np.ndarray, vertex: int) -> int:
    """The set `vertex` belongs to in the union-find `parent`, halving the path on the way."""
    while parent[vertex] != vertex:
        parent[vertex] = parent[parent[vertex]]
        vertex = int(parent[vertex])
    return vertex


def _plane_normal(shape: Shape, faces: np.ndarray) -> np.ndarray:
    """The unit normal of a plane's first triangle (either side: the sign is not used)."""
    a, b, c = shape.positions[shape.triangles[faces[0]]]
    normal = np.cross(b - a, c - a)
    length = float(np.linalg.norm(normal))
    return normal / length if length > 0.0 else np.array([0.0, 1.0, 0.0])
