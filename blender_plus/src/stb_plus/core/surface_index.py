"""Height queries on a triangle soup: "what is under this x, z?".

Used to put derived centreline frames on the physics road surface, and later to check
that the visual road stays within tolerance of it. Where surfaces overlap (a bridge),
a query with the expected height takes the nearest one, so the road under a bridge
stays under it (T-69). Triangles are bucketed on a uniform x-z grid; a query tests
only the triangles in its cell. `hits` answers a
whole batch of points with array operations (T-72: the per-point loop was a third
of the export); `hit` is the same query for one point.
"""

from __future__ import annotations

from dataclasses import dataclass

import numpy as np

CELL_M = 4.0
"""Side of a grid cell, metres. Road triangles are at most a few metres across."""
BARYCENTRIC_SLACK = 1e-9
"""How far outside a triangle (in barycentric terms) a point may sit and still hit it."""
DEGENERATE_AREA = 1e-12
"""Doubled x-z area below which a triangle is vertical or collapsed and is skipped."""
KEY_OFFSET = 1 << 30
"""Added to cell numbers so both halves of a bucket key are positive."""
BATCH_POINTS = 1 << 15
"""Points answered per block in `hits`, to bound the memory of the candidate pairs."""


@dataclass(frozen=True)
class Hit:
    """A point on the surface and the triangle's unit normal (pointing up)."""

    position: np.ndarray
    normal: np.ndarray


@dataclass(frozen=True)
class Hits:
    """What lies under each of a batch of points.

    Attributes:
        position: (n, 3) the highest surface point under each query, NaN where none.
        normal: (n, 3) that triangle's unit normal (pointing up), NaN where none.

    """

    position: np.ndarray
    normal: np.ndarray

    @property
    def found(self) -> np.ndarray:
        """(n,) True where a surface is under the point."""
        return np.asarray(np.isfinite(self.position[:, 1]))

    @property
    def height(self) -> np.ndarray:
        """(n,) the surface height under each point, NaN where there is none."""
        return np.asarray(self.position[:, 1])


class SurfaceIndex:
    """A grid over triangles for fast "height under (x, z)" queries."""

    def __init__(self, triangles: np.ndarray, cell_m: float = CELL_M) -> None:
        """Indexes `triangles`, shape (n, 3, 3): n triangles of three x, y, z corners.

        Vertical and collapsed triangles are left out: no vertical line meets them once.
        """
        self.triangles = np.asarray(triangles, dtype=np.float64).reshape(-1, 3, 3)
        self.cell_m = cell_m
        # Step 1: each triangle's doubled x-z area (the barycentric denominator).
        a, b, c = self.triangles[:, 0], self.triangles[:, 1], self.triangles[:, 2]
        self.det = (b[:, 2] - c[:, 2]) * (a[:, 0] - c[:, 0]) + (c[:, 0] - b[:, 0]) * (
            a[:, 2] - c[:, 2]
        )
        # Step 2: bucket the others into every cell their x-z bounding box touches,
        # in triangle order within a cell (ties between equal heights keep the first).
        usable = np.flatnonzero(np.abs(self.det) >= DEGENERATE_AREA)
        self.keys, self.order = _buckets(self.triangles, usable, cell_m)

    def hit(self, x: float, z: float, near_y: float | None = None) -> Hit | None:
        """The surface point under (x, z), or None when nothing is there.

        Where surfaces overlap (a bridge over a road) it is the one nearest `near_y`,
        the height the caller expects, or the highest when `near_y` is None.
        """
        near = None if near_y is None else np.array([near_y])
        found = self.hits(np.array([x]), np.array([z]), near)
        if not found.found[0]:
            return None
        return Hit(found.position[0], found.normal[0])

    def hits(self, x: np.ndarray, z: np.ndarray, near_y: np.ndarray | None = None) -> Hits:
        """The surface point under each (x, z), and its triangle's normal.

        Where surfaces overlap it is the one nearest that point's `near_y`, or the
        highest when `near_y` is None; among equally good hits the first triangle.
        Every point gets the same triangles and the same arithmetic as testing each
        triangle in turn.
        """
        px = np.asarray(x, dtype=np.float64).ravel()
        pz = np.asarray(z, dtype=np.float64).ravel()
        near = None if near_y is None else np.asarray(near_y, dtype=np.float64).ravel()
        position = np.full((len(px), 3), np.nan)
        normal = np.full((len(px), 3), np.nan)
        # why: blocks keep the (point, candidate) pairs to a bounded size.
        for first in range(0, len(px), BATCH_POINTS):
            block = slice(first, first + BATCH_POINTS)
            wanted = None if near is None else near[block]
            position[block], normal[block] = self._answer(px[block], pz[block], wanted)
        return Hits(position, normal)

    def _answer(
        self, x: np.ndarray, z: np.ndarray, near_y: np.ndarray | None
    ) -> tuple[np.ndarray, np.ndarray]:
        """(position, normal), each (n, 3) and NaN where missed, for one block of points."""
        position = np.full((len(x), 3), np.nan)
        normal = np.full((len(x), 3), np.nan)
        # Step 1: every (point, candidate triangle) pair from the point's cell.
        key = _key(np.floor(x / self.cell_m), np.floor(z / self.cell_m))
        start = np.searchsorted(self.keys, key, side="left")
        count = np.searchsorted(self.keys, key, side="right") - start
        point = np.repeat(np.arange(len(x)), count)
        offsets = np.arange(len(point)) - np.repeat(np.cumsum(count) - count, count)
        tri = self.order[np.repeat(start, count) + offsets]
        # Step 2: barycentric weights in the x-z plane; keep the pairs that hit.
        corners = self.triangles[tri]
        weights = _weights(corners, self.det[tri], x[point], z[point])
        inside = np.minimum(np.minimum(weights[0], weights[1]), weights[2]) >= -BARYCENTRIC_SLACK
        point, corners = point[inside], corners[inside]
        wa, wb, wc = (w[inside, None] for w in weights)
        # Step 3: the hit points, as `hit` sums them (a, then b, then c).
        a, b, c = corners[:, 0], corners[:, 1], corners[:, 2]
        found = wa * a + wb * b + wc * c
        # Step 4: per point the best hit (nearest `near_y`, else highest), the first
        # triangle among equals.
        score = -found[:, 1] if near_y is None else np.abs(found[:, 1] - near_y[point])
        order = np.lexsort((tri[inside], score, point))
        first = order[np.r_[True, point[order][1:] != point[order][:-1]]] if len(order) else order
        position[point[first]] = found[first]
        normal[point[first]] = _up_normals(a[first], b[first], c[first])
        return position, normal


