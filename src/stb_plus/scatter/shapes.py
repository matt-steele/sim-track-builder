"""Procedural scatter shapes: rocks, shrubs and grass clumps, made in code.

Own work (so CC0 like the rest of the scatter pack) and small on purpose: a few
dozen triangles each, because a track holds thousands of them. Every shape is
built at scale 1 with its base at y = 0, from a generator seeded by its kind and
variant, so the same variant is always the same mesh. Rocks and shrubs are faceted
(each triangle has its own corners, so its normal is flat), and their UVs are a box
projection in metres divided by the texture's tile size. Grass blades are drawn
from both sides, as AC culls back faces.
"""

from __future__ import annotations

import zlib
from dataclasses import dataclass

import numpy as np

GOLDEN = (1.0 + 5.0**0.5) / 2.0
"""The golden ratio, which places an icosahedron's corners."""
ROCK_RADIUS = (0.75, 1.15)
"""A rock corner's distance from its centre, as a share of the radius."""
ROCK_SQUASH = (0.5, 0.75)
"""A rock's height as a share of its width."""
ROCK_BURY = 0.3
"""Share of a rock's height below its base point, so it sits in the ground."""
SHRUB_BLOBS = (4, 7)
"""Leaf clusters per shrub (low, high exclusive)."""
SHRUB_BLOB_RADIUS = (0.25, 0.45)
"""A cluster's radius at scale 1, metres."""
SHRUB_SPREAD = 0.45
"""How far a cluster's centre strays from the shrub's axis, metres."""
SHRUB_HEIGHT = (0.25, 0.6)
"""A cluster's centre height, metres."""
GRASS_BLADES = 7
"""Blades per clump."""
GRASS_HEIGHT = (0.3, 0.6)
"""A blade's height, metres."""
GRASS_WIDTH = 0.05
"""A blade's half width at its base, metres."""
GRASS_LEAN = (0.1, 0.35)
"""How far a blade's tip leans out from its base, metres."""
GRASS_STRIP = 1.0 / GRASS_BLADES
"""Width in u of the texture strip each blade shows."""


@dataclass(frozen=True)
class Shape:
    """One mesh at scale 1: positions (v, 3), triangles (t, 3) and UVs (v, 2).

    `normals` (v, 3) are the mesh's own unit normals (scanned rocks, foliage cards);
    None means they are worked out from the triangles when the kn5 is written.
    """

    positions: np.ndarray
    triangles: np.ndarray
    uvs: np.ndarray
    normals: np.ndarray | None = None


def make_shape(shape: str, variant: int, tile_m: float) -> Shape:
    """Variant `variant` of `shape` (rock, shrub or grass), UVs for a `tile_m` texture tile.

    Raises ValueError for an unknown shape.
    """
    makers = {"rock": rock, "shrub": shrub, "grass": grass}
    if shape not in makers:
        raise ValueError(f"no shape named {shape!r}")
    rng = np.random.default_rng([zlib.crc32(shape.encode("utf-8")), variant])
    return makers[shape](rng, tile_m)


def icosphere(subdivisions: int) -> tuple[np.ndarray, np.ndarray]:
    """(unit vertices, outward triangles) of an icosahedron split `subdivisions` times."""
    # Step 1: the icosahedron's 12 corners and 20 faces.
    g = GOLDEN
    corners = [(-1, g, 0), (1, g, 0), (-1, -g, 0), (1, -g, 0), (0, -1, g), (0, 1, g),
               (0, -1, -g), (0, 1, -g), (g, 0, -1), (g, 0, 1), (-g, 0, -1), (-g, 0, 1)]  # fmt: skip
    faces = [(0, 11, 5), (0, 5, 1), (0, 1, 7), (0, 7, 10), (0, 10, 11), (1, 5, 9), (5, 11, 4),
             (11, 10, 2), (10, 7, 6), (7, 1, 8), (3, 9, 4), (3, 4, 2), (3, 2, 6), (3, 6, 8),
             (3, 8, 9), (4, 9, 5), (2, 4, 11), (6, 2, 10), (8, 6, 7), (9, 8, 1)]  # fmt: skip
    points = [np.array(c, dtype=np.float64) / np.linalg.norm(c) for c in corners]
    # Step 2: split each face in four, as often as asked.
    for _ in range(subdivisions):
        faces = _split(points, faces)
    return np.array(points), np.array(faces, dtype=np.int64)


