"""The terrain's inputs read back from the STB source collection (the scene is the truth).

The import step puts the editor's heightmap, terrain setting, terrain points and
terrain curves in the scene (`source`); the terrain is then built from what the scene
holds, so a point a person moves, resizes, duplicates or deletes in Blender changes
the next build. Thin on purpose: this reads positions and records, and
`stb_plus.terrain.scene` turns them into the terrain's sources.
"""

from __future__ import annotations

import json
from typing import Any

import bpy
import numpy as np

from stb_plus.blender.source import SOURCE
from stb_plus.build import from_blender
from stb_plus.terrain import SceneTerrain, moved_curve, moved_point

SETTING = "stb_terrain"
"""Scene setting holding the document's `terrain` object (without its bulky parts)."""
POINT_KIND, CURVE_KIND, HEIGHTMAP_KIND = "terrain point", "terrain curve", "heightmap"
"""`stb_kind` of the terrain's point empties, curve objects and heightmap image."""


def _record(block: Any) -> dict[str, Any]:
    """The document item kept on `block`; empty for one a person made by hand."""
    return dict(json.loads(block.get("stb_record", "{}")))


def _of_kind(kind: str) -> list[bpy.types.Object]:
    """The STB source collection's objects of `kind`, in the collection's order."""
    source = bpy.data.collections.get(SOURCE)
    objects = source.all_objects if source is not None else []
    return [obj for obj in objects if obj.get("stb_kind") == kind]


def point_record(obj: bpy.types.Object) -> dict[str, Any]:
    """A terrain point empty as its document item, at the empty's place and size.

    Like `curve_record`, it reads the object's world matrix, which `read_terrain`
    brings up to date first.
    """
    at = from_blender(np.array(obj.matrix_world.translation))
    return moved_point(_record(obj), at, float(max(obj.matrix_world.to_scale())))


def curve_record(obj: bpy.types.Object) -> dict[str, Any]:
    """A terrain curve object as its document item, at its points' places in the world."""
    local = np.empty(len(obj.data.points) * 3, dtype=np.float32)
    obj.data.attributes["position"].data.foreach_get("vector", local)
    world = np.array(obj.matrix_world, dtype=np.float64)
    points = local.reshape(-1, 3).astype(np.float64) @ world[:3, :3].T + world[:3, 3]
    return moved_curve(_record(obj), from_blender(points))


def heightmap_record() -> tuple[dict[str, Any], np.ndarray] | None:
    """(the heightmap's document item, its (rows, cols) heights), or None without one."""
    image = next((i for i in bpy.data.images if i.get("stb_kind") == HEIGHTMAP_KIND), None)
    if image is None:
        return None
    cols, rows = image.size
    pixels = np.empty(cols * rows * image.channels, dtype=np.float32)
    image.pixels.foreach_get(pixels)
    return _record(image), pixels.reshape(rows, cols, image.channels)[:, :, 0].astype(np.float64)


def read_terrain() -> SceneTerrain:
    """Everything the scene holds for the terrain, as document-shaped records."""
    # why: an object made this moment has no world matrix until the layer is updated.
    bpy.context.view_layer.update()
    scene = bpy.context.scene
    setting = json.loads(scene[SETTING]) if SETTING in scene else None
    return SceneTerrain(
        setting,
        [point_record(obj) for obj in _of_kind(POINT_KIND)],
        [curve_record(obj) for obj in _of_kind(CURVE_KIND)],
        heightmap_record(),
    )