def _weights(
    corners: np.ndarray, det: np.ndarray, x: np.ndarray, z: np.ndarray
) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
    """Barycentric weights (wa, wb, wc) of each (x, z) in its paired triangle (m, 3, 3)."""
    a, b, c = corners[:, 0], corners[:, 1], corners[:, 2]
    wa = ((b[:, 2] - c[:, 2]) * (x - c[:, 0]) + (c[:, 0] - b[:, 0]) * (z - c[:, 2])) / det
    wb = ((c[:, 2] - a[:, 2]) * (x - c[:, 0]) + (a[:, 0] - c[:, 0]) * (z - c[:, 2])) / det
    return wa, wb, 1.0 - wa - wb


def _up_normals(a: np.ndarray, b: np.ndarray, c: np.ndarray) -> np.ndarray:
    """(m, 3) unit normals of triangles (a, b, c), each turned to point up."""
    normal = np.cross(b - a, c - a)
    # why: a row-by-row matrix product sums like the 1-D `np.linalg.norm` (a dot
    # product) that the per-point query used, so the normals agree to the last bit.
    length = np.sqrt((normal[:, None, :] @ normal[:, :, None])[:, 0, 0])
    normal = normal / length[:, None]
    return np.where(normal[:, 1:2] < 0, -normal, normal)


def _key(cx: np.ndarray, cz: np.ndarray) -> np.ndarray:
    """One int64 bucket key per (cell x, cell z)."""
    return ((cx.astype(np.int64) + KEY_OFFSET) << 32) | (cz.astype(np.int64) + KEY_OFFSET)


def _buckets(
    triangles: np.ndarray, usable: np.ndarray, cell_m: float
) -> tuple[np.ndarray, np.ndarray]:
    """(sorted bucket keys, triangle index per key) for the `usable` triangles.

    Each triangle goes into every cell its x-z bounding box touches; within a cell
    the triangles stay in index order.
    """
    # Step 1: the cell span of each triangle's x-z bounding box.
    plan = triangles[usable][:, :, [0, 2]]
    low = np.floor(plan.min(axis=1) / cell_m).astype(np.int64)
    high = np.floor(plan.max(axis=1) / cell_m).astype(np.int64)
    width = high[:, 0] - low[:, 0] + 1
    count = width * (high[:, 1] - low[:, 1] + 1)
    # Step 2: enumerate the cells of each span without a Python loop.
    which = np.repeat(np.arange(len(usable)), count)
    k = np.arange(len(which)) - np.repeat(np.cumsum(count) - count, count)
    keys = _key(low[which, 0] + k % width[which], low[which, 1] + k // width[which])
    # why: a stable sort keeps triangle order within each cell.
    order = np.argsort(keys, kind="stable")
    return keys[order], usable[which[order]]


def triangles_of(positions: np.ndarray, indices: np.ndarray) -> np.ndarray:
    """Triangles (n, 3, 3) from world positions and a flat index list of length 3n."""
    return positions[np.asarray(indices, dtype=np.int64).reshape(-1, 3)]
