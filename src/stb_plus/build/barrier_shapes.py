"""Barrier shapes: cross-sections to sweep, and the small solids repeated along a wall.

Sections are lists of (outward, down) points in metres, read from the road-facing
face outward and from the wall's top downward; a down of `FOOT` means "the foot of the
physics wall", so a section always reaches the ground the physics wall stands in.
Nothing is ever in front of the face (outward < 0): the face is where the car hits.

Posts and tyre stacks are separate solids placed at a fixed spacing along the wall,
each built in a local frame (station point, outward vector, forward vector).
"""

from __future__ import annotations

from dataclasses import dataclass

import numpy as np

from stb_plus.build.road import UP

FOOT = np.inf
"""A section's down value meaning "at the physics wall's foot"."""
CONCRETE_SECTION = np.array(
    [[0.0, FOOT], [0.0, 0.05], [0.05, 0.0], [0.30, 0.0], [0.35, 0.05], [0.40, FOOT]]
)
"""Concrete wall: upright face, chamfered top, a back that leans out to a 0.4 m foot."""
_W_BEAM = [[0.0, 0.0], [0.05, 0.08], [0.0, 0.155], [0.05, 0.23], [0.0, 0.31]]
ARMCO_THICKNESS_M = 0.004
"""Thickness of the armco rail's steel."""
ARMCO_SECTION = np.array(
    [*_W_BEAM[::-1], *[[o + ARMCO_THICKNESS_M, d] for o, d in _W_BEAM]], dtype=np.float64
)
"""Armco W-beam rail at the top of the wall: front from its foot up, then the back down."""
FENCE_SECTION = np.array([[0.0, FOOT], [0.0, 0.0]])
"""Catch fence: one upright panel from the foot to the top, seen from the road."""
FENCE_GAP_M = 0.01
"""Gap between the fence's front panel and its back panel, so they never coincide."""
FENCE_BACK_SECTION = FENCE_SECTION + np.array([FENCE_GAP_M, 0.0])
"""Catch fence: the back panel, seen from behind (coincident panels render black)."""
TYRE_SIDES = 8
"""Sides of each tyre stack's prism."""
TYRE_RADIUS_M = 0.3
"""Radius of a tyre stack."""
BOX_FACES = (
    (0, 1, 5, 4),
    (1, 2, 6, 5),
    (2, 3, 7, 6),
    (3, 0, 4, 7),
    (4, 5, 6, 7),
)
"""Box corners of each face (bottom ring 0-3, top ring 4-7), wound outward; no bottom."""


@dataclass(frozen=True)
class Solid:
    """A small closed shape: positions (n, 3), UVs (n, 2) and triangles (k, 3)."""

    positions: np.ndarray
    uvs: np.ndarray
    triangles: np.ndarray


@dataclass(frozen=True)
class Placement:
    """Where a solid stands: foot point, level outward and forward unit vectors, height."""

    foot: np.ndarray
    out: np.ndarray
    forward: np.ndarray
    height_m: float


def section_heights(section: np.ndarray, top: np.ndarray, bottom: np.ndarray) -> np.ndarray:
    """Each section point's height (stations, points): below `top`, never under `bottom`."""
    return np.asarray(np.maximum(top[:, None] - section[None, :, 1], bottom[:, None]))


def perimeter_v(section: np.ndarray, heights: np.ndarray) -> np.ndarray:
    """Distance round the section from its first point at each point (stations, points)."""
    across = np.broadcast_to(section[None, :, 0], heights.shape)
    step = np.hypot(np.diff(across, axis=1), np.diff(heights, axis=1))
    return np.asarray(np.concatenate([np.zeros((len(heights), 1)), np.cumsum(step, axis=1)], 1))


def box(where: Placement, along_m: float, across: tuple[float, float]) -> Solid:
    """A post: `along_m` long, from `across[0]` to `across[1]` outward of the face."""
    # Step 1: the eight corners; the bottom ring then the top ring, anticlockwise.
    half = where.forward * along_m / 2.0
    near, far = where.out * across[0], where.out * across[1]
    ring = np.array([near - half, near + half, far + half, far - half]) + where.foot
    corners = np.concatenate([ring, ring + UP * where.height_m])
    # Step 2: four vertices per face so the edges stay sharp; UVs in metres, each
    # face by its own width (along or across) and height (the top: along by across).
    positions = np.concatenate([corners[list(face)] for face in BOX_FACES])
    quad_uv = np.array([[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]])
    width, height = abs(across[1] - across[0]), where.height_m
    sizes = [(along_m, height), (width, height), (along_m, height), (width, height)]
    sizes.append((along_m, width))
    uvs = np.concatenate([quad_uv * size for size in sizes])
    starts = np.arange(len(BOX_FACES))[:, None] * 4
    first, second = np.array([0, 1, 2]), np.array([0, 2, 3])
    triangles = np.concatenate([starts + first, starts + second])
    middle = where.foot + where.out * (across[0] + across[1]) / 2.0
    return Solid(positions, uvs, _outward(positions, triangles, middle))


def tyre_stack(where: Placement) -> Solid:
    """A stack of tyres: a prism standing on `foot`, touching the face, its top capped.

    UVs in metres: u round the stack, v up from the foot. The side rings carry one
    extra seam vertex (u = the full circumference), so no face wraps u backwards.
    """
    # Step 1: rings at the foot and the top, centred one radius behind the face; the
    # side rings repeat their first point as a seam.
    n = TYRE_SIDES
    angles = np.linspace(0.0, 2.0 * np.pi, n + 1)
    centre = where.foot + where.out * TYRE_RADIUS_M
    spokes = np.cos(angles)[:, None] * where.out + np.sin(angles)[:, None] * where.forward
    bottom = centre + spokes * TYRE_RADIUS_M
    top = bottom + UP * where.height_m
    hub = centre + UP * where.height_m
    positions = np.concatenate([bottom, top, top[:n], hub[None]])
    # Step 2: sides joining the rings, and a fan for the cap (its own ring, sharp rim).
    i = np.arange(n)
    ring, cap_start, hub_index = n + 1, 2 * (n + 1), 2 * (n + 1) + n
    sides = np.concatenate([np.c_[i, i + 1, i + 1 + ring], np.c_[i, i + 1 + ring, i + ring]])
    cap = np.c_[np.full(n, hub_index), cap_start + (i + 1) % n, cap_start + i]
    triangles = np.concatenate([sides, cap])
    # Step 3: UVs; the cap is laid flat in plan, in metres from the stack's centre.
    arc = angles * TYRE_RADIUS_M
    side_uv = np.r_[np.c_[arc, np.zeros(ring)], np.c_[arc, np.full(ring, where.height_m)]]
    flat = np.c_[np.cos(angles[:n]), np.sin(angles[:n])] * TYRE_RADIUS_M
    uvs = np.concatenate([side_uv, flat, [[0.0, 0.0]]])
    return Solid(positions, uvs, _outward(positions, triangles, centre))


def _outward(positions: np.ndarray, triangles: np.ndarray, inside: np.ndarray) -> np.ndarray:
    """`triangles` each wound so its normal points away from the point `inside` (level)."""
    corners = positions[triangles]
    normal = np.cross(corners[:, 1] - corners[:, 0], corners[:, 2] - corners[:, 0])
    away = corners.mean(axis=1) - inside
    away[:, 1] = np.where(np.abs(normal[:, 1]) > np.abs(normal[:, [0, 2]]).max(axis=1), 1.0, 0)
    flip = np.sum(normal * away, axis=1) < 0
    fixed = triangles.copy()
    fixed[flip] = fixed[flip][:, ::-1]
    return fixed