def _split(
    points: list[np.ndarray], faces: list[tuple[int, int, int]]
) -> list[tuple[int, int, int]]:
    """Each face split in four; new unit midpoints are appended to `points`, one per edge."""
    middle: dict[tuple[int, int], int] = {}

    def mid(i: int, j: int) -> int:
        """Index of the unit midpoint of edge (i, j), made once and shared by both faces."""
        key = (min(i, j), max(i, j))
        if key not in middle:
            m = points[i] + points[j]
            points.append(m / np.linalg.norm(m))
            middle[key] = len(points) - 1
        return middle[key]

    split = []
    for a, b, c in faces:
        ab, bc, ca = mid(a, b), mid(b, c), mid(c, a)
        split += [(a, ab, ca), (b, bc, ab), (c, ca, bc), (ab, bc, ca)]
    return split


def faceted(positions: np.ndarray, triangles: np.ndarray, tile_m: float) -> Shape:
    """Each triangle with its own corners, UVs by box projection along its main axis."""
    corners = positions[triangles].reshape(-1, 3)
    normal = np.cross(
        positions[triangles[:, 1]] - positions[triangles[:, 0]],
        positions[triangles[:, 2]] - positions[triangles[:, 0]],
    )
    axis = np.repeat(np.abs(normal).argmax(axis=1), 3)
    # Project onto the two axes other than the face's main one.
    planes = np.array([[2, 1], [0, 2], [0, 1]])[axis]
    uvs = np.take_along_axis(corners, planes, axis=1) / tile_m
    return Shape(corners, np.arange(len(corners)).reshape(-1, 3), uvs)


def rock(rng: np.random.Generator, tile_m: float) -> Shape:
    """A lumpy, squashed, partly buried rock about 1 m across."""
    points, faces = icosphere(1)
    lumpy = points * rng.uniform(*ROCK_RADIUS, size=(len(points), 1))
    lumpy *= np.array([rng.uniform(0.8, 1.2), rng.uniform(*ROCK_SQUASH), rng.uniform(0.8, 1.2)])
    lumpy[:, 1] -= lumpy[:, 1].min() + ROCK_BURY * np.ptp(lumpy[:, 1])
    return faceted(lumpy, faces, tile_m)


def shrub(rng: np.random.Generator, tile_m: float) -> Shape:
    """A low, rounded desert shrub: a few squashed leaf clusters round one axis."""
    points, faces = icosphere(0)
    parts, triangles = [], []
    for index in range(int(rng.integers(*SHRUB_BLOBS))):
        turn, out = rng.uniform(0.0, 2.0 * np.pi), rng.uniform(0.0, SHRUB_SPREAD)
        centre = np.array([np.cos(turn) * out, rng.uniform(*SHRUB_HEIGHT), np.sin(turn) * out])
        size = rng.uniform(*SHRUB_BLOB_RADIUS) * np.array([1.0, 0.75, 1.0])
        parts.append(centre + points * size)
        triangles.append(faces + index * len(points))
    return faceted(np.concatenate(parts), np.concatenate(triangles), tile_m)


def grass(rng: np.random.Generator, tile_m: float) -> Shape:  # noqa: ARG001
    """A clump of thin, tapering blades leaning out; each blade shows its own texture strip.

    `tile_m` is unused: a blade maps its strip of the texture from base to tip.
    """
    front = np.array([[0, 1, 3], [1, 2, 3], [3, 2, 4]], dtype=np.int64)
    positions: list[np.ndarray] = []
    uvs: list[np.ndarray] = []
    triangles: list[np.ndarray] = []
    for index in range(GRASS_BLADES):
        # A blade: two base corners, two middle corners narrowing, one tip.
        turn = rng.uniform(0.0, 2.0 * np.pi)
        out = np.array([np.cos(turn), 0.0, np.sin(turn)])
        side = np.array([-out[2], 0.0, out[0]]) * GRASS_WIDTH
        height, lean = rng.uniform(*GRASS_HEIGHT), rng.uniform(*GRASS_LEAN)
        middle = out * lean * 0.4 + np.array([0.0, height * 0.55, 0.0])
        tip = out * lean + np.array([0.0, height, 0.0])
        blade = np.array([-side, side, middle + side * 0.5, middle - side * 0.5, tip])
        u0 = index * GRASS_STRIP
        strip = np.array([[u0, 0.0], [u0 + GRASS_STRIP, 0.0], [u0 + GRASS_STRIP, 0.55],
                          [u0, 0.55], [u0 + GRASS_STRIP / 2, 1.0]])  # fmt: skip
        # Front and back: the back reuses the corners with the winding reversed.
        base = len(positions) * 5
        positions += [blade, blade]
        uvs += [strip, strip]
        triangles += [front + base, front[:, ::-1] + base + 5]
    return Shape(np.concatenate(positions), np.concatenate(triangles), np.concatenate(uvs))
