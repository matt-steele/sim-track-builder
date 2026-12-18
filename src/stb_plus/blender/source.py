"""The import step: every document input in the STB source collection, with its ids.

Curves are Blender curves objects (poly type) with their per-point values as named
point attributes, ready for Geometry Nodes; markers are empties (arrows, boxes for
structures, spheres for terrain points); the heightmap is a packed float image and the
aerial photo a referenced, never packed, image. Each object keeps its document item as
JSON in `stb_record`, with `stb_id` and `stb_kind`; whole objects such as `sky` and
`terrain.relief` are JSON scene properties `stb_<field>`. The collection is visible in
the viewport and left out of renders and bakes.
"""

from __future__ import annotations

import json
from collections.abc import Mapping
from typing import Any

import bpy
import numpy as np
from mathutils import Vector

from stb_plus.blender.objects import collection
from stb_plus.source import SourceCurve, SourceImage, SourceMarker, SourceScene

SOURCE = "STB source"
"""The collection the import fills (Blender-first plan, scene layout)."""
DISPLAY = {"structure": "CUBE", "terrain point": "SPHERE"}
"""Empty display type by marker kind; others are arrows."""


def _tag(block: Any, kind: str, record: Mapping[str, Any]) -> None:
    """Writes the kind, the id (when the item has one) and the item's JSON on `block`."""
    block["stb_kind"] = kind
    if "id" in record:
        block["stb_id"] = str(record["id"])
    block["stb_record"] = json.dumps(record, sort_keys=True)


def _attribute(curves: Any, name: str, values: np.ndarray) -> None:
    """Adds `values` (n,) or (n, 3) as a point attribute: int, float or vector."""
    if values.ndim == 2:
        layer = curves.attributes.new(name, "FLOAT_VECTOR", "POINT")
        layer.data.foreach_set("vector", values.astype(np.float32).ravel())
        return
    integer = np.issubdtype(values.dtype, np.integer)
    layer = curves.attributes.new(name, "INT" if integer else "FLOAT", "POINT")
    layer.data.foreach_set("value", values.astype(np.int32 if integer else np.float32))


def add_curve(item: SourceCurve, target: bpy.types.Collection) -> bpy.types.Object:
    """A poly curves object for `item`, its attributes and record, linked to `target`."""
    curves = bpy.data.hair_curves.new(item.name)
    # why: a curve needs at least one point; an empty range keeps its record only.
    if len(item.points):
        curves.add_curves([len(item.points)])
        curves.attributes["position"].data.foreach_set(
            "vector", item.points.astype(np.float32).ravel()
        )
        # why: a hand-made `curve_type` attribute crashes Blender 5.2 on save.
        curves.set_types(type="POLY")
        curves.attributes.new("cyclic", "BOOLEAN", "CURVE").data.foreach_set("value", [item.cyclic])
        for name, values in item.attributes.items():
            _attribute(curves, name, np.asarray(values))
    obj = bpy.data.objects.new(item.name, curves)
    _tag(obj, item.kind, item.record)
    target.objects.link(obj)
    return obj


def add_marker(item: SourceMarker, target: bpy.types.Collection) -> bpy.types.Object:
    """An empty at the marker, facing its forward, sized as its box or sphere."""
    obj = bpy.data.objects.new(item.name, None)
    obj.empty_display_type = DISPLAY.get(item.kind, "SINGLE_ARROW")
    obj.location = Vector(item.location.tolist())
    if item.forward is not None:
        # The arrow (local Y) points forward, local Z stays up.
        obj.rotation_euler = Vector(item.forward.tolist()).to_track_quat("Y", "Z").to_euler()
    if item.size is not None:
        obj.scale = Vector(item.size) / (1.0 if item.kind == "terrain point" else 2.0)
    _tag(obj, item.kind, item.record)
    target.objects.link(obj)
    return obj


def add_image(item: SourceImage) -> bpy.types.Image:
    """The heightmap as a packed one-channel float image, or the photo by reference."""
    if item.values is None:
        image = bpy.data.images.load(str(item.path), check_existing=True)
        image.name = item.name
    else:
        rows, cols = item.values.shape
        image = bpy.data.images.new(item.name, cols, rows, float_buffer=True, is_data=True)
        rgba = np.repeat(item.values.reshape(-1, 1), 4, axis=1)
        rgba[:, 3] = 1.0
        image.pixels.foreach_set(rgba.astype(np.float32).ravel())
        image.pack()
    # why: an image no material uses yet would be dropped on save.
    image.use_fake_user = True
    _tag(image, item.kind, item.record)
    return image


def clear_source() -> bpy.types.Collection:
    """The STB source collection, emptied of an earlier import's objects and images."""
    source = collection(SOURCE)
    for child in list(source.children_recursive):
        bpy.data.batch_remove(list(child.objects))
        bpy.data.collections.remove(child)
    bpy.data.batch_remove(list(source.objects))
    bpy.data.batch_remove([i for i in bpy.data.images if "stb_kind" in i])
    return source


def add_source(scene: SourceScene) -> bpy.types.Collection:
    """Fills STB source with `scene`: a child collection per kind, images, settings."""
    source = clear_source()
    source.hide_render = True
    for item in [*scene.curves, *scene.markers]:
        part = collection(f"{SOURCE}: {item.kind}", source)
        if isinstance(item, SourceCurve):
            add_curve(item, part)
        else:
            add_marker(item, part)
    for image in scene.images:
        add_image(image)
    for name, value in scene.settings.items():
        bpy.context.scene[f"stb_{name}"] = json.dumps(value, sort_keys=True)
    bpy.context.scene["stb_unused_fields"] = list(scene.fields.unused)
    return source
