"""Nearest point in plan, for many queries at once.

Scatter keeps its candidates a set distance from the road edges and walls, and props
keep their footprints clear of them, so every candidate asks "how far is the nearest
of these points, and which is it?". Comparing every query with every point took
about a tenth of the Cholla export (T-72). The points are bucketed in square cells;
each query compares only with the points in cells that can hold its nearest one, and
the answer is exactly the brute-force one: the same distance and, among equally near
points, the lowest index.
"""

from __future__ import annotations

import numpy as np

CELL_M = 16.0
"""Side of a point cell, metres: a few road rows or wall segments per cell."""
BRUTE_POINTS = 64
"""Up to this many points every query is compared with every point."""
QUERY_BLOCK = 1024
"""Queries per block, to bound the memory of the (query, cell or point) pairs."""
BOUND_SLACK = 1e-9
"""Relative slack on the bound test, so rounding can never drop the nearest cell."""


def nearest(queries: np.ndarray, points: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
    """(distance, index) of the nearest of `points` (m, 2) to each query (n, 2), in plan.

    Distances are infinite and indices -1 for every query when `points` is empty.
    Among equally near points the lowest index wins. Works in blocks of queries so
    memory stays bounded on long tracks.
    """
    queries = np.asarray(queries, dtype=np.float64).reshape(-1, 2)
    points = np.asarray(points, dtype=np.float64).reshape(-1, 2)
    distance = np.full(len(queries), np.inf)
    index = np.full(len(queries), -1, dtype=np.int64)
    if not len(points):
        return distance, index
    cells = None if len(points) <= BRUTE_POINTS else PointCells(points)
    for first in range(0, len(queries), QUERY_BLOCK):
        block = slice(first, first + QUERY_BLOCK)
        found = brute(queries[block], points) if cells is None else cells.nearest(queries[block])
        distance[block], index[block] = found
    return distance, index


def brute(queries: np.ndarray, points: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
    """(distance, index) of the nearest of `points` to each query, comparing with all."""
    gaps = queries[:, None, :] - points[None, :, :]
    squared = np.einsum("ijk,ijk->ij", gaps, gaps)
    found = squared.argmin(axis=1)
    return np.sqrt(squared[np.arange(len(queries)), found]), found


class PointCells:
    """Points bucketed in square plan cells, with each cell's bounding box."""

    def __init__(self, points: np.ndarray, cell_m: float = CELL_M) -> None:
        """Buckets `points` (m, 2) in cells of side `cell_m` metres."""
        self.points = points
        self.cell_m = cell_m
        # Step 1: each point's cell, and the points sorted by cell (index order within).
        cell = np.floor(points / cell_m).astype(np.int64)
        _, which = np.unique(cell, axis=0, return_inverse=True)
        which = which.ravel()
        self.members = np.argsort(which, kind="stable")
        self.count = np.bincount(which)
        self.start = np.cumsum(self.count) - self.count
        # Step 2: each cell's box (of its own points) and one point in it.
        self.low = np.full((len(self.count), 2), np.inf)
        self.high = np.full((len(self.count), 2), -np.inf)
        np.minimum.at(self.low, which, points)
        np.maximum.at(self.high, which, points)
        self.sample = points[self.members[self.start]]

    def nearest(self, queries: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
        """(distance, index) of the nearest point to each query, exactly as `brute`."""
        # Step 1: the cells that may hold the nearest point of anything in each query's
        # cell, then each query paired with those cells only.
        qcell = np.floor(queries / self.cell_m).astype(np.int64)
        boxes, which = np.unique(qcell, axis=0, return_inverse=True)
        lists, offsets = self._cells_near(boxes * self.cell_m)
        count = np.diff(offsets)[which.ravel()]
        query = np.repeat(np.arange(len(queries)), count)
        cell = lists[np.repeat(offsets[which.ravel()], count) + _ramp(count)]
        # Step 2: per query, no point is nearer than its cell's box and a cell's sample
        # bounds the answer from above; only cells within that bound can win.
        lower = _squared(_box_gap(queries[query], self.low[cell], self.high[cell]))
        upper = np.full(len(queries), np.inf)
        np.minimum.at(upper, query, _squared(queries[query] - self.sample[cell]))
        keep = lower <= upper[query] * (1.0 + BOUND_SLACK)
        query, cell = query[keep], cell[keep]
        # Step 3: every point of those cells, paired with its query.
        count = self.count[cell]
        pair = np.repeat(query, count)
        point = self.members[np.repeat(self.start[cell], count) + _ramp(count)]
        # Step 4: squared distances as `brute` sums them; nearest, then lowest index.
        squared = _squared(queries[pair] - self.points[point])
        order = np.lexsort((point, squared, pair))
        first = order[np.r_[True, pair[order][1:] != pair[order][:-1]]]
        return np.sqrt(squared[first]), point[first]

    def _cells_near(self, corners: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
        """(cells, offsets): the point cells that may serve each query cell.

        `corners` (q, 2) are the query cells' low corners; query cell i is served by
        `cells[offsets[i]:offsets[i + 1]]`. A point cell can win only if its box is no
        farther from the query cell than the farthest corner of the query cell is from
        some cell's sample point.
        """
        # Step 1: the farthest any point of the query cell is from each sample.
        far = np.maximum(
            np.abs(corners[:, None] - self.sample[None]),
            np.abs(corners[:, None] + self.cell_m - self.sample[None]),
        )
        upper = np.einsum("ijk,ijk->ij", far, far).min(axis=1)
        # Step 2: the gap between the query cell and each point cell's box.
        gap = np.maximum(
            np.maximum(self.low[None] - (corners[:, None] + self.cell_m), 0.0),
            corners[:, None] - self.high[None],
        )
        lower = np.einsum("ijk,ijk->ij", gap, gap)
        rows, cells = np.nonzero(lower <= upper[:, None] * (1.0 + BOUND_SLACK))
        offsets = np.r_[0, np.cumsum(np.bincount(rows, minlength=len(corners)))]
        return cells, offsets


def _ramp(count: np.ndarray) -> np.ndarray:
    """0, 1, .., count[0] - 1, 0, 1, .., count[1] - 1, ...: positions within each run."""
    return np.asarray(np.arange(int(count.sum())) - np.repeat(np.cumsum(count) - count, count))


def _box_gap(points: np.ndarray, low: np.ndarray, high: np.ndarray) -> np.ndarray:
    """(n, 2) how far each point lies outside its paired box, per axis (0 inside)."""
    return np.asarray(np.maximum(np.maximum(low - points, 0.0), points - high))


def _squared(vectors: np.ndarray) -> np.ndarray:
    """(n,) squared length of each row of `vectors` (n, 2)."""
    return np.asarray(np.einsum("ij,ij->i", vectors, vectors))
