"""The road surface grid in track space (STBG-FR-25, `docs/stbg/0.3.0/FORMAT.md`).

Cell `(c, r)` sits `s = c * along` metres down the racing line and `t = across_min + r *
across` metres to its right (`forward x up`). It holds the road's height above the racing
line's own height at `s` and the index of the surface there, read from the finished road's
collision meshes (`ground.Geometry.road`). Cells off the road hold height 0 and surface 255.
"""

from __future__ import annotations

import struct
from collections.abc import Sequence
from dataclasses import dataclass
from typing import Any

import numpy as np

from stb_plus.build import LineFrames
from stb_plus.scatter.nearest_points import nearest
from stb_plus.stbg.constants import (
    ROAD_ACROSS_M,
    ROAD_ALONG_M,
    ROAD_GRID_FILE,
    ROAD_LAYOUT,
    ROAD_MAGIC,
    ROAD_MAX_ACROSS_M,
    ROAD_MAX_CELLS,
    ROAD_NO_SURFACE,
)
from stb_plus.stbg.ground import Geometry, LayeredProbe, stacked

RATIO_EPSILON = 1e-9
"""Tolerance when dividing a length by a spacing, so 400 / 100 is 4 columns, not 5."""
HEADER = struct.Struct("<4sHHII")
"""File header: magic, layout major and minor, columns, rows."""
MIN_STEP_M = 1e-9
"""Racing line samples closer than this along the line are one sample."""


@dataclass(frozen=True)
class RoadSpec:
    """The grid's shape: the manifest's `road_surface` numbers."""

    columns: int
    rows: int
    along_spacing_m: float
    across_min_m: float
    across_spacing_m: float

    def entry(self) -> dict[str, Any]:
        """The manifest `road_surface` block."""
        return {
            "file": ROAD_GRID_FILE,
            "columns": self.columns,
            "rows": self.rows,
            "along_spacing_m": self.along_spacing_m,
            "across_min_m": self.across_min_m,
            "across_spacing_m": self.across_spacing_m,
        }


@dataclass(frozen=True)
class RoadParts:
    """What the road grid adds to a handoff: its manifest block and its file."""

    entry: dict[str, Any]
    files: dict[str, bytes]


def expected_columns(length_m: float, spacing_m: float, *, closed: bool) -> int:
    """Columns a lap needs: a closed lap does not repeat its first, an open one reaches its end."""
    steps = max(int(np.ceil(length_m / spacing_m - RATIO_EPSILON)), 1)
    return steps if closed else steps + 1


def expected_rows(low_m: float, high_m: float, spacing_m: float) -> int:
    """Rows from `low_m` to at least `high_m` at `spacing_m`."""
    return max(int(np.ceil((high_m - low_m) / spacing_m - RATIO_EPSILON)), 1) + 1


def right_of(frames: LineFrames) -> np.ndarray:
    """(n, 3) unit vectors to the right of each frame: `forward x up`."""
    right = np.cross(frames.forward, frames.up)
    length = np.linalg.norm(right, axis=1, keepdims=True)
    return np.asarray(right / np.maximum(length, MIN_STEP_M))


def _unit(vectors: np.ndarray) -> np.ndarray:
    """`vectors` (n, 3) scaled to unit length."""
    return np.asarray(
        vectors / np.maximum(np.linalg.norm(vectors, axis=1, keepdims=True), MIN_STEP_M)
    )


def columns_at(frames: LineFrames, length_m: float, count: int, spacing_m: float) -> LineFrames:
    """The frames at `count` columns `spacing_m` apart, interpolated along the line.

    A closed line wraps over `length_m`; an open one holds its end frames beyond its ends.
    Interpolated directions are scaled to unit length again.
    """
    keep = np.r_[True, np.diff(frames.s) > MIN_STEP_M]
    s = frames.s[keep]
    at = np.arange(count) * spacing_m
    period = length_m if frames.closed else None

    def lerp(values: np.ndarray) -> np.ndarray:
        """`values` (n, 3) of the kept samples at every column."""
        return np.stack(
            [np.interp(at, s, values[keep][:, i], period=period) for i in range(3)], axis=1
        )

    return LineFrames(
        at,
        lerp(frames.position),
        _unit(lerp(frames.forward)),
        _unit(lerp(frames.up)),
        np.ones(count, bool),
        frames.source,
        frames.closed,
    )


