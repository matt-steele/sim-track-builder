"""The road atlas: one texture space holding every road chunk, at one scale both ways.

A kn5 v6 vertex has a single UV set (KN5-GAPS item 5), so the road's UVs must serve
both the baked AO (unique per texel) and the tiling CC0 asphalt. The stock shader
`ksPerPixelMultiMap_NMDetail` samples its detail at `uv * detailUVMultiplier`, a
single number, so the UVs must be isotropic: one metre across the road and one metre
along it are the same UV distance everywhere. Each chunk is laid out as a strip
(across by along, in metres) in a square atlas of side `span_m`; the detail then
repeats every `tile_m` metres with `detailUVMultiplier = span_m / tile_m`.

Strips sit in columns, top to bottom, with a gap between them. Each strip's corner
is placed so the asphalt tile lines up across chunk seams: its across origin is a
whole number of tiles, and its along origin matches the chunk's own distance along
the lap modulo the tile. The scale (metres per texel) is the smallest that fits.
"""

from __future__ import annotations

import math
from dataclasses import dataclass

import numpy as np

from stb_plus.build.kn5_road import continuous_s
from stb_plus.build.road import RoadGrid, chunk_rows

ATLAS_PX = 2048
"""Texels along each side of the AO atlas (5.6 MB as BC3 with mips, as the editor's
own road macro texture)."""
GAP_TILES = 1
"""Tiles of empty texture between strips, so mips and filtering don't bleed across."""
SCALE_STEP = 1.02
"""Each failed fit grows the metres per texel by this factor."""
MAX_FIT_STEPS = 400
"""Fit attempts before giving up (a factor of about 2,750 in scale)."""


@dataclass(frozen=True)
class Strip:
    """One chunk's place in the atlas: its corner and size, in metres."""

    x0: float
    y0: float
    width_m: float
    length_m: float


@dataclass(frozen=True)
class RoadAtlas:
    """The atlas layout and each chunk's UVs (rows * columns, 2) in its vertex order."""

    span_m: float
    tile_m: float
    strips: tuple[Strip, ...]
    uvs: tuple[np.ndarray, ...]

    @property
    def metres_per_texel(self) -> float:
        """Size of one atlas texel on the road."""
        return self.span_m / ATLAS_PX

    @property
    def detail_multiplier(self) -> float:
        """`detailUVMultiplier` that repeats the detail texture every `tile_m` metres."""
        return self.span_m / self.tile_m


def chunk_extents(grid: RoadGrid) -> list[tuple[np.ndarray, np.ndarray, float]]:
    """(across, along, start s) per chunk: metres from the right edge and from its first row."""
    out = []
    for rows in chunk_rows(grid.s, grid.closed):
        positions = grid.positions[rows]
        across = np.linalg.norm(positions - positions[:, :1, :], axis=2)
        s = continuous_s(grid, rows)
        along = np.broadcast_to((s - s[0])[:, None], across.shape)
        out.append((across, along, float(s[0])))
    return out


def layout(sizes: list[tuple[float, float, float]], tile_m: float, span_m: float) -> list[Strip]:
    """Strips for chunks of (width, length, start s) in a square of side `span_m`.

    Returns [] when they don't all fit.
    """
    gap = GAP_TILES * tile_m
    strips: list[Strip] = []
    x0, y, column_width = 0.0, 0.0, 0.0
    for width, length, start in sizes:
        # Step 1: the next free spot whose along origin matches the chunk's s (mod tile).
        y0 = y + (start - y) % tile_m
        if y0 + length > span_m:
            # Step 2: no room left in this column: start the next one.
            x0 += math.ceil((column_width + gap) / tile_m) * tile_m
            y0, column_width = start % tile_m, 0.0
        if x0 + width > span_m or y0 + length > span_m:
            return []
        strips.append(Strip(x0, y0, width, length))
        y, column_width = y0 + length + gap, max(column_width, width)
    return strips


def road_atlas(grid: RoadGrid, tile_m: float) -> RoadAtlas:
    """The atlas for the conformed `grid`, with detail repeating every `tile_m` metres.

    Raises ValueError if no scale within `MAX_FIT_STEPS` fits (it always does for
    sane roads: the scale only grows).
    """
    # Step 1: chunk sizes, and a first scale from the total area.
    extents = chunk_extents(grid)
    sizes = [(float(a.max()), float(b.max()), s) for a, b, s in extents]
    area = sum((w + tile_m) * (length + tile_m) for w, length, _ in sizes)
    longest = max(max(w, length) for w, length, _ in sizes) + tile_m
    span = max(math.sqrt(area), longest)
    # Step 2: grow the scale until every strip fits.
    for _ in range(MAX_FIT_STEPS):
        strips = layout(sizes, tile_m, span)
        if strips:
            break
        span *= SCALE_STEP
    else:
        raise ValueError("the road does not fit the atlas")
    # Step 3: UVs: each vertex's place in its strip, over the atlas span.
    uvs = tuple(
        np.stack([(strip.x0 + across), (strip.y0 + along)], axis=2).reshape(-1, 2) / span
        for strip, (across, along, _) in zip(strips, extents, strict=True)
    )
    return RoadAtlas(span, tile_m, tuple(strips), uvs)
