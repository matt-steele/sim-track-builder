"""The decal atlas: a grid of cells, each a scatter of pieces drawn lit from one side.

A recipe (kept in the pack's manifest, so no look is in code) names each cell's piece
kind, how many to lay, their sizes and colours. Pieces are laid at random inside their
cell (clear of its edge, so mips do not pull in a neighbour), the tallest winning where
they overlap, drawn at `supersample` times the final size and averaged down for soft
edges. Colour is the piece's own, shaded by a fixed light and by the cavity at the
foot of each piece; alpha is the share of a texel a piece covers; the normal map is
read from the height map's slopes (DirectX convention, green towards the image's
bottom, as the build's other maps). Engine-free: the offline chore
`scripts/assets/build_decal_atlas.py` encodes the result.
"""

from __future__ import annotations

from collections.abc import Mapping
from dataclasses import dataclass
from typing import Any

import numpy as np

from stb_plus.decals.pieces import PIECES, Size

FULL = 255
"""Largest 8-bit sample."""
FLAT = np.array([0.0, 0.0, 1.0])
"""A level surface's normal."""


@dataclass(frozen=True)
class Atlas:
    """The finished atlas: RGBA (alpha is coverage) and normal map, both uint8, top row first."""

    colour: np.ndarray
    normal: np.ndarray


def lay_cell(
    spec: Mapping[str, Any], side: int, rng: np.random.Generator
) -> tuple[np.ndarray, np.ndarray]:
    """(height, colour): one cell of `side` pixels with `spec`'s pieces laid in it.

    `height` is (side, side) in pixels, 0 where bare; `colour` (side, side, 3) in 0..1.
    """
    piece = PIECES[spec["piece"]]
    height = np.zeros((side, side))
    colour = np.zeros((side, side, 3))
    palette = np.asarray(spec["colours"], dtype=np.float64) / FULL
    for _ in range(int(spec["count"])):
        size = rng.uniform(*spec["size"]) * side
        width = rng.uniform(*spec["width"]) * side
        shape = piece(rng, Size(size, width, spec["height"] * side))
        n = shape.shape[0]
        top, left = (int(rng.integers(0, max(1, side - n))) for _ in range(2))
        window = (slice(top, top + n), slice(left, left + n))
        wins = shape > height[window]
        height[window] = np.where(wins, shape, height[window])
        colour[window] = np.where(
            wins[..., None], palette[rng.integers(len(palette))], colour[window]
        )
    return height, colour


def lit(height: np.ndarray, colour: np.ndarray, recipe: Mapping[str, Any]) -> np.ndarray:
    """`colour` shaded by the recipe's light on `height`'s slopes, darker at the pieces' feet."""
    d_row, d_col = np.gradient(height)
    normal = np.stack([-d_col, -d_row, np.ones_like(height)], axis=-1)
    normal /= np.linalg.norm(normal, axis=-1, keepdims=True)
    light = np.asarray(recipe["light"], dtype=np.float64)
    shade = np.clip(normal @ (light / np.linalg.norm(light)), 0.0, 1.0) / (
        FLAT @ (light / np.linalg.norm(light))
    )
    foot = np.clip(height / (recipe["cavityHeight"] * height.shape[0]), 0.0, 1.0)
    cavity = 1.0 - recipe["cavity"] * (1.0 - foot)
    ambient = recipe["ambient"]
    return np.asarray(colour * ((ambient + (1.0 - ambient) * shade) * cavity)[..., None])


def averaged(image: np.ndarray, factor: int) -> np.ndarray:
    """`image` shrunk by `factor` along both sides, each result pixel the mean of its block."""
    rows, cols = image.shape[0] // factor, image.shape[1] // factor
    shape = (rows, factor, cols, factor, *image.shape[2:])
    return np.asarray(image.reshape(shape).mean(axis=(1, 3)))


def normal_map(height: np.ndarray, strength: float) -> np.ndarray:
    """uint8 DirectX normals (rows, cols, 3) of `height` (pixels), its slopes times `strength`."""
    d_row, d_col = np.gradient(height * strength)
    normal = np.stack([-d_col, -d_row, np.ones_like(height)], axis=-1)
    normal /= np.linalg.norm(normal, axis=-1, keepdims=True)
    return np.asarray(np.rint((normal * 0.5 + 0.5) * FULL), dtype=np.uint8)


def render_atlas(recipe: Mapping[str, Any], columns: int, rows: int) -> Atlas:
    """The atlas of `recipe` with `columns` x `rows` cells, one per entry of `recipe["cells"]`.

    Raises ValueError when the recipe's cell count is not `columns * rows`.
    """
    cells = recipe["cells"]
    if len(cells) != columns * rows:
        raise ValueError(f"the recipe has {len(cells)} cells for a {columns} x {rows} atlas")
    # Step 1: lay every cell at the supersampled size and light it.
    factor = int(recipe["supersample"])
    side = int(recipe["cellPx"]) * factor
    rng = np.random.default_rng(int(recipe["seed"]))
    heights = np.zeros((rows * side, columns * side))
    colours = np.zeros((rows * side, columns * side, 3))
    for index, spec in enumerate(cells):
        height, colour = lay_cell(spec, side, rng)
        window = (
            slice(index // columns * side, (index // columns + 1) * side),
            slice(index % columns * side, (index % columns + 1) * side),
        )
        heights[window], colours[window] = height, lit(height, colour, recipe)
    # Step 2: down to the final size: alpha is coverage, colour is weighted by it.
    coverage = averaged((heights > 0.0).astype(np.float64), factor)
    weighted = averaged(colours, factor)
    mean = weighted.sum(axis=(0, 1)) / max(coverage.sum(), 1e-9)
    colour = np.where(
        coverage[..., None] > 0.0, weighted / np.maximum(coverage[..., None], 1e-9), mean
    )
    rgba = np.concatenate([np.clip(colour, 0.0, 1.0), coverage[..., None]], axis=-1)
    small = averaged(heights, factor) / factor
    return Atlas(
        np.asarray(np.rint(rgba * FULL), dtype=np.uint8),
        normal_map(small, float(recipe["normalStrength"])),
    )
