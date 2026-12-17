"""Sampling tiled open datasets at the grid's nodes.

A `TiledSource` is a dataset published as GeoTIFF tiles on a whole-degree lattice.
Each node is looked up in the tile it falls in: heights by bilinear interpolation
between the four pixel centres round it, classes by the nearest pixel. A tile the
server does not have (the DEMs leave out open ocean) reads as the source's
`missing` value; pixels marked "no data" come back as NaN for `fill_gaps`.
"""

from __future__ import annotations

from collections.abc import Callable
from dataclasses import dataclass

import numpy as np

from stb_plus.ingest.area import Grid
from stb_plus.ingest.artefact import SourceInfo
from stb_plus.ingest.cog import Cog, open_cog
from stb_plus.ingest.fetch import Fetcher
from stb_plus.ingest.geo import GeoFrame

FILL_ROUNDS = 64
"""Rounds of neighbour averaging `fill_gaps` tries before using the fallback."""


@dataclass(frozen=True)
class TiledSource:
    """An open dataset published as GeoTIFF tiles.

    Attributes:
        key: id plus version, for the cache key (e.g. `esa-worldcover-2021-v200`).
        info: name, licence and credit line.
        tile_deg: tile size in degrees; tiles start at whole multiples of it.
        url_of: the URL of the tile whose south-west corner is (latitude, longitude).
        missing: the value of every node in a tile the server does not have.

    """

    key: str
    info: SourceInfo
    tile_deg: int
    url_of: Callable[[int, int], str]
    missing: float
    categorical: bool = False


@dataclass(frozen=True)
class Sampled:
    """Values at every node and what it took to get them.

    Attributes:
        values: (rows, cols) float64; NaN where the data said "no data".
        tiles_read: URLs of the tiles found.
        tiles_missing: URLs of the tiles the server does not have.

    """

    values: np.ndarray
    tiles_read: tuple[str, ...]
    tiles_missing: tuple[str, ...]


def sample_source(source: TiledSource, frame: GeoFrame, grid: Grid, fetcher: Fetcher) -> Sampled:
    """`source` at every node of `grid` placed by `frame` (see `TiledSource.categorical`)."""
    # Step 1: where every node is on the earth, and which tile holds it.
    lon, lat = frame.to_lonlat(*grid.nodes())
    corner_lat = np.floor(lat / source.tile_deg).astype(int) * source.tile_deg
    corner_lon = np.floor(lon / source.tile_deg).astype(int) * source.tile_deg
    values = np.full(lon.shape, np.nan)
    read, missing = [], []
    # Step 2: one tile at a time, only the window its nodes need.
    for tile_lat, tile_lon in sorted(set(zip(corner_lat.ravel(), corner_lon.ravel(), strict=True))):
        url = source.url_of(int(tile_lat), int(tile_lon))
        inside = (corner_lat == tile_lat) & (corner_lon == tile_lon)
        cog = open_cog(fetcher, url)
        if cog is None:
            values[inside] = source.missing
            missing.append(url)
            continue
        values[inside] = sample_cog(cog, lon[inside], lat[inside], source.categorical)
        read.append(url)
    return Sampled(values, tuple(read), tuple(missing))


def sample_cog(cog: Cog, lon: np.ndarray, lat: np.ndarray, nearest: bool) -> np.ndarray:
    """Values of `cog` at points `lon`, `lat` (degrees); NaN where it holds "no data".

    Points past the outermost pixel centres take the edge pixels' values.
    """
    # Step 1: fractional pixel coordinates, pixel centres at whole numbers.
    info = cog.info
    col = np.clip((lon - info.origin[0]) / info.scale[0], 0, info.width - 1)
    row = np.clip((info.origin[1] - lat) / info.scale[1], 0, info.height - 1)
    if nearest:
        cols, rows = np.rint(col).astype(int), np.rint(row).astype(int)
        window, r0, c0 = _window(cog, (rows, rows), (cols, cols))
        return _with_nodata(window[rows - r0, cols - c0], info.nodata)
    # Step 2: the four centres round each point, and bilinear weights.
    left = np.minimum(np.floor(col).astype(int), max(info.width - 2, 0))
    top = np.minimum(np.floor(row).astype(int), max(info.height - 2, 0))
    right, bottom = np.minimum(left + 1, info.width - 1), np.minimum(top + 1, info.height - 1)
    window, r0, c0 = _window(cog, (top, bottom), (left, right))
    corners = [
        _with_nodata(window[r - r0, c - c0], info.nodata)
        for r, c in ((top, left), (top, right), (bottom, left), (bottom, right))
    ]
    fx, fy = col - left, row - top
    upper = corners[0] * (1 - fx) + corners[1] * fx
    lower = corners[2] * (1 - fx) + corners[3] * fx
    return np.asarray(upper * (1 - fy) + lower * fy)


def _window(
    cog: Cog, rows: tuple[np.ndarray, np.ndarray], cols: tuple[np.ndarray, np.ndarray]
) -> tuple[np.ndarray, int, int]:
    """The smallest window holding every pixel between `rows` (low, high) and `cols`.

    Returns the window with its top row and left column.
    """
    r0, c0 = int(rows[0].min()), int(cols[0].min())
    window = cog.window((r0, int(rows[1].max()) + 1), (c0, int(cols[1].max()) + 1))
    return window, r0, c0


def _with_nodata(values: np.ndarray, nodata: float | None) -> np.ndarray:
    """`values` as float64 with the file's "no data" value turned into NaN."""
    out = values.astype(np.float64)
    if nodata is not None:
        out[np.isnan(out) if np.isnan(nodata) else values == nodata] = np.nan
    return out


def fill_gaps(values: np.ndarray, fallback: float) -> tuple[np.ndarray, int]:
    """`values` with each NaN replaced, and how many there were.

    Gaps are filled from the edges inwards with the mean of their filled 4-neighbours,
    for up to FILL_ROUNDS rounds; anything left takes `fallback`.
    """
    out = values.astype(np.float64).copy()
    gaps = int(np.isnan(out).sum())
    for _ in range(FILL_ROUNDS):
        hole = np.isnan(out)
        if not hole.any() or hole.all():
            break
        padded = np.pad(out, 1, constant_values=np.nan)
        around = np.stack(
            [padded[:-2, 1:-1], padded[2:, 1:-1], padded[1:-1, :-2], padded[1:-1, 2:]]
        )
        known = ~np.isnan(around)
        total, count = np.where(known, around, 0.0).sum(axis=0), known.sum(axis=0)
        fillable = hole & (count > 0)
        out[fillable] = total[fillable] / count[fillable]
    out[np.isnan(out)] = fallback
    return out, gaps
