"""Height queries on a triangle soup: "what is under this x, z?".

Used to put derived centreline frames on the physics road surface, and later to check
that the visual road stays within tolerance of it. Where surfaces overlap (a bridge),
a query with the expected height takes the nearest one, so the road under a bridge
stays under it. Triangles are bucketed on a
uniform x-z grid; a query tests only the triangles in its cell.
"""

from __future__ import annotations

from collections import defaultdict
from dataclasses import dataclass

import numpy as np

CELL_M = 4.0
"""Side of a grid cell, metres. Road triangles are at most a few metres across."""
BARYCENTRIC_SLACK = 1e-9
"""How far outside a triangle (in barycentric terms) a point may sit and still hit it."""
DEGENERATE_AREA = 1e-12
"""Doubled x-z area below which a triangle is vertical or collapsed and is skipped."""


@dataclass(frozen=True)
class Hit:
    """A point on the surface and the triangle's unit normal (pointing up)."""

    position: np.ndarray
    normal: np.ndarray


class SurfaceIndex:
    """A grid over triangles for fast "height under (x, z)" queries."""

    def __init__(self, triangles: np.ndarray, cell_m: float = CELL_M) -> None:
        """Indexes `triangles`, shape (n, 3, 3): n triangles of three x, y, z corners."""
        self.triangles = np.asarray(triangles, dtype=np.float64)
        self.cell_m = cell_m
        self.cells: dict[tuple[int, int], list[int]] = defaultdict(list)
        # Bucket each triangle into every cell its x-z bounding box touches.
        low = np.floor(self.triangles[:, :, [0, 2]].min(axis=1) / cell_m).astype(int)
        high = np.floor(self.triangles[:, :, [0, 2]].max(axis=1) / cell_m).astype(int)
        for index, ((x0, z0), (x1, z1)) in enumerate(zip(low, high, strict=True)):
            for cx in range(x0, x1 + 1):
                for cz in range(z0, z1 + 1):
                    self.cells[(cx, cz)].append(index)

    def hit(self, x: float, z: float, near_y: float | None = None) -> Hit | None:
        """The surface point under (x, z), or None when nothing is there.

        Where surfaces overlap (a bridge over a road) it is the one nearest `near_y`,
        the height the caller expects, or the highest when `near_y` is None.
        """
        key = (int(np.floor(x / self.cell_m)), int(np.floor(z / self.cell_m)))
        best: Hit | None = None
        # Test each candidate triangle; keep the best of the hits found.
        for index in self.cells.get(key, ()):
            found = _hit_triangle(self.triangles[index], x, z)
            if found is not None and (best is None or _better(found, best, near_y)):
                best = found
        return best


def _better(found: Hit, best: Hit, near_y: float | None) -> bool:
    """True when `found` beats `best`: nearer `near_y`, or higher when there is none."""
    if near_y is None:
        return bool(found.position[1] > best.position[1])
    return bool(abs(found.position[1] - near_y) < abs(best.position[1] - near_y))


def _hit_triangle(corners: np.ndarray, x: float, z: float) -> Hit | None:
    """Where the vertical line at (x, z) meets one triangle, if it does."""
    # Barycentric coordinates in the x-z plane.
    a, b, c = corners
    det = (b[2] - c[2]) * (a[0] - c[0]) + (c[0] - b[0]) * (a[2] - c[2])
    if abs(det) < DEGENERATE_AREA:
        return None
    wa = ((b[2] - c[2]) * (x - c[0]) + (c[0] - b[0]) * (z - c[2])) / det
    wb = ((c[2] - a[2]) * (x - c[0]) + (a[0] - c[0]) * (z - c[2])) / det
    wc = 1.0 - wa - wb
    if min(wa, wb, wc) < -BARYCENTRIC_SLACK:
        return None
    # Height from the weights; normal from the edges, turned to point up.
    point = wa * a + wb * b + wc * c
    normal = np.cross(b - a, c - a)
    normal = normal / np.linalg.norm(normal)
    if normal[1] < 0:
        normal = -normal
    return Hit(point, normal)


def triangles_of(positions: np.ndarray, indices: np.ndarray) -> np.ndarray:
    """Triangles (n, 3, 3) from world positions and a flat index list of length 3n."""
    return positions[np.asarray(indices, dtype=np.int64).reshape(-1, 3)]
