"""The ground an ingest covers: the track's extent on the plan plus a margin, as a grid.

The grid follows the document's own `terrain.heightmap` convention, so later stages
read both alike: `origin` is the south-west node as plan (east, north) metres, rows
run northwards from it and columns eastwards, at one spacing.
"""

from __future__ import annotations

import math
from collections.abc import Iterator, Mapping
from dataclasses import dataclass
from typing import Any

import numpy as np

from stb_plus.ingest.geo import GeoFrame

DEFAULT_SPACING_M = 10.0
"""Grid spacing, metres: the land-cover data's native resolution."""
DEFAULT_MARGIN_M = 300.0
"""Ground kept round the track's extent, metres: room for run-off, banks and scenery."""
MIN_SPACING_M = 1.0
"""Finest spacing accepted, metres; the open sources are 10 to 30 m."""
MAX_GRID_NODES = 4_000_000
"""Most nodes in one grid (16 MB of float32 heights), so a crafted document cannot ask for more."""


class AreaError(ValueError):
    """The track has no extent, or its grid would be unreasonable."""


@dataclass(frozen=True)
class Grid:
    """A regular grid on the plan.

    Attributes:
        origin_m: the south-west node as plan (east, north), metres.
        spacing_m: distance between neighbouring nodes, metres.
        cols: nodes from west to east.
        rows: nodes from south to north.

    """

    origin_m: tuple[float, float]
    spacing_m: float
    cols: int
    rows: int

    def nodes(self) -> tuple[np.ndarray, np.ndarray]:
        """Plan east and north of every node, each shaped (rows, cols)."""
        east = self.origin_m[0] + self.spacing_m * np.arange(self.cols)
        north = self.origin_m[1] + self.spacing_m * np.arange(self.rows)
        grid_e, grid_n = np.meshgrid(east, north)
        return grid_e, grid_n

    def lonlat_bounds(self, frame: GeoFrame) -> tuple[float, float, float, float]:
        """West, south, east and north limits (degrees) of the grid on the earth.

        Taken over the grid's border nodes, which bound the whole grid because the
        tangent plane maps straight lines to near-straight curves over a few kilometres.
        """
        east, north = self.nodes()
        border_e = np.concatenate([east[0], east[-1], east[:, 0], east[:, -1]])
        border_n = np.concatenate([north[0], north[-1], north[:, 0], north[:, -1]])
        lon, lat = frame.to_lonlat(border_e, border_n)
        return float(lon.min()), float(lat.min()), float(lon.max()), float(lat.max())

    def to_json(self) -> dict[str, Any]:
        """The grid as the document's heightmap fields (`originM`, `spacingM`, `cols`, `rows`)."""
        return {
            "originM": list(self.origin_m),
            "spacingM": self.spacing_m,
            "cols": self.cols,
            "rows": self.rows,
        }


def track_points(document: Mapping[str, Any]) -> Iterator[tuple[float, float]]:
    """Plan (east, north) of every centreline sample and area outline point.

    The kn5 frame has z pointing south, so plan north is -z.
    """
    # Step 1: the road itself.
    for sample in (document.get("centreline") or {}).get("samples", []):
        yield float(sample["p"][0]), -float(sample["p"][2])
    # Step 2: run-off, grass and other areas reach further than the road.
    for area in document.get("areas") or []:
        for point in area.get("outline", []):
            yield float(point["p"][0]), -float(point["p"][2])


def grid_over(
    document: Mapping[str, Any],
    spacing_m: float = DEFAULT_SPACING_M,
    margin_m: float = DEFAULT_MARGIN_M,
) -> Grid:
    """The grid covering the track's extent plus `margin_m`, at `spacing_m`.

    The origin snaps to a whole multiple of the spacing, so a small edit to the track
    keeps the same nodes (and the same cache entry) unless the extent really grows.
    Raises AreaError for an empty track, a spacing below MIN_SPACING_M, a negative
    margin, or a grid over MAX_GRID_NODES.
    """
    # Step 1: check the settings and gather the extent.
    if not (math.isfinite(spacing_m) and spacing_m >= MIN_SPACING_M):
        raise AreaError(f"spacing {spacing_m} m is below {MIN_SPACING_M} m")
    if not (math.isfinite(margin_m) and margin_m >= 0.0):
        raise AreaError(f"margin {margin_m} m must be zero or more")
    points = np.array(list(track_points(document)), dtype=float).reshape(-1, 2)
    if not len(points) or not np.isfinite(points).all():
        raise AreaError("the track has no centreline or area points to cover")
    low, high = points.min(axis=0) - margin_m, points.max(axis=0) + margin_m
    # Step 2: snap outwards to the spacing and count nodes.
    first = np.floor(low / spacing_m)
    counts = np.ceil(high / spacing_m) - first + 1
    # why: count in floats first, so a huge extent cannot wrap when made an integer.
    if float(counts[0]) * float(counts[1]) > MAX_GRID_NODES:
        raise AreaError(f"grid of {counts[0]:.0f} x {counts[1]:.0f} nodes is over {MAX_GRID_NODES}")
    cols, rows = counts.astype(int)
    origin = (float(first[0] * spacing_m), float(first[1] * spacing_m))
    return Grid(origin, float(spacing_m), int(cols), int(rows))
