"""Where the road is, seen from the run-off: distance to its nearest edge, lap distance there.

Wear on run-off follows the road: ruts and rubber run along it and fade with the
distance from its edge. The road's two edges are sampled as points every
`EDGE_STEP_M` along the lap, each with its distance along the lap `s`; a field of
(distance, s) is found by brute force on a coarse grid (only the points near the
chart can matter) and interpolated per texel, which is smooth enough for marks
metres long.
"""

from __future__ import annotations

from dataclasses import dataclass

import numpy as np

EDGE_STEP_M = 0.5
"""Spacing of the edge samples: the field's distance error is at most half of it."""
FIELD_STEP_M = 1.0
"""Spacing of the coarse field grid."""
REACH_M = 25.0
"""Edges farther than this from a chart are not searched; the distance is capped there
(every wear effect has faded or settled by then)."""
CHUNK = 4096
"""Grid points measured against the edge samples at once (bounds the memory)."""


@dataclass(frozen=True)
class TrackEdges:
    """The road's edges as plan points (m, 2) in (x, z), each with its lap distance `s`."""

    points: np.ndarray
    s: np.ndarray


@dataclass(frozen=True)
class EdgeField:
    """Distance to the nearest road edge and the lap distance there, on a grid.

    Grid point (i, j) is at world (x0 + j * step, z0 + i * step).
    """

    x0: float
    z0: float
    step: float
    distance: np.ndarray
    s: np.ndarray

    def sample(self, x: np.ndarray, z: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
        """(distance, s) at world points (x, z), interpolated bilinearly."""
        return (
            bilinear(self.distance, (x - self.x0) / self.step, (z - self.z0) / self.step),
            bilinear(self.s, (x - self.x0) / self.step, (z - self.z0) / self.step),
        )


def track_edges(positions: np.ndarray, s: np.ndarray, step_m: float = EDGE_STEP_M) -> TrackEdges:
    """Edge samples of a road grid: `positions` (rows, columns, 3), `s` per row.

    The first and last columns are the road's edges; each is resampled to at most
    `step_m` between points, with `s` interpolated.
    """
    points, distances = [], []
    for column in (0, positions.shape[1] - 1):
        line = positions[:, column][:, [0, 2]]
        lengths = np.linalg.norm(np.diff(line, axis=0), axis=1)
        steps = np.maximum(np.ceil(lengths / step_m).astype(int), 1)
        # Each segment gives its start and `steps - 1` points along it; the last row ends it.
        t = np.concatenate([np.arange(n) / n for n in steps])
        start = np.repeat(np.arange(len(lengths)), steps)
        points.append(line[start] + (line[start + 1] - line[start]) * t[:, None])
        distances.append(s[start] + (s[start + 1] - s[start]) * t)
        points.append(line[-1:])
        distances.append(s[-1:])
    return TrackEdges(np.concatenate(points), np.concatenate(distances))


def edge_field(edges: TrackEdges, box: tuple[float, float, float, float]) -> EdgeField:
    """The field over `box` (x0, z0, width, depth) in metres, one `FIELD_STEP_M` margin round it."""
    # Step 1: the grid, and the edge points that can be nearest to it.
    x0, z0, width, depth = box
    xs = np.arange(x0 - FIELD_STEP_M, x0 + width + 2 * FIELD_STEP_M, FIELD_STEP_M)
    zs = np.arange(z0 - FIELD_STEP_M, z0 + depth + 2 * FIELD_STEP_M, FIELD_STEP_M)
    gx, gz = np.meshgrid(xs, zs)
    grid = np.stack([gx.ravel(), gz.ravel()], axis=1)
    lo, hi = grid.min(axis=0) - REACH_M, grid.max(axis=0) + REACH_M
    near = np.all((edges.points >= lo) & (edges.points <= hi), axis=1)
    points, s = edges.points[near], edges.s[near]
    distance = np.full(len(grid), REACH_M)
    along = np.zeros(len(grid))
    # Step 2: nearest point by brute force, a chunk of the grid at a time.
    for start in range(0, len(grid) if len(points) else 0, CHUNK):
        part = grid[start : start + CHUNK]
        # |a - b|^2 = |a|^2 + |b|^2 - 2 a.b, as one matrix product (much faster).
        squared = (part**2).sum(axis=1)[:, None] + (points**2).sum(axis=1)[None, :]
        squared -= 2.0 * part @ points.T
        nearest = squared.argmin(axis=1)
        found = np.sqrt(np.maximum(squared[np.arange(len(part)), nearest], 0.0))
        distance[start : start + CHUNK] = np.minimum(found, REACH_M)
        along[start : start + CHUNK] = s[nearest]
    shape = gx.shape
    return EdgeField(
        float(xs[0]), float(zs[0]), FIELD_STEP_M, distance.reshape(shape), along.reshape(shape)
    )


def bilinear(grid: np.ndarray, gx: np.ndarray, gz: np.ndarray) -> np.ndarray:
    """`grid` (rows, columns) read at fractional column `gx` and row `gz`, clamped to its edge."""
    rows, columns = grid.shape
    gx = np.clip(gx, 0.0, columns - 1.0)
    gz = np.clip(gz, 0.0, rows - 1.0)
    j = np.minimum(np.floor(gx).astype(int), max(columns - 2, 0))
    i = np.minimum(np.floor(gz).astype(int), max(rows - 2, 0))
    tx, tz = gx - j, gz - i
    j1, i1 = np.minimum(j + 1, columns - 1), np.minimum(i + 1, rows - 1)
    top = grid[i, j] + (grid[i, j1] - grid[i, j]) * tx
    bottom = grid[i1, j] + (grid[i1, j1] - grid[i1, j]) * tx
    return np.asarray(top + (bottom - top) * tz)
