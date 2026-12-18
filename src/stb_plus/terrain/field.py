"""Values on a regular plan grid, sampled at kn5 points: heights and land-cover classes.

Every grid here follows the document's `terrain.heightmap` convention (and the ingest
artefact's, which copies it): `origin_m` is the south-west node as plan (east,
north) metres, rows run north and columns east. A kn5 point (x, z) is plan (x, -z).
Points outside the grid take the value of the nearest edge node.
"""

from __future__ import annotations

from collections.abc import Mapping
from dataclasses import dataclass, field
from pathlib import Path, PurePath
from typing import Any

import numpy as np

HEIGHT_DTYPE = np.dtype("<f4")
"""Type of the document's heightmap sidecar: float32 little-endian, row by row."""
MAX_NODES = 4_000_000
"""Most nodes a heightmap may hold, so a crafted document cannot ask for more."""


class FieldError(ValueError):
    """A heightmap is malformed, missing or does not match its declared grid."""


@dataclass(frozen=True)
class GridField:
    """One value per node of a regular plan grid.

    Attributes:
        origin_m: the south-west node as plan (east, north), metres.
        spacing_m: distance between neighbouring nodes, metres.
        values: (rows, cols) values, row 0 the southernmost.

    """

    origin_m: tuple[float, float]
    spacing_m: float
    values: np.ndarray = field(repr=False)

    def _place(self, x: np.ndarray, z: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
        """Fractional (column, row) of kn5 points, clamped onto the grid."""
        rows, cols = self.values.shape
        col = (np.asarray(x, dtype=np.float64) - self.origin_m[0]) / self.spacing_m
        row = (-np.asarray(z, dtype=np.float64) - self.origin_m[1]) / self.spacing_m
        return np.clip(col, 0.0, cols - 1.0), np.clip(row, 0.0, rows - 1.0)

    def bilinear(self, x: np.ndarray, z: np.ndarray) -> np.ndarray:
        """Values at kn5 points (x, z), interpolated between the four nearest nodes."""
        col, row = self._place(x, z)
        rows, cols = self.values.shape
        # The lower corner, kept one short of the last node so the upper one exists.
        c0 = np.minimum(np.floor(col).astype(np.int64), max(cols - 2, 0))
        r0 = np.minimum(np.floor(row).astype(np.int64), max(rows - 2, 0))
        c1, r1 = np.minimum(c0 + 1, cols - 1), np.minimum(r0 + 1, rows - 1)
        fc, fr = col - c0, row - r0
        v = self.values.astype(np.float64)
        south = v[r0, c0] * (1.0 - fc) + v[r0, c1] * fc
        north = v[r1, c0] * (1.0 - fc) + v[r1, c1] * fc
        return np.asarray(south * (1.0 - fr) + north * fr)

    def nearest(self, x: np.ndarray, z: np.ndarray) -> np.ndarray:
        """Values at kn5 points (x, z) from the nearest node, in the grid's own type."""
        col, row = self._place(x, z)
        return np.asarray(self.values[np.rint(row).astype(np.int64), np.rint(col).astype(np.int64)])


def grid_placement(fields: Mapping[str, Any]) -> tuple[tuple[float, float], float]:
    """(origin as plan (east, north), spacing) of a heightmap item, metres.

    Raises FieldError when either is missing, not a number, not finite, or the spacing
    is not above zero.
    """
    try:
        east, north = (float(value) for value in fields["originM"])
        spacing = float(fields["spacingM"])
    except (KeyError, TypeError, ValueError) as error:
        raise FieldError(f"terrain.heightmap is incomplete: {error}") from error
    if not np.isfinite([spacing, east, north]).all():
        raise FieldError("heightmap origin and spacing must be finite")
    if spacing <= 0.0:
        raise FieldError(f"heightmap spacing {spacing:g} must be above zero")
    return (east, north), spacing


def checked_heights(values: np.ndarray, name: str) -> np.ndarray:
    """`values` as (rows, cols) float64 heights; FieldError for no grid, too many nodes or NaN."""
    grid = np.asarray(values, dtype=np.float64)
    if grid.ndim != 2 or not 0 < grid.size <= MAX_NODES:
        raise FieldError(f"heightmap {name} grid {grid.shape} is out of range")
    if not np.isfinite(grid).all():
        raise FieldError(f"heightmap {name} holds values that are not finite")
    return grid


def heightmap_field(document: Mapping[str, Any], folder: Path) -> GridField | None:
    """The document's terrain heights, read from the sidecar beside it in `folder`.

    Returns None when the document has no `terrain.heightmap`. Raises FieldError when
    the sidecar is missing, names a path outside `folder`, or its length or grid is
    wrong (the document is untrusted input).
    """
    # Step 1: the declared grid, checked before any bytes are read.
    fields = document.get("terrain", {}).get("heightmap")
    if not fields:
        return None
    origin, spacing = grid_placement(fields)
    try:
        cols, rows = int(fields["cols"]), int(fields["rows"])
        name = PurePath(str(fields["file"]))
    except (KeyError, TypeError, ValueError) as error:
        raise FieldError(f"terrain.heightmap is incomplete: {error}") from error
    if not (0 < cols * rows <= MAX_NODES and cols > 0):
        raise FieldError(f"heightmap grid {cols} x {rows} is out of range")
    if name.name != str(name) or name.name in ("", ".", ".."):
        raise FieldError(f"heightmap {name} must be a file name beside the document")
    # Step 2: the sidecar, whose length must match the grid exactly.
    try:
        data = (folder / name.name).read_bytes()
    except OSError as error:
        raise FieldError(f"heightmap sidecar {name} unreadable: {error}") from error
    if len(data) != cols * rows * HEIGHT_DTYPE.itemsize:
        raise FieldError(f"heightmap {name} is {len(data)} bytes for a {cols} x {rows} grid")
    values = np.frombuffer(data, dtype=HEIGHT_DTYPE).reshape(rows, cols)
    return GridField(origin, spacing, checked_heights(values, str(name)))
