"""The shapes of the pieces that lie on the ground: stones, sticks, flakes and clumps.

Each shape is made one variant at a time from a random generator, at unit size: its
longest side along x is 1, it rests on z = 0, and its faces wind anticlockwise seen
from outside (so a bake reads their normals the right way out). The layout scales,
turns and places them (`layout`).

- stone: a lumpy ball cut by a few random planes, so it has facets like broken rock.
- stick: a bent, tapering five-sided tube (needles, twigs, roots, dry stalks).
- flake: a pointed oval cupped and folded along its middle (leaves, bark, mud plates).
- clump: a bumpy cushion with a flat foot (moss, clods, lichen).
"""

from __future__ import annotations

from collections.abc import Callable
from functools import cache

import numpy as np

Mesh = tuple[np.ndarray, np.ndarray]
"""A shape's (vertices (n, 3) float64, triangles (m, 3) int64)."""
GOLDEN = (1.0 + 5.0**0.5) / 2.0
"""The golden ratio, which places an icosahedron's corners."""
STONE_LEVEL, CLUMP_LEVEL = 1, 2
"""Subdivisions of the ball a stone (42 corners) and a clump (162) are made from."""
STONE_CUTS = 5
"""Planes that cut each stone's facets."""
CUT_DEPTH = (0.55, 0.9)
"""Range of a cut plane's distance from the stone's middle, as a share of its radius."""
LUMPS = 4
"""Broad bulges on each stone or clump."""
STICK_SEGMENTS, STICK_SIDES = 6, 5
"""Lengthwise segments and sides of a stick's tube."""
STICK_TAPER = 0.55
"""A stick's thickness at its thin end, as a share of its thick end."""
STICK_BEND = 0.12
"""Largest sideways bend of a stick, as a share of its length."""
FLAKE_RIM, FLAKE_RINGS = 16, 3
"""Corners round a flake's rim, and rings from its middle to the rim."""
FLAKE_CUP = 0.12
"""Largest rise of a flake's rim over its middle, as a share of its length."""
CLUMP_BUMPS = 9
"""Small cushion bumps on each clump."""
WIDTH_RANGE = (0.6, 1.0)
"""Range of a stone's or clump's width as a share of its length."""


@cache
def icosphere(level: int) -> Mesh:
    """A unit ball of 20 * 4**level triangles, wound outwards."""
    # Step 1: the icosahedron.
    g = GOLDEN
    corners = [(-1, g, 0), (1, g, 0), (-1, -g, 0), (1, -g, 0), (0, -1, g), (0, 1, g),
               (0, -1, -g), (0, 1, -g), (g, 0, -1), (g, 0, 1), (-g, 0, -1), (-g, 0, 1)]  # fmt: skip
    faces = [(0, 11, 5), (0, 5, 1), (0, 1, 7), (0, 7, 10), (0, 10, 11), (1, 5, 9), (5, 11, 4),
             (11, 10, 2), (10, 7, 6), (7, 1, 8), (3, 9, 4), (3, 4, 2), (3, 2, 6), (3, 6, 8),
             (3, 8, 9), (4, 9, 5), (2, 4, 11), (6, 2, 10), (8, 6, 7), (9, 8, 1)]  # fmt: skip
    points = [np.array(c, dtype=np.float64) / np.linalg.norm(c) for c in corners]
    # Step 2: split every triangle in four, `level` times, sharing the new midpoints.
    for _ in range(level):
        middles: dict[tuple[int, int], int] = {}
        split = []
        for a, b, c in faces:
            ab, bc, ca = (midpoint(points, middles, edge) for edge in ((a, b), (b, c), (c, a)))
            split += [(a, ab, ca), (b, bc, ab), (c, ca, bc), (ab, bc, ca)]
        faces = split
    return np.array(points), np.array(faces, dtype=np.int64)


def midpoint(
    points: list[np.ndarray], middles: dict[tuple[int, int], int], edge: tuple[int, int]
) -> int:
    """The index of the unit midpoint of `edge`'s corners, appended to `points` once."""
    key = (min(edge), max(edge))
    if key not in middles:
        mid = points[key[0]] + points[key[1]]
        points.append(mid / np.linalg.norm(mid))
        middles[key] = len(points) - 1
    return middles[key]


def unit_size(points: np.ndarray) -> np.ndarray:
    """`points` centred on the z axis, resting on z = 0, longest side along x of 1."""
    low, high = points.min(axis=0), points.max(axis=0)
    centred = points - [(low[0] + high[0]) / 2, (low[1] + high[1]) / 2, low[2]]
    return np.asarray(centred / max(high[0] - low[0], 1e-9))


def lumpy(points: np.ndarray, rng: np.random.Generator, lumps: int, sharp: float) -> np.ndarray:
    """Unit-ball `points` pushed out by `lumps` random bulges of sharpness `sharp`."""
    directions = rng.normal(size=(lumps, 3))
    directions /= np.linalg.norm(directions, axis=1, keepdims=True)
    heights = rng.uniform(0.05, 0.25, lumps)
    reach = np.clip(points @ directions.T, 0.0, None) ** sharp
    return np.asarray(points * (1.0 + reach @ heights)[:, None])


