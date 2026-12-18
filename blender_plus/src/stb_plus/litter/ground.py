"""The bare ground a layer's pieces lie on: the scan's own relief, with drying cracks.

The relief is a periodic height grid over one tile: the scan's height map repeated
`scan_repeat` times across it, scaled to `relief_m`, with cracks cut where tileable
cells meet. Its mesh reaches a little past the tile on every side (wrapping), so the
bake's occlusion sees the same cover at an edge as in the middle.
"""

from __future__ import annotations

from dataclasses import dataclass

import numpy as np

from stb_plus.litter.recipe import Cracks, LitterRecipe

GRID_SHARE = 2
"""Texels of the bake per corner of the ground grid along each side."""
MARGIN_SHARE = 0.06
"""How far the ground mesh reaches past the tile on each side, as a share of the tile."""
CRACK_ROWS = 32
"""Rows of the crack field worked at once, so a fine grid of many cells stays small."""
CRACK_SEED_OFFSET = 7919
"""Added to the recipe's seed for the crack cells, so they do not follow the pieces."""


@dataclass(frozen=True)
class Relief:
    """A periodic height grid over one tile: `heights` (n, n) metres, row = y, col = x."""

    heights: np.ndarray
    tile_m: float


def resampled(scan: np.ndarray, side: int, repeat: int) -> np.ndarray:
    """Grey `scan` (rows, cols), 0..1, repeated `repeat` times on a periodic `side` grid."""
    rows, cols = scan.shape
    at = (np.arange(side) + 0.5) / side * repeat
    y, x = (at * rows) % rows, (at * cols) % cols
    return np.asarray(scan[np.floor(y).astype(int)[:, None], np.floor(x).astype(int)[None, :]])


def crack_depth(side: int, cracks: Cracks, tile_m: float, seed: int) -> np.ndarray:
    """Depth (side, side) metres of tileable drying cracks where Voronoi cells meet."""
    if cracks.cells <= 0 or cracks.depth_m <= 0.0 or cracks.width_m <= 0.0:
        return np.zeros((side, side))
    # Step 1: each texel's distance to its nearest and second-nearest cell point, wrapped.
    points = np.random.default_rng(seed + CRACK_SEED_OFFSET).random((cracks.cells, 2))
    at = (np.arange(side) + 0.5) / side
    dx = (at[None, :, None] - points[None, None, :, 0] + 0.5) % 1.0 - 0.5
    gap = np.empty((side, side))
    for start in range(0, side, CRACK_ROWS):
        rows = at[start : start + CRACK_ROWS]
        dy = (rows[:, None, None] - points[None, None, :, 1] + 0.5) % 1.0 - 0.5
        near = np.partition(np.hypot(dx, dy), 1, axis=2)[:, :, :2] * tile_m
        gap[start : start + len(rows)] = np.abs(near[:, :, 1] - near[:, :, 0])
    # Step 2: a V-shaped cut where the two are about equal (on a cell's edge).
    return np.asarray(cracks.depth_m * np.clip(1.0 - gap / cracks.width_m, 0.0, None))


def ground_relief(scan: np.ndarray, recipe: LitterRecipe) -> Relief:
    """The relief of `recipe`'s ground from grey `scan` (0..1), cracks cut in."""
    side = max(recipe.side_px // GRID_SHARE, 2)
    grid = resampled(scan, side, recipe.scan_repeat)
    heights = (grid - grid.mean()) * recipe.relief_m
    heights = heights - crack_depth(side, recipe.cracks, recipe.tile_m, recipe.seed)
    return Relief(np.asarray(heights), recipe.tile_m)


def sample_heights(relief: Relief, xy: np.ndarray) -> np.ndarray:
    """Heights (n,) at plan points `xy` (n, 2) metres, bilinear, wrapping round the tile."""
    side = relief.heights.shape[0]
    at = np.asarray(xy, dtype=np.float64) / relief.tile_m * side - 0.5
    low = np.floor(at).astype(int)
    frac = at - low
    x0, y0 = low[:, 0] % side, low[:, 1] % side
    x1, y1 = (x0 + 1) % side, (y0 + 1) % side
    h = relief.heights
    top = h[y0, x0] * (1 - frac[:, 0]) + h[y0, x1] * frac[:, 0]
    bottom = h[y1, x0] * (1 - frac[:, 0]) + h[y1, x1] * frac[:, 0]
    return np.asarray(top * (1 - frac[:, 1]) + bottom * frac[:, 1])


def ground_mesh(relief: Relief) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
    """(corners (n, 3), triangles (m, 3), uvs (n, 2)) of the relief, past the tile's edges.

    UVs are the corner's plan position over the tile (outside 0..1 past the edges), so a
    texture that wraps once per tile lines up with the pieces.
    """
    # Step 1: a regular grid from -margin to tile + margin.
    side = relief.heights.shape[0]
    spacing = relief.tile_m / side
    extra = int(np.ceil(MARGIN_SHARE * side))
    at = (np.arange(-extra, side + extra + 1)) * spacing
    x, y = np.meshgrid(at, at)
    z = sample_heights(relief, np.stack([x.ravel(), y.ravel()], 1))
    corners = np.stack([x.ravel(), y.ravel(), z], 1)
    # Step 2: two triangles per cell, wound anticlockwise seen from above.
    count = at.size
    row, col = np.meshgrid(np.arange(count - 1), np.arange(count - 1), indexing="ij")
    a = (row * count + col).ravel()
    b, c, d = a + 1, a + count, a + count + 1
    faces = np.concatenate([np.stack([a, b, d], 1), np.stack([a, d, c], 1)])
    return corners, faces, corners[:, :2] / relief.tile_m
