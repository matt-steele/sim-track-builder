"""The visual road as a grid of vertices, built from the document's centreline samples.

Each sample becomes one row across the road; each row has one vertex per profile
column, from the right edge (u = -1) to the left edge (u = +1), the same columns the
editor uses. Heights follow the document's design (centre height, banking, profile);
`stb_plus.build.conform` then lays them on the physics surface.
"""

from __future__ import annotations

from dataclasses import dataclass
from typing import Any

import numpy as np

UP = np.array([0.0, 1.0, 0.0])
"""World up (kn5 frame: +Y)."""
COLUMNS = 25
"""Vertices across the road: the editor's profile columns."""
UV_TILE_M = 4.0
"""Metres of road per texture repeat, across and along."""
MIN_LEVEL_LENGTH = 1e-6
"""Shortest level side vector taken as a direction; shorter ones fall back or fail."""


@dataclass(frozen=True)
class RoadGrid:
    """Road vertices `positions` (rows, columns, 3), their UVs and each row's distance."""

    positions: np.ndarray
    uvs: np.ndarray
    s: np.ndarray
    closed: bool

    @property
    def shape(self) -> tuple[int, int]:
        """(rows, columns)."""
        return (self.positions.shape[0], self.positions.shape[1])


def lateral_steps(columns: int = COLUMNS) -> np.ndarray:
    """The u value of each column, evenly from -1 (right edge) to +1 (left edge)."""
    return np.linspace(-1.0, 1.0, columns)


def road_grid(document: dict[str, Any], columns: int = COLUMNS) -> RoadGrid:
    """The road grid for the document's centreline (design heights, not yet conformed)."""
    samples = document["centreline"]["samples"]
    u = lateral_steps(columns)
    # Row by row: centre, left vector, widths, then the design height offsets.
    rows = [_row(sample, u) for sample in samples]
    positions = np.stack(rows)
    s = np.array([sample["s"] for sample in samples], dtype=np.float64)
    return RoadGrid(positions, _uvs(positions, s), s, bool(document["meta"]["closed"]))


def left_vector(sample: dict[str, Any]) -> np.ndarray:
    """The sample's unit vector to the left: `side` if given, else UP x forward, level.

    A `side` with no level length (zero, or straight up) falls back to UP x forward; a
    sample with neither is a broken document, so it fails naming the sample's distance.
    """
    tried = [np.cross(UP, np.asarray(sample.get("forward", (0.0, 0.0, 0.0)), dtype=np.float64))]
    if "side" in sample:
        tried.insert(0, np.asarray(sample["side"], dtype=np.float64))
    for candidate in tried:
        side = candidate.copy()
        side[1] = 0.0
        length = np.linalg.norm(side)
        if length > MIN_LEVEL_LENGTH:
            return np.asarray(side / length)
    raise ValueError(
        f"centreline sample at s={sample.get('s', '?')} has no level side or forward direction"
    )


def profile_heights(sample: dict[str, Any], u: np.ndarray) -> np.ndarray:
    """Profile offsets at each u, interpolated from the sample's profile (0 if flat)."""
    points = sample.get("profile")
    if not points:
        return np.zeros_like(u)
    known = sorted((p["u"], p["h"]) for p in points)
    return np.asarray(np.interp(u, [k[0] for k in known], [k[1] for k in known]))


def _row(sample: dict[str, Any], u: np.ndarray) -> np.ndarray:
    """One row of vertices across the road at `sample`."""
    # Lateral distance of each column: negative u to the right, positive to the left.
    widths = np.where(u < 0, sample["halfWidthRight"], sample["halfWidthLeft"])
    lateral = u * widths
    centre = np.asarray(sample["p"], dtype=np.float64)
    points = centre + np.outer(lateral, left_vector(sample))
    # Banking rises to the left; the profile adds its own shape on top.
    points[:, 1] += sample.get("crossSlope", 0.0) * lateral + profile_heights(sample, u)
    return np.asarray(points)


def _uvs(positions: np.ndarray, s: np.ndarray) -> np.ndarray:
    """UVs in metres over `UV_TILE_M`: u across from the right edge, v along by distance."""
    across = np.linalg.norm(positions - positions[:, :1, :], axis=2)
    along = np.broadcast_to(s[:, None], across.shape)
    return np.asarray(np.stack([across, along], axis=2) / UV_TILE_M)


def grid_faces(rows: int, columns: int, wrap: bool) -> np.ndarray:
    """Quads (n, 4) joining row r to r + 1, and the last row to the first when `wrap`.

    Wound so their right-hand normal points up: along the road first, then towards
    the left edge (forward x left is +Y when left is UP x forward).
    """
    # Vertex index of (row, column) is row * columns + column.
    pairs = [(r, r + 1) for r in range(rows - 1)]
    if wrap:
        pairs.append((rows - 1, 0))
    quads = [
        (a * columns + c, b * columns + c, b * columns + c + 1, a * columns + c + 1)
        for a, b in pairs
        for c in range(columns - 1)
    ]
    return np.array(quads, dtype=np.int64).reshape(-1, 4)


CHUNK_LENGTH_M = 200.0
"""Target road length per chunk; later live updates rebuild only changed chunks."""


def chunk_rows(s: np.ndarray, closed: bool, length_m: float = CHUNK_LENGTH_M) -> list[np.ndarray]:
    """Row indices of each chunk, cut every `length_m` along the road.

    Neighbouring chunks share their boundary row, so their seams meet exactly; on a
    closed lap the last chunk ends on row 0.
    """
    # Step 1: the first row of each chunk.
    count = len(s)
    starts = sorted(
        {int(np.searchsorted(s, k * length_m)) for k in range(int(s[-1] // length_m) + 1)}
    )
    starts = [i for i in starts if i < count - 1] or [0]
    # Step 2: each chunk runs to the next one's first row (or the end, or row 0).
    ends = [*starts[1:], 0 if closed else count - 1]
    chunks = []
    for start, end in zip(starts, ends, strict=True):
        if end == 0:
            chunks.append(np.r_[np.arange(start, count), 0])
        else:
            chunks.append(np.arange(start, end + 1))
    return chunks