def stone(flat: float, rng: np.random.Generator) -> Mesh:
    """A broken stone: lumpy, cut by `STONE_CUTS` planes, height `flat` of its width."""
    points, faces = icosphere(STONE_LEVEL)
    points = lumpy(points, rng, LUMPS, 2.0)
    # Step 1: each cut plane flattens what lies beyond it into a facet.
    for _ in range(STONE_CUTS):
        normal = rng.normal(size=3)
        normal /= np.linalg.norm(normal)
        beyond = np.clip(points @ normal - rng.uniform(*CUT_DEPTH), 0.0, None)
        points = points - beyond[:, None] * normal
    # Step 2: its proportions.
    points = points * [1.0, rng.uniform(*WIDTH_RANGE), flat]
    return unit_size(points), faces


def clump(flat: float, rng: np.random.Generator) -> Mesh:
    """A cushion of moss or a clod: bumpy, flat underneath, height `flat` of its width."""
    points, faces = icosphere(CLUMP_LEVEL)
    points = lumpy(lumpy(points, rng, LUMPS, 2.0), rng, CLUMP_BUMPS, 12.0)
    points[:, 2] = np.clip(points[:, 2], 0.0, None)
    points = points * [1.0, rng.uniform(*WIDTH_RANGE), flat]
    return unit_size(points), faces


def stick(flat: float, rng: np.random.Generator) -> Mesh:
    """A bent, tapering stick along x, its thick end `flat` of its length across."""
    # Step 1: rings of corners along a gently bent middle line.
    along = np.linspace(-0.5, 0.5, STICK_SEGMENTS + 1)
    bend, sag = rng.uniform(-STICK_BEND, STICK_BEND, 2)
    middle_y = bend * (1.0 - 4.0 * along**2)
    middle_z = sag * 0.3 * (1.0 - 4.0 * along**2)
    radius = flat / 2.0 * np.linspace(1.0, STICK_TAPER, along.size)
    turn = np.linspace(0.0, 2.0 * np.pi, STICK_SIDES, endpoint=False)
    y = middle_y[:, None] + radius[:, None] * np.cos(turn)
    z = middle_z[:, None] + radius[:, None] * np.sin(turn)
    points = np.stack([np.repeat(along, STICK_SIDES), y.ravel(), z.ravel()], axis=1)
    # Step 2: two triangles between each pair of neighbouring corners on facing rings.
    ring, side = np.meshgrid(np.arange(STICK_SEGMENTS), np.arange(STICK_SIDES), indexing="ij")
    a = (ring * STICK_SIDES + side).ravel()
    b = (ring * STICK_SIDES + (side + 1) % STICK_SIDES).ravel()
    c, d = a + STICK_SIDES, b + STICK_SIDES
    faces = np.concatenate([np.stack([a, b, c], 1), np.stack([b, d, c], 1)])
    return unit_size(points), faces


def flake(flat: float, rng: np.random.Generator) -> Mesh:
    """A pointed oval along x, `flat` of its length across, cupped and folded."""
    # Step 1: rings from the middle to a rim pinched to points at both ends.
    turn = np.linspace(0.0, 2.0 * np.pi, FLAKE_RIM, endpoint=False)
    share = np.arange(1, FLAKE_RINGS + 1)[:, None] / FLAKE_RINGS
    x = 0.5 * share * np.cos(turn)
    y = 0.5 * flat * share * np.sin(turn) * np.abs(np.cos(turn)) ** 0.3
    cup, fold = rng.uniform(-0.3, 1.0) * FLAKE_CUP, rng.uniform(0.0, 0.5) * flat
    z = cup * share**2 + fold * np.abs(y)
    points = np.concatenate([[[0.0, 0.0, 0.0]], np.stack([x, y, z], -1).reshape(-1, 3)])
    # Step 2: a fan round the middle, then two triangles per quad between the rings.
    nxt = (np.arange(FLAKE_RIM) + 1) % FLAKE_RIM
    faces = [np.stack([np.zeros(FLAKE_RIM, dtype=np.int64), 1 + np.arange(FLAKE_RIM), 1 + nxt], 1)]
    for ring in range(FLAKE_RINGS - 1):
        inner, outer = 1 + ring * FLAKE_RIM, 1 + (ring + 1) * FLAKE_RIM
        a, b = inner + np.arange(FLAKE_RIM), inner + nxt
        c, d = outer + np.arange(FLAKE_RIM), outer + nxt
        faces += [np.stack([a, c, d], 1), np.stack([a, d, b], 1)]
    return unit_size(points), np.concatenate(faces)


SHAPES: dict[str, Callable[[float, np.random.Generator], Mesh]] = {
    "stone": stone,
    "stick": stick,
    "flake": flake,
    "clump": clump,
}
"""Every piece shape by its manifest name."""


def piece_shape(shape: str, flat: float, rng: np.random.Generator) -> Mesh:
    """One fresh variant of `shape` (a key of `SHAPES`) with proportion `flat`."""
    return SHAPES[shape](flat, rng)