def across_range(frames: LineFrames, vertices: np.ndarray) -> tuple[float, float]:
    """(lowest, highest) `t` of `vertices` (m, 3) from the racing line, within the grid's reach.

    Each vertex is measured from its nearest racing line sample; vertices further than
    `ROAD_MAX_ACROSS_M` from the line belong to some other road and are ignored. The range
    always holds 0 and is rounded out to whole rows.
    """
    flat = vertices[:, [0, 2]]
    distance, index = nearest(flat, frames.position[:, [0, 2]])
    near = distance <= ROAD_MAX_ACROSS_M
    if not near.any():
        return 0.0, 0.0
    offset = vertices[near] - frames.position[index[near]]
    t = np.einsum("ij,ij->i", offset, right_of(frames)[index[near]])
    low = min(float(t.min()), 0.0)
    high = max(float(t.max()), 0.0)
    return (
        float(np.floor(low / ROAD_ACROSS_M) * ROAD_ACROSS_M),
        float(np.ceil(high / ROAD_ACROSS_M) * ROAD_ACROSS_M),
    )


def road_bytes(columns: int, rows: int, heights: np.ndarray, surfaces: np.ndarray) -> bytes:
    """The `STBR` file: header, float32 heights, then u8 surface ids, both column-major."""
    head = HEADER.pack(ROAD_MAGIC, *ROAD_LAYOUT, columns, rows)
    return (
        head + np.ascontiguousarray(heights, "<f4").tobytes() + surfaces.astype(np.uint8).tobytes()
    )


def road_parts(
    geometry: Geometry, order: Sequence[str], frames: LineFrames, length_m: float
) -> RoadParts | None:
    """The road grid of the collected road, or None when there is no road geometry.

    `order` is the manifest's surface ids, which number the surfaces; `length_m` is the
    lap's length. Raises ValueError for more cells than the format allows or surfaces
    that leave no id for "none".
    """
    # Step 1: the grid's shape, from the lap and how far the road reaches either side.
    groups = stacked(geometry.road, order)
    vertices = np.concatenate(
        [tris.reshape(-1, 3) for tris in groups if len(tris)] or [np.zeros((0, 3))]
    )
    if not len(vertices):
        return None
    if len(order) >= ROAD_NO_SURFACE:
        raise ValueError(f"{len(order)} surfaces leave no id for 'none' in the road grid")
    low, high = across_range(frames, vertices)
    columns = expected_columns(length_m, ROAD_ALONG_M, closed=frames.closed)
    spec = RoadSpec(
        columns, expected_rows(low, high, ROAD_ACROSS_M), ROAD_ALONG_M, low, ROAD_ACROSS_M
    )
    if spec.columns * spec.rows > ROAD_MAX_CELLS:
        raise ValueError(f"{spec.columns * spec.rows} road grid cells is over {ROAD_MAX_CELLS}")
    # Step 2: world positions of every cell, column by column, and the road under them.
    line = columns_at(frames, length_m, spec.columns, spec.along_spacing_m)
    t = low + np.arange(spec.rows) * ROAD_ACROSS_M
    right = right_of(line)
    cells = line.position[:, None, :] + right[:, None, :] * t[None, :, None]
    height, which = LayeredProbe(groups).probe(cells[..., 0], cells[..., 2])
    # Step 3: heights above the racing line, none cells zeroed.
    heights = np.where(which >= 0, height - np.repeat(line.position[:, 1], spec.rows), 0.0)
    surfaces = np.where(which >= 0, which, ROAD_NO_SURFACE)
    data = road_bytes(spec.columns, spec.rows, heights, surfaces)
    return RoadParts(spec.entry(), {ROAD_GRID_FILE: data})
