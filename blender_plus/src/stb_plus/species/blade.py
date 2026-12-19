"""The grass blade asset: one bent strip whose normals come from a cylinder.

The grass renderer draws thousands of single blades. A flat strip lights as a flat
sheet and goes black on its back; a real blade is round. So each vertex takes the
normal of a cylinder that runs up the blade, set a little behind it: the normal
turns away from the middle line across the width, which shades the strip as a
rounded stem without the triangles a round one would cost.

The blade stands at the origin, faces +z, is `height_m` tall along y and leans
toward +z as it rises. Both sides are drawn (a second set of vertices with
reversed triangles and negated normals), as the runtime may cull back faces.
"""

from __future__ import annotations

import numpy as np

from stb_plus.scatter.shapes import Shape

BLADE_HEIGHT_M = 0.4
"""Height of a blade at scale 1, metres."""
BLADE_HALF_WIDTH_M = 0.012
"""Half the blade's width at its base, metres."""
BLADE_LEAN_M = 0.12
"""How far the tip is forward of the base, metres."""
BLADE_SEGMENTS = (5, 2)
"""Segments of the blade's LOD chain, best first."""
CYLINDER_BEHIND = 1.0
"""How far behind the strip the cylinder's axis runs, in half widths."""
ACROSS = np.array([1.0, 0.0, 0.0])
"""The direction across the blade (its width runs along x)."""
MIN_SEGMENTS = 1
"""A blade needs at least one segment (a triangle strip of two triangles)."""


def cylinder_normals(
    positions: np.ndarray, axis_points: np.ndarray, axis_dirs: np.ndarray
) -> np.ndarray:
    """Unit normals pointing from each position's nearest axis point to the position.

    `axis_points` (n, 3) is a point of the cylinder's axis for each position and
    `axis_dirs` (n, 3) the axis direction there; the normal is the part of the
    offset square to that direction, so it is the cylinder's outward normal.
    """
    # Step 1: the offset from the axis, minus its part along the axis.
    offset = positions - axis_points
    along = np.sum(offset * axis_dirs, axis=1, keepdims=True)
    radial = offset - along * axis_dirs
    # Step 2: unit length.
    unit: np.ndarray = radial / np.linalg.norm(radial, axis=1, keepdims=True)
    return unit


def grass_blade(segments: int, tile_u: float = 1.0) -> Shape:
    """A blade of `segments` segments: both sides, cylinder normals, tapering to a tip.

    UVs run u across the blade (0 to `tile_u`) and v down from the tip (0) to the
    base (1), Direct3D style like every shape here.
    """
    if segments < MIN_SEGMENTS:
        raise ValueError(f"a blade needs at least {MIN_SEGMENTS} segment, got {segments}")
    # Step 1: rows of the strip from base to tip; each is a pair of vertices, the last a point.
    heights = np.linspace(0.0, 1.0, segments + 1)
    centre = np.stack([np.zeros_like(heights), heights * BLADE_HEIGHT_M,
                       heights**2 * BLADE_LEAN_M], axis=1)  # fmt: skip
    half = BLADE_HALF_WIDTH_M * (1.0 - heights)
    left, right = centre - ACROSS * half[:, None], centre + ACROSS * half[:, None]
    front = np.concatenate([left, right])
    # Step 2: the cylinder's axis runs along the centre line, set behind the strip.
    tangent = np.gradient(centre, axis=0)
    tangent /= np.linalg.norm(tangent, axis=1, keepdims=True)
    behind = np.cross(tangent, ACROSS)
    behind /= np.linalg.norm(behind, axis=1, keepdims=True)
    axis = np.tile(centre - behind * CYLINDER_BEHIND * BLADE_HALF_WIDTH_M, (2, 1))
    normals = cylinder_normals(front, axis, np.tile(tangent, (2, 1)))
    v = 1.0 - heights
    uvs = np.concatenate(
        [np.stack([np.zeros_like(v), v], axis=1), np.stack([np.full_like(v, tile_u), v], axis=1)]
    )
    # Step 3: two triangles per segment, then the back side (other winding, flipped normals).
    count = segments + 1
    rows = np.arange(segments)
    quads = np.stack(
        [rows, rows + count, rows + count + 1, rows, rows + count + 1, rows + 1], axis=1
    )
    triangles = quads.reshape(-1, 3)
    return Shape(
        np.concatenate([front, front]),
        np.concatenate([triangles, triangles[:, ::-1] + 2 * count]),
        np.concatenate([uvs, uvs]),
        np.concatenate([normals, -normals]),
    )
