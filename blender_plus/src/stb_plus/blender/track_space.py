"""Track space in the `.blend`: the racing line's frames as a point object (STBG-FR-6).

The points sit on the finished road in the scene's frame, one per racing line sample,
in order. Each carries its distance along the line (`s`), its `forward` and `up`
unit vectors (scene frame) and whether the road was under it (`on_road`). The other
half of track space, the road chunks' track-space UV layer, is added where the chunks
are made (`stb_plus.blender.pipeline.populate`).
"""

from __future__ import annotations

import bpy
import numpy as np

from stb_plus.blender.objects import collection
from stb_plus.build import BuildPlan, LineFrames, from_blender, to_blender

COLLECTION = "STB track space"
"""Collection holding the racing line frames."""
FRAMES_OBJECT = "stb_racing_frames"
"""Name of the point object holding the frames."""
ATTRIBUTES = {"s": "FLOAT", "forward": "FLOAT_VECTOR", "up": "FLOAT_VECTOR", "on_road": "BOOLEAN"}
"""Point attributes of the frames object, and their Blender types."""
VALUE_FIELDS = {"FLOAT": "value", "FLOAT_VECTOR": "vector", "BOOLEAN": "value"}
"""The data field Blender stores each attribute type in."""


def add_frames(plan: BuildPlan) -> bpy.types.Object | None:
    """The frames object for the plan's racing line frames (None when it has none)."""
    frames = plan.frames
    if frames is None:
        return None
    # Step 1: a vertex-only mesh with a vertex per sample.
    mesh = bpy.data.meshes.new(FRAMES_OBJECT)
    count = len(frames.s)
    mesh.vertices.add(count)
    mesh.vertices.foreach_set("co", to_blender(frames.position).astype(np.float32).ravel())
    # Step 2: the per-sample attributes.
    values = {
        "s": frames.s,
        "forward": to_blender(frames.forward),
        "up": to_blender(frames.up),
        "on_road": frames.on_road,
    }
    for name, kind in ATTRIBUTES.items():
        attribute = mesh.attributes.new(name=name, type=kind, domain="POINT")
        dtype = np.bool_ if kind == "BOOLEAN" else np.float32
        attribute.data.foreach_set(VALUE_FIELDS[kind], np.asarray(values[name], dtype).ravel())
    mesh.update()
    # Step 3: the object, tagged with where the line came from.
    obj = bpy.data.objects.new(FRAMES_OBJECT, mesh)
    obj["stb_role"] = "racing_frames"
    obj["stb_source"] = frames.source
    obj["stb_closed"] = frames.closed
    collection(COLLECTION).objects.link(obj)
    return obj


def read_frames(obj: bpy.types.Object) -> LineFrames:
    """The frames an object holds, back in the kn5 frame (the inverse of `add_frames`)."""
    mesh = obj.data
    count = len(mesh.vertices)
    position = np.empty(count * 3, dtype=np.float32)
    mesh.vertices.foreach_get("co", position)
    read = {}
    for name, kind in ATTRIBUTES.items():
        width = 3 if kind == "FLOAT_VECTOR" else 1
        dtype = np.bool_ if kind == "BOOLEAN" else np.float32
        array = np.empty(count * width, dtype=dtype)
        mesh.attributes[name].data.foreach_get(VALUE_FIELDS[kind], array)
        read[name] = array.reshape(count, width) if width == 3 else array
    return LineFrames(
        read["s"].astype(np.float64),
        from_blender(position.reshape(-1, 3).astype(np.float64)),
        from_blender(read["forward"].astype(np.float64)),
        from_blender(read["up"].astype(np.float64)),
        read["on_road"],
        str(obj["stb_source"]),
        bool(obj["stb_closed"]),
    )


def missing(plan: BuildPlan) -> list[str]:
    """Problems in the reopened file: the frames object absent or not the plan's length."""
    if plan.frames is None:
        return []
    obj = bpy.data.objects.get(FRAMES_OBJECT)
    if obj is None:
        return [f"{FRAMES_OBJECT} is missing"]
    if len(obj.data.vertices) != len(plan.frames.s):
        return [f"{FRAMES_OBJECT} has {len(obj.data.vertices)} points, not {len(plan.frames.s)}"]
    return []
