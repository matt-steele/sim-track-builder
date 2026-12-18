"""The wear's racing line read back from the STB source collection (the scene is the truth).

The import step puts the editor's `racingLine` in the scene as a curve whose points
carry its speed and g as attributes (`source`). The road's wear is planned from what
the scene holds (FR-35), so a racing line a person moves, reshapes or deletes in
Blender changes where the next build lays its rubber; with no curve, the wear falls
back to the AI line, then to the road's curvature. Thin on purpose: this reads the
curve, and `stb_plus.source.racing_record` turns it back into the document's item.
"""

from __future__ import annotations

import json
from typing import Any

import bpy
import numpy as np

from stb_plus.blender.source import SOURCE
from stb_plus.build import from_blender
from stb_plus.source import RACING_LOADS, racing_record

RACING_KIND = "racing line"
"""`stb_kind` of the racing line's curve object."""


def racing_object() -> bpy.types.Object | None:
    """The STB source collection's racing line curve, or None without one."""
    source = bpy.data.collections.get(SOURCE)
    objects = source.all_objects if source is not None else []
    return next((obj for obj in objects if obj.get("stb_kind") == RACING_KIND), None)


def read_racing_line() -> dict[str, Any] | None:
    """The document's `racingLine` as the scene holds it, or None when the scene has none.

    A curve missing any of its speed and g attributes counts as none (the report then
    names the AI line or the curvature as what drove the rubber).

    Positions are the curve's points in the world (its object may have been moved);
    speed and g are its point attributes.
    """
    obj = racing_object()
    if obj is None or not len(obj.data.points):
        return None
    # why: a curve without its speed and g has no loads; the wear falls back to the AI line.
    if any(name not in obj.data.attributes for name in RACING_LOADS.values()):
        return None
    # why: an object made this moment has no world matrix until the layer is updated.
    bpy.context.view_layer.update()
    count = len(obj.data.points)
    local = np.empty(count * 3, dtype=np.float32)
    obj.data.attributes["position"].data.foreach_get("vector", local)
    world = np.array(obj.matrix_world, dtype=np.float64)
    points = local.reshape(-1, 3).astype(np.float64) @ world[:3, :3].T + world[:3, 3]
    attributes = {}
    for name in RACING_LOADS.values():
        values = np.empty(count, dtype=np.float32)
        obj.data.attributes[name].data.foreach_get("value", values)
        attributes[name] = values.astype(np.float64)
    record = json.loads(obj.get("stb_record", "{}"))
    return racing_record(record, from_blender(points), attributes)
