"""The terrain's inputs as the Blender scene holds them, back as `TerrainSources`.

Once the editor's packet is imported, the scene is the ground truth: the terrain is
built from the heightmap image, the `stb_terrain` setting, the terrain point empties
and the terrain curve objects of the STB source collection, not from the document
again. This module is the half of that without Blender: the scene's records in, the
sources out (`stb_plus.blender.terrain_inputs` reads the records).

Each object carries the document item it came from. While the object still sits where
that item says (within `MOVED_M`; Blender stores positions as 32-bit floats), the
item's own numbers are used, so an untouched scene builds exactly what the document
builds. Once a person moves, resizes or adds an object, the object's own position
and size count.
"""

from __future__ import annotations

from collections.abc import Mapping, Sequence
from dataclasses import dataclass, field
from typing import Any

import numpy as np

from stb_plus.terrain.build import TerrainSources
from stb_plus.terrain.field import GridField, checked_heights, grid_placement
from stb_plus.terrain.shape import terrain_shape

MOVED_M = 0.01
"""An object further than this from its document item has been edited, metres."""
POINT_KEYS = ("x", "heightM", "z")
"""A terrain point's (and a curve point's) keys in kn5 x, y, z order."""


@dataclass(frozen=True)
class SceneTerrain:
    """What the scene holds of the terrain's inputs, as document-shaped records.

    Attributes:
        setting: the `stb_terrain` scene setting (the document's `terrain` without its
            points, curves and heightmap), or None.
        points: one `terrain.points` item per terrain point object (`moved_point`).
        curves: one `terrain.curves` item per terrain curve object (`moved_curve`).
        heightmap: (the document's `terrain.heightmap` item, (rows, cols) heights with
            row 0 the southernmost) of the heightmap image, or None without one.

    """

    setting: Mapping[str, Any] | None = None
    points: Sequence[Mapping[str, Any]] = ()
    curves: Sequence[Mapping[str, Any]] = ()
    heightmap: tuple[Mapping[str, Any], np.ndarray] | None = field(default=None, repr=False)


def _same(was: Sequence[Any], now: np.ndarray) -> bool:
    """Whether the item's numbers `was` are all there and within `MOVED_M` of `now`."""
    if any(not isinstance(value, int | float) for value in was):
        return False
    return bool(np.allclose(np.asarray(was, dtype=np.float64), now, rtol=0.0, atol=MOVED_M))


def moved_point(record: Mapping[str, Any], at: np.ndarray, radius_m: float) -> dict[str, Any]:
    """The terrain point item for an object at kn5 point `at` with radius `radius_m`.

    `record` itself while the object matches it; else `record` with the object's
    position and radius (an object without a record gives a whole new item).
    """
    now = np.array([*np.asarray(at, dtype=np.float64), radius_m])
    if _same([*(record.get(key) for key in POINT_KEYS), record.get("radiusM")], now):
        return dict(record)
    moved = dict(zip(POINT_KEYS, now[:3].tolist(), strict=True))
    return {**record, **moved, "radiusM": float(radius_m)}


def moved_curve(record: Mapping[str, Any], points: np.ndarray) -> dict[str, Any]:
    """The terrain curve item for an object whose points are kn5 `points` (n, 3).

    `record` itself while every point matches it (or the object has no points); else
    `record` with the object's points.
    """
    was = [[point.get(key) for key in POINT_KEYS] for point in record.get("points", [])]
    now = np.asarray(points, dtype=np.float64).reshape(-1, 3)
    unchanged = len(was) == len(now) and all(_same(a, b) for a, b in zip(was, now, strict=True))
    if unchanged or len(now) == 0:
        return dict(record)
    moved = [dict(zip(POINT_KEYS, point, strict=True)) for point in now.tolist()]
    return {**record, "points": moved}


def scene_heights(record: Mapping[str, Any], values: np.ndarray) -> GridField:
    """The heightmap image's heights as a field, checked as the document's are.

    The image's own size counts (a person may resample it in Blender). Raises
    FieldError like `heightmap_field` for a placement or heights that give no usable
    grid, so the Blender build and `stb-plus export` refuse the same heightmaps.
    """
    origin, spacing = grid_placement(record)
    return GridField(origin, spacing, checked_heights(values, "image"))


def scene_sources(scene: SceneTerrain) -> TerrainSources:
    """The terrain's sources from the scene's records (no artefact, no verges).

    Raises FieldError for a heightmap image that gives no usable grid (`scene_heights`).
    """
    terrain = {**(scene.setting or {}), "points": list(scene.points), "curves": list(scene.curves)}
    heights = scene_heights(*scene.heightmap) if scene.heightmap is not None else None
    return TerrainSources(heights, shape=terrain_shape(terrain))
