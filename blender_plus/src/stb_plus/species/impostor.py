"""Bakes an impostor atlas: a plant seen from every cell's direction, headless.

`bake_atlas` renders `spec.cells` views of one species (its near mesh and its diffuse
texture) with `raster.render_view` and lays them in a square. Two pictures come out
of one bake: colour (straight RGBA) and normals (packed world normals), so the
runtime can light the quad. Colour under transparent pixels is spread outward a few
pixels, so bilinear sampling and mip maps do not pull in the black of the background.
"""

from __future__ import annotations

from dataclasses import dataclass

import numpy as np

from stb_plus.scatter import Shape
from stb_plus.species.atlas import AtlasSpec, cell_direction
from stb_plus.species.raster import Camera, render_view

BLEED_PX = 4
"""How far, in pixels, colour is spread past a plant's edge into transparent pixels."""
FRAME_MARGIN = 1.05
"""The frame is the plant's bounding sphere times this, so no leaf touches a cell edge."""


@dataclass(frozen=True)
class Atlas:
    """A baked impostor atlas.

    Attributes:
        colour: (side, side, 4) uint8, straight RGBA.
        normal: (side, side, 4) uint8, packed world normals (alpha as colour).
        radius_m: half the side of the square each cell frames, metres.
        centre: the point the cameras look at (plant space, metres).
        spec: the layout.

    """

    colour: np.ndarray
    normal: np.ndarray
    radius_m: float
    centre: np.ndarray
    spec: AtlasSpec


def bounding_sphere(shape: Shape) -> tuple[np.ndarray, float]:
    """(centre, radius) of a sphere around `shape`, centred on its box so a cell is not wasted."""
    low, high = shape.positions.min(axis=0), shape.positions.max(axis=0)
    centre = (low + high) / 2.0
    radius = float(np.linalg.norm(shape.positions - centre, axis=1).max())
    return centre, radius


def bake_atlas(shape: Shape, texture: np.ndarray, spec: AtlasSpec) -> Atlas:
    """Renders every cell of the atlas for `shape` drawn with `texture` (RGBA uint8)."""
    # Step 1: one frame size for every view, so cells share a scale.
    centre, radius = bounding_sphere(shape)
    radius = max(radius * FRAME_MARGIN, np.finfo(np.float64).eps)
    side = spec.side_px
    colour = np.zeros((side, side, 4), dtype=np.uint8)
    normal = np.zeros((side, side, 4), dtype=np.uint8)
    # Step 2: render each cell and place it.
    for row in range(spec.grid):
        for column in range(spec.grid):
            camera = Camera(cell_direction(spec, column, row), centre, radius, spec.cell_px)
            view = render_view(shape, texture, camera)
            window = (
                slice(row * spec.cell_px, (row + 1) * spec.cell_px),
                slice(column * spec.cell_px, (column + 1) * spec.cell_px),
            )
            colour[window], normal[window] = bleed(view[0]), bleed(view[1])
    return Atlas(colour, normal, radius, centre, spec)


def bleed(picture: np.ndarray, pixels: int = BLEED_PX) -> np.ndarray:
    """`picture` with the colour of drawn pixels spread `pixels` into the transparent ones.

    Alpha is left alone. Each pass fills a transparent pixel from the mean of its
    drawn neighbours, so the colour next to an edge is a plant colour, never black.
    """
    result = picture.copy()
    known = picture[..., 3] > 0
    for _ in range(pixels):
        total = np.zeros((*picture.shape[:2], 3))
        count = np.zeros(picture.shape[:2])
        for dy, dx in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            total += np.roll(result[..., :3] * known[..., None], (dy, dx), axis=(0, 1))
            count += np.roll(known, (dy, dx), axis=(0, 1))
        fill = ~known & (count > 0)
        result[..., :3][fill] = np.round(total[fill] / count[fill][:, None]).astype(np.uint8)
        known = known | fill
    return result
