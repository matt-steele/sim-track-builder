"""The run-off atlas: each area mesh's plan view as a chart in one square texture space.

The editor maps its area meshes in plan (u along world x, v along world z, 10 m per
unit), so each mesh keeps that mapping here, only moved: a mesh becomes a chart, the
box around it in x-z, placed in a square atlas of side `span_m` metres. The macro
texture then holds a unique texel for every spot of every area, and the detail,
sampled at `uv * span_m / tile_m`, repeats every `tile_m` metres.

Chart corners sit on whole tiles both in the world and in the atlas, so the detail's
phase depends on the world position alone and carries on across neighbouring meshes
of the same surface. Charts go in shelves (tallest first) with a tile of gap between
them, so mips and filtering don't bleed from one into the next.
"""

from __future__ import annotations

import math
from dataclasses import dataclass

import numpy as np

GAP_TILES = 1
"""Tiles of gap between charts and round the atlas's edge."""
SCALE_STEP = 1.02
"""Each failed fit grows the atlas side by this factor."""
MAX_FIT_STEPS = 400
"""Fit attempts before giving up (a factor of about 2,750)."""
TARGET_TEXEL_M = 0.15
"""Wanted macro texel size: enough for tyre marks and patches, far coarser than the detail."""
MIN_PX = 256
"""Smallest macro texture side."""
MAX_PX = 2048
"""Largest macro texture side (5.6 MB as BC3 with mips, as the road's AO atlas)."""


@dataclass(frozen=True)
class Chart:
    """One mesh's box in the world (`x0`, `z0`, size) and its corner in the atlas, in metres."""

    x0: float
    z0: float
    width_m: float
    depth_m: float
    u0_m: float
    v0_m: float


@dataclass(frozen=True)
class ChartAtlas:
    """The layout: atlas side in metres and texels, detail tile, and one chart per mesh."""

    span_m: float
    px: int
    tile_m: float
    charts: tuple[Chart, ...]

    @property
    def metres_per_texel(self) -> float:
        """Size of one macro texel on the ground."""
        return self.span_m / self.px

    @property
    def detail_multiplier(self) -> float:
        """`detailUVMultiplier` that repeats the detail every `tile_m` metres."""
        return self.span_m / self.tile_m

    def uvs(self, index: int, x: np.ndarray, z: np.ndarray) -> np.ndarray:
        """UVs (n, 2) of world points (x, z) of mesh `index` in the atlas."""
        chart = self.charts[index]
        u = (x - chart.x0 + chart.u0_m) / self.span_m
        v = (z - chart.z0 + chart.v0_m) / self.span_m
        return np.stack([u, v], axis=1)


def chart_box(x: np.ndarray, z: np.ndarray, tile_m: float) -> tuple[float, float, float, float]:
    """(x0, z0, width, depth) of the box round points (x, z), its sides on whole tiles."""
    x0 = math.floor(float(x.min()) / tile_m) * tile_m
    z0 = math.floor(float(z.min()) / tile_m) * tile_m
    width = math.ceil(float(x.max()) / tile_m) * tile_m - x0
    depth = math.ceil(float(z.max()) / tile_m) * tile_m - z0
    return x0, z0, max(width, tile_m), max(depth, tile_m)


def shelves(
    boxes: list[tuple[float, float, float, float]], tile_m: float, span_m: float
) -> list[Chart] | None:
    """Charts for `boxes` in a square of side `span_m`, tallest first; None if they don't fit."""
    gap = GAP_TILES * tile_m
    order = sorted(range(len(boxes)), key=lambda i: (-boxes[i][3], i))
    placed: dict[int, Chart] = {}
    u, v, shelf = gap, gap, 0.0
    for index in order:
        x0, z0, width, depth = boxes[index]
        # Step 1: start a new shelf when the chart does not fit on this one.
        if u + width + gap > span_m:
            u, v, shelf = gap, v + shelf + gap, 0.0
        if u + width + gap > span_m or v + depth + gap > span_m:
            return None
        placed[index] = Chart(x0, z0, width, depth, u, v)
        # Step 2: the next chart starts on a whole tile after this one and the gap.
        u += width + gap
        shelf = max(shelf, depth)
    return [placed[i] for i in range(len(boxes))]


def chart_atlas(meshes: list[np.ndarray], tile_m: float) -> ChartAtlas:
    """The atlas for meshes given as world positions (n, 3) each, detail tile `tile_m`.

    Raises ValueError for no meshes, or when no side within `MAX_FIT_STEPS` fits.
    """
    if not meshes:
        raise ValueError("no meshes to lay out")
    # Step 1: boxes, and a first side from their total area.
    boxes = [chart_box(p[:, 0], p[:, 2], tile_m) for p in meshes]
    gap = GAP_TILES * tile_m
    area = sum((w + gap) * (d + gap) for _, _, w, d in boxes)
    longest = max(max(w, d) for _, _, w, d in boxes) + 2 * gap
    span = max(math.sqrt(area) + gap, longest)
    # Step 2: grow the side until every chart fits, then pick the texture size.
    for _ in range(MAX_FIT_STEPS):
        charts = shelves(boxes, tile_m, span)
        if charts is not None:
            return ChartAtlas(span, texture_px(span), tile_m, tuple(charts))
        span *= SCALE_STEP
    raise ValueError("the areas do not fit the atlas")


def texture_px(span_m: float) -> int:
    """The macro texture side for an atlas of `span_m`: a power of two near the target texel."""
    wanted = span_m / TARGET_TEXEL_M
    px = 1 << max(0, math.ceil(math.log2(max(wanted, 1.0))))
    return min(max(px, MIN_PX), MAX_PX)
