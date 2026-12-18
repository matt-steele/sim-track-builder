"""Far LOD cards: a cheaper stand-in of a foliage card for the far draw band (T-118).

A tree card is a few crossed planes, each drawn from both sides. Far away the
eye cannot tell three planes from two, but the GPU still shades every layer of
alpha-tested leaves (the forest's cost is overdraw more than triangles). The far
card keeps two upright planes of the near card, the pair closest to a right angle,
and drops the rest (a top plane, a third side plane). Its planes are the near
card's own vertices and triangles, so where both draw (the overlap at the LOD
switch) they coincide exactly instead of flickering against each other.

It works on any card mesh, from any pack: a "plane" is the set of triangles lying
in one plane (either winding, shared or separate vertices); degenerate triangles
belong to none. A card is drawn from both sides, so every plane holds both
windings; a shape with a one-sided plane (a solid rock) or with fewer than two
upright planes (a grass tuft) is its own far card.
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
PLANE_TOLERANCE = 1e-3
"""Triangles whose unit normals and plane offsets (metres) agree to this share a plane."""


def far_card(shape: Shape) -> Shape:
    """The far stand-in of `shape`: its two most nearly square-on upright planes."""
    planes = _planes(shape)
    upright = [(n, faces) for n, faces, _ in planes if abs(n[1]) <= UPRIGHT_MAX_Y]
    if not all(two_sided for *_, two_sided in planes) or len(upright) < FAR_PLANES:
        return shape
    # Step 1: the pair whose normals are closest to a right angle (first pair wins a tie).
    pairs = [(a, b) for k, a in enumerate(upright) for b in upright[k + 1 :]]
    first, second = min(pairs, key=lambda p: abs(float(np.dot(p[0][0], p[1][0]))))
    # Step 2: those planes' triangles, their vertices renumbered in the original order.
    faces = np.sort(np.concatenate([first[1], second[1]]))
    kept = np.unique(shape.triangles[faces])
    renumber = np.full(len(shape.positions), -1)
    renumber[kept] = np.arange(len(kept))
    return Shape(
        shape.positions[kept],
        renumber[shape.triangles[faces]],
        shape.uvs[kept],
        None if shape.normals is None else shape.normals[kept],
    )


def _planes(shape: Shape) -> list[tuple[np.ndarray, np.ndarray, bool]]:
    """(unit normal, triangle indices, both windings?) of each plane, in order of appearance.

    The normal's sign is made canonical, so both windings of a plane fall together.
    """
    corners = shape.positions[shape.triangles]
    normals = np.cross(corners[:, 1] - corners[:, 0], corners[:, 2] - corners[:, 0])
    lengths = np.linalg.norm(normals, axis=1)
    planes: list[tuple[np.ndarray, float, list[int]]] = []
    signs = np.zeros(len(normals))
    for index in np.flatnonzero(lengths > 0.0):
        unit = normals[index] / lengths[index]
        normal = _canonical(unit)
        signs[index] = float(np.dot(unit, normal))
        offset = float(np.dot(normal, corners[index, 0]))
        match = next((p for p in planes if _same_plane(p, normal, offset)), None)
        if match is None:
            planes.append((normal, offset, [int(index)]))
        else:
            match[2].append(int(index))
    return [
        (normal, np.array(faces), bool(signs[faces].min() < 0.0 < signs[faces].max()))
        for normal, _, faces in planes
    ]


def _canonical(normal: np.ndarray) -> np.ndarray:
    """`normal` or its opposite: the one whose first clearly non-zero component is positive."""
    for value in normal:
        if abs(value) > PLANE_TOLERANCE:
            return normal if value > 0.0 else -normal
    return normal


def _same_plane(
    plane: tuple[np.ndarray, float, list[int]], normal: np.ndarray, offset: float
) -> bool:
    """True when `plane` has this unit `normal` and `offset`, within `PLANE_TOLERANCE`."""
    close = np.abs(plane[0] - normal).max() <= PLANE_TOLERANCE
    return bool(close and abs(plane[1] - offset) <= PLANE_TOLERANCE)
