"""Probing built meshes from above, many points at once.

Scatter stands on the meshes the build really made (dev bible: place things on
the final geometry, not on the model that produced it), and its check uses this
same probe. `SurfaceIndex` in the core answers one point at a time in Python; this
one buckets triangles on an x-z grid the same way but answers a whole batch with
array operations, because a track takes tens of thousands of probes.
"""

from __future__ import annotations

from dataclasses import dataclass

import numpy as np

CELL_M = 4.0
"""Side of a bucket, metres (as `SurfaceIndex`)."""
BARYCENTRIC_SLACK = 1e-9
"""How far outside a triangle (barycentric) a point may sit and still hit it."""
DEGENERATE_AREA = 1e-12
"""Doubled x-z area below which a triangle is vertical or collapsed and is skipped."""
KEY_OFFSET = 1 << 30
"""Added to cell numbers so both halves of a bucket key are positive."""
DISTANCE_BLOCK = 256
"""Queries per block in `nearest`, to bound its memory."""


@dataclass(frozen=True)
class Probe:
    """What lies under each probed point.

    Attributes:
        height: (n,) highest surface height, NaN where nothing is under the point.
        up: (n,) the y part of that triangle's unit normal (1 is level), NaN where missed.

    """

    height: np.ndarray
    up: np.ndarray

    @property
    def hit(self) -> np.ndarray:
        """(n,) True where a surface is under the point."""
        return np.asarray(np.isfinite(self.height))


class GroundProbe:
    """A bucket grid over triangles for batched "what is under (x, z)?" queries."""

    def __init__(self, triangles: np.ndarray, cell_m: float = CELL_M) -> None:
        """Indexes `triangles`, shape (n, 3, 3) in the kn5 frame (y up).

        Vertical and collapsed triangles are dropped: nothing can stand on them.
        """
        tris = np.asarray(triangles, dtype=np.float64).reshape(-1, 3, 3)
        a, b, c = tris[:, 0], tris[:, 1], tris[:, 2]
        det = (b[:, 2] - c[:, 2]) * (a[:, 0] - c[:, 0]) + (c[:, 0] - b[:, 0]) * (a[:, 2] - c[:, 2])
        keep = np.abs(det) >= DEGENERATE_AREA
        self.triangles = tris[keep]
        self.det = det[keep]
        normal = np.cross(b[keep] - a[keep], c[keep] - a[keep])
        self.up = np.abs(normal[:, 1]) / np.linalg.norm(normal, axis=1)
        self.cell_m = cell_m
        self.keys, self.order = _buckets(self.triangles, cell_m)

    def probe(self, x: np.ndarray, z: np.ndarray) -> Probe:
        """The highest surface under each (x, z) and how level it is there."""
        px, pz = np.asarray(x, dtype=np.float64).ravel(), np.asarray(z, dtype=np.float64).ravel()
        height = np.full(len(px), np.nan)
        up = np.full(len(px), np.nan)
        # Step 1: every (point, candidate triangle) pair from the point's bucket.
        key = _key(np.floor(px / self.cell_m), np.floor(pz / self.cell_m))
        start = np.searchsorted(self.keys, key, side="left")
        count = np.searchsorted(self.keys, key, side="right") - start
        point = np.repeat(np.arange(len(px)), count)
        if not len(point):
            return Probe(height, up)
        offsets = np.arange(len(point)) - np.repeat(np.cumsum(count) - count, count)
        tri = self.order[np.repeat(start, count) + offsets]
        # Step 2: barycentric weights in the x-z plane, then the hits' heights.
        weights = self._weights(tri, px[point], pz[point])
        inside = weights.min(axis=1) >= -BARYCENTRIC_SLACK
        point, tri, weights = point[inside], tri[inside], weights[inside]
        y = np.einsum("ij,ij->i", weights, self.triangles[tri, :, 1])
        # Step 3: keep the highest hit per point (bridges, overlapping surfaces).
        best = np.full(len(px), -np.inf)
        np.maximum.at(best, point, y)
        top = y >= best[point]
        height[point[top]] = y[top]
        up[point[top]] = self.up[tri[top]]
        return Probe(height, up)

    def _weights(self, tri: np.ndarray, x: np.ndarray, z: np.ndarray) -> np.ndarray:
        """(m, 3) barycentric weights of each (x, z) in its paired triangle."""
        corners = self.triangles[tri]
        a, b, c = corners[:, 0], corners[:, 1], corners[:, 2]
        det = self.det[tri]
        wa = ((b[:, 2] - c[:, 2]) * (x - c[:, 0]) + (c[:, 0] - b[:, 0]) * (z - c[:, 2])) / det
        wb = ((c[:, 2] - a[:, 2]) * (x - c[:, 0]) + (a[:, 0] - c[:, 0]) * (z - c[:, 2])) / det
        return np.stack([wa, wb, 1.0 - wa - wb], axis=1)


def _key(cx: np.ndarray, cz: np.ndarray) -> np.ndarray:
    """One int64 bucket key per (cell x, cell z)."""
    return ((cx.astype(np.int64) + KEY_OFFSET) << 32) | (cz.astype(np.int64) + KEY_OFFSET)


def _buckets(triangles: np.ndarray, cell_m: float) -> tuple[np.ndarray, np.ndarray]:
    """(sorted bucket keys, triangle index per key): each triangle in every cell it may touch."""
    # Step 1: the cell span of each triangle's x-z bounding box.
    low = np.floor(triangles[:, :, [0, 2]].min(axis=1) / cell_m).astype(np.int64)
    high = np.floor(triangles[:, :, [0, 2]].max(axis=1) / cell_m).astype(np.int64)
    width = high[:, 0] - low[:, 0] + 1
    count = width * (high[:, 1] - low[:, 1] + 1)
    # Step 2: enumerate the cells of each span without a Python loop.
    tri = np.repeat(np.arange(len(triangles)), count)
    k = np.arange(len(tri)) - np.repeat(np.cumsum(count) - count, count)
    cx = low[tri, 0] + k % width[tri]
    cz = low[tri, 1] + k // width[tri]
    keys = _key(cx, cz)
    order = np.argsort(keys, kind="stable")
    return keys[order], tri[order]


def nearest(queries: np.ndarray, points: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
    """(distance, index) of the nearest of `points` (m, 2) to each query (n, 2), in plan.

    Distances are infinite and indices -1 for every query when `points` is empty.
    Works in blocks of queries so memory stays bounded on long tracks.
    """
    queries = np.asarray(queries, dtype=np.float64).reshape(-1, 2)
    points = np.asarray(points, dtype=np.float64).reshape(-1, 2)
    distance = np.full(len(queries), np.inf)
    index = np.full(len(queries), -1, dtype=np.int64)
    if not len(points):
        return distance, index
    for first in range(0, len(queries), DISTANCE_BLOCK):
        block = queries[first : first + DISTANCE_BLOCK]
        gaps = block[:, None, :] - points[None, :, :]
        squared = np.einsum("ijk,ijk->ij", gaps, gaps)
        found = squared.argmin(axis=1)
        index[first : first + DISTANCE_BLOCK] = found
        distance[first : first + DISTANCE_BLOCK] = np.sqrt(squared[np.arange(len(block)), found])
    return distance, index
