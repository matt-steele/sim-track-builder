"""The terrain heightfield and its maps, sampled from the finished ground (STBG-FR-11).

The grid covers every drivable surface the package has (the collision meshes), at
`TERRAIN_CELL_M` unless that needs too many samples. Sample `(c, r)` sits at world
`x = origin[0] + c * cell`, `z = origin[1] + r * cell`. Heights are the highest surface
under the sample; samples with no surface take their neighbours' heights. The material map
names the class of the surface found there, colours are the class's tint, and the same grid
carries the grass maps.
"""

from __future__ import annotations

from collections.abc import Sequence
from dataclasses import dataclass
from typing import Any

import numpy as np

from stb_plus.scatter import MapGrid
from stb_plus.stbg.constants import (
    CLASS_TINT,
    DEFAULT_TINT,
    SURFACE_CLASSES,
    TERRAIN_CELL_M,
    TERRAIN_COLOR_FILE,
    TERRAIN_FILL_PASSES,
    TERRAIN_HEIGHT_FILE,
    TERRAIN_MATERIAL_FILE,
    TERRAIN_MAX_CELLS,
    TERRAIN_MAX_CLASSES,
)
from stb_plus.stbg.exr import exr_bytes
from stb_plus.stbg.ground import Geometry, LayeredProbe, stacked
from stb_plus.stbg.ground_look import GroundLook, shade
from stb_plus.visual import encode_png

FULL = 255
"""Largest 8-bit sample."""


@dataclass(frozen=True)
class TerrainParts:
    """What the terrain adds to a handoff: the manifest block, its files and the grid."""

    entry: dict[str, Any]
    files: dict[str, bytes]
    grid: MapGrid


def grid_over(triangles: Sequence[np.ndarray]) -> MapGrid | None:
    """The sample grid over the plan extent of `triangles` (each (n, 3, 3)); None for none.

    The cell is `TERRAIN_CELL_M` unless that needs more than `TERRAIN_MAX_CELLS` samples;
    then it grows. The grid starts at the extent's low corner and reaches past its high one.
    """
    points = [tris[:, :, [0, 2]].reshape(-1, 2) for tris in triangles if len(tris)]
    if not points:
        return None
    flat = np.concatenate(points)
    low, high = flat.min(axis=0), flat.max(axis=0)
    span = np.maximum(high - low, TERRAIN_CELL_M)
    cell = max(TERRAIN_CELL_M, float(np.sqrt(span[0] * span[1] / TERRAIN_MAX_CELLS)))
    columns, rows = (int(np.ceil(extent / cell)) + 1 for extent in span)
    return MapGrid((float(low[0]), float(low[1])), cell, columns, rows)


def fill_gaps(heights: np.ndarray) -> np.ndarray:
    """`heights` (rows, columns) with NaN samples grown in from their neighbours.

    Each pass gives a missing sample the mean of its covered four neighbours; after
    `TERRAIN_FILL_PASSES` passes any sample still missing takes the lowest height found.
    A grid with no height at all becomes zeros.
    """
    out = heights.copy()
    for _ in range(TERRAIN_FILL_PASSES):
        missing = np.isnan(out)
        if not missing.any():
            return out
        padded = np.pad(out, 1, constant_values=np.nan)
        near = np.stack([padded[:-2, 1:-1], padded[2:, 1:-1], padded[1:-1, :-2], padded[1:-1, 2:]])
        covered = (~np.isnan(near)).sum(axis=0)
        mean = np.nansum(near, axis=0) / np.maximum(covered, 1)
        grow = missing & (covered > 0)
        out[grow] = mean[grow]
    floor = np.nanmin(out) if not np.isnan(out).all() else 0.0
    return np.where(np.isnan(out), floor, out)


def surface_classes(order: Sequence[str]) -> list[str]:
    """The material class of each surface id of `order` (the AC key's class, else generic)."""
    return [SURFACE_CLASSES.get(name.upper(), "generic") for name in order]


def class_slots(classes: Sequence[str]) -> list[str]:
    """The distinct classes in first-seen order, at most `TERRAIN_MAX_CLASSES`.

    Raises ValueError when there are more.
    """
    slots = list(dict.fromkeys(classes))
    if len(slots) > TERRAIN_MAX_CLASSES:
        raise ValueError(f"{len(slots)} terrain classes is over the {TERRAIN_MAX_CLASSES} limit")
    return slots


def material_map(base: np.ndarray) -> np.ndarray:
    """The RGBA8 material map of `base` slots (rows, columns): base in R, no overlay, full alpha.

    Overlay slot and blend weight (G and B) are zero: each sample is one class, not a mix.
    """
    rows, columns = base.shape
    out = np.zeros((rows, columns, 4), dtype=np.uint8)
    out[:, :, 0] = base
    out[:, :, 3] = FULL
    return out


def colour_map(
    base: np.ndarray,
    slots: Sequence[str],
    look: GroundLook | None = None,
    cell_m: float = TERRAIN_CELL_M,
) -> np.ndarray:
    """The RGB8 colour map: each sample takes its class's tint.

    A `look` with variation patches the grass samples (broad patches and a mottle); none
    leaves the flat tints.
    """
    table = np.array([CLASS_TINT.get(name, DEFAULT_TINT) for name in slots], dtype=np.uint8)
    flat = np.asarray(table[base])
    if look is None or "grass" not in slots:
        return flat
    return shade(flat, base == slots.index("grass"), cell_m, look)


def terrain_parts(
    geometry: Geometry, order: Sequence[str], look: GroundLook | None = None
) -> TerrainParts | None:
    """The terrain of the collected ground, or None when there is no ground.

    `order` is the manifest's surface ids, which number the geometry's groups. Raises
    ValueError for more classes than a terrain may name.
    """
    # Step 1: the grid, and the highest surface and its class at every sample.
    groups = stacked(geometry.ground, order)
    grid = grid_over(groups)
    if grid is None:
        return None
    centres = grid.centres()
    height, which = LayeredProbe(groups).probe(centres[:, 0], centres[:, 1])
    # Step 2: classes by slot; samples with no surface take the first slot until grown over.
    slots = class_slots(
        surface_classes([n for n, tris in zip(order, groups, strict=True) if len(tris)])
    )
    used = [i for i, tris in enumerate(groups) if len(tris)]
    slot_of = np.zeros(len(order), dtype=np.uint8)
    classes = surface_classes(order)
    for index in used:
        slot_of[index] = slots.index(classes[index])
    shape = (grid.rows, grid.columns)
    base = slot_of[np.maximum(which, 0)].reshape(shape)
    heights = fill_gaps(height.reshape(shape)).astype(np.float32)
    # Step 3: files and the manifest block.
    files = {
        TERRAIN_HEIGHT_FILE: exr_bytes(heights),
        TERRAIN_MATERIAL_FILE: encode_png(material_map(base)),
        TERRAIN_COLOR_FILE: encode_png(colour_map(base, slots, look, grid.cell_m)),
    }
    entry = {
        "origin": [grid.origin[0], grid.origin[1]],
        "cell_size_m": grid.cell_m,
        "size": [grid.columns, grid.rows],
        "height": TERRAIN_HEIGHT_FILE,
        "materials": slots,
        "material_map": TERRAIN_MATERIAL_FILE,
        "color_map": TERRAIN_COLOR_FILE,
        "hole_map": None,
    }
    return TerrainParts(entry, files, grid)
