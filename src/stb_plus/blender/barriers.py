"""The shipped barriers in the `.blend`: one object per wall part, its mesh made by a node group.

Each part object holds its wall's frame (`stb_plus.build.WallFrame`: one vertex per
station on the face line, the frame's vectors and heights as point attributes) and a
nodes modifier running the swept group (a concrete wall, armco rail or fence panel) or
the placed group (posts, tyre stacks) on it. The kn5 barriers are what the groups build:
`read_barrier` reads the evaluated mesh back (kn5 frame) for
`stb_plus.build.with_barriers`, so a barrier changed in the `.blend` (its frame or the
group's inputs) is the barrier that ships.
"""

from __future__ import annotations

from typing import Any

import bpy
import numpy as np

from stb_plus.blender.barrier_placed import DISTANCE, placed_group
from stb_plus.blender.barrier_swept import SWEPT_GROUP, UV_POINTS, swept_group
from stb_plus.blender.edges import BARRIER_PREFIX, COLLECTION, barrier_name, material_for
from stb_plus.blender.node_math import set_inputs
from stb_plus.blender.objects import UV_LAYER, collection
from stb_plus.build import (
    SECTIONS,
    BarrierFrame,
    EdgeLook,
    PlacedRead,
    SweptPart,
    SweptRead,
    edge_tile_m,
    from_blender,
    part_values,
    to_blender,
)

FRAME_ATTRIBUTES = {
    "stb_out": "FLOAT_VECTOR",
    "stb_forward": "FLOAT_VECTOR",
    "stb_top": "FLOAT",
    "stb_bottom": "FLOAT",
    "stb_s": "FLOAT",
    "stb_reach": "FLOAT",
}
"""Point attributes of a frame object (Blender space): level outward and forward unit
vectors, top and foot heights, distance along and how far a section may reach outward."""


def add_barriers(frames: tuple[BarrierFrame, ...], look: EdgeLook) -> list[bpy.types.Object]:
    """An object for every part of every one of `frames`, drawn with `look`'s materials."""
    objects = []
    for planned in frames:
        for part in planned.parts:
            obj = frame_object(barrier_name(planned.element, part.part), planned)
            obj["stb_element"], obj["stb_part"] = planned.element, part.part
            obj["stb_material"] = part.material
            obj.data.materials.append(material_for(part.material, look))
            modifier = obj.modifiers.new(part.material, "NODES")
            modifier.node_group = swept_group() if isinstance(part, SweptPart) else placed_group()
            tile = edge_tile_m(look, part.material)
            set_inputs(modifier, part_values(part, planned.frame.side, tile))
            objects.append(obj)
    return objects


def frame_object(name: str, planned: BarrierFrame) -> bpy.types.Object:
    """An object in the edges collection whose mesh is `planned`'s frame (Blender space)."""
    frame = planned.frame
    mesh = bpy.data.meshes.new(name)
    points = np.asarray(to_blender(frame.face), dtype=np.float32)
    mesh.vertices.add(len(points))
    mesh.vertices.foreach_set("co", points.ravel())
    values = {
        "stb_out": to_blender(frame.out),
        "stb_forward": to_blender(frame.forward),
        "stb_top": frame.top,
        "stb_bottom": frame.bottom,
        "stb_s": frame.s,
        "stb_reach": frame.reach,
    }
    for attribute_name, kind in FRAME_ATTRIBUTES.items():
        attribute = mesh.attributes.new(attribute_name, kind, "POINT")
        field = "vector" if kind == "FLOAT_VECTOR" else "value"
        attribute.data.foreach_set(
            field, np.asarray(values[attribute_name], dtype=np.float32).ravel()
        )
    mesh.update()
    obj = bpy.data.objects.new(name, mesh)
    obj["stb_role"] = "edge"
    collection(COLLECTION).objects.link(obj)
    return obj


def read_barrier(obj: bpy.types.Object) -> SweptRead | PlacedRead:
    """The part `obj`'s group builds, read back in the kn5 frame."""
    evaluated = obj.evaluated_get(bpy.context.evaluated_depsgraph_get())
    mesh = evaluated.to_mesh()
    try:
        modifier = obj.modifiers[0]
        if modifier.node_group.name == SWEPT_GROUP:
            return _swept(obj, mesh, int(_input(modifier, "Section")))
        return _placed(obj, mesh)
    finally:
        evaluated.to_mesh_clear()


def _input(modifier: bpy.types.Modifier, name: str) -> Any:
    """The value a nodes modifier gives its group's input `name`."""
    item = next(
        i for i in modifier.node_group.interface.items_tree
        if i.item_type == "SOCKET" and i.in_out == "INPUT" and i.name == name
    )  # fmt: skip
    return getattr(modifier.properties.inputs, item.identifier).value


def _swept(obj: bpy.types.Object, mesh: bpy.types.Mesh, section: int) -> SweptRead:
    """A swept part's grid (the vertices before the caps) and its UVs, kn5 frame."""
    stations = len(obj.data.vertices)
    columns = len(list(SECTIONS.values())[section])
    count = stations * columns
    points = np.empty(len(mesh.vertices) * 3, dtype=np.float32)
    mesh.vertices.foreach_get("co", points)
    uvs = np.empty(len(mesh.vertices) * 2, dtype=np.float32)
    mesh.attributes[UV_POINTS].data.foreach_get("vector", uvs)
    grid = from_blender(points.reshape(-1, 3)[:count].reshape(stations, columns, 3))
    uv = uvs.reshape(-1, 2)[:count].reshape(stations, columns, 2).astype(np.float64)
    return SweptRead(str(obj["stb_element"]), str(obj["stb_part"]), grid, uv)


def _placed(obj: bpy.types.Object, mesh: bpy.types.Mesh) -> PlacedRead:
    """A placed part's shapes, a vertex per distinct (vertex, UV) corner, kn5 frame."""
    # Step 1: the mesh's vertices, corners, corner UVs and triangles.
    points = np.empty(len(mesh.vertices) * 3, dtype=np.float32)
    mesh.vertices.foreach_get("co", points)
    s = np.empty(len(mesh.vertices), dtype=np.float32)
    if len(mesh.vertices):
        mesh.attributes[DISTANCE].data.foreach_get("value", s)
    corners = np.empty(len(mesh.loops), dtype=np.int64)
    mesh.loops.foreach_get("vertex_index", corners)
    uvs = np.empty(len(mesh.loops) * 2, dtype=np.float32)
    if len(mesh.loops):
        mesh.attributes[UV_LAYER].data.foreach_get("vector", uvs)
    mesh.calc_loop_triangles()
    loops = np.empty(len(mesh.loop_triangles) * 3, dtype=np.int64)
    mesh.loop_triangles.foreach_get("loops", loops)
    # Step 2: one vertex per distinct corner; a UV seam keeps its own vertices.
    uv = uvs.reshape(-1, 2).astype(np.float64)
    keys = np.column_stack([corners, uv])
    _, first, inverse = np.unique(keys, axis=0, return_index=True, return_inverse=True)
    positions = from_blender(points.reshape(-1, 3)[corners[first]].astype(np.float64))
    triangles = inverse.reshape(-1)[loops].reshape(-1, 3).astype(np.int64)
    distances = s[corners[first]].astype(np.float64)
    element, part = str(obj["stb_element"]), str(obj["stb_part"])
    return PlacedRead(element, part, positions, uv[first], triangles, distances)


def read_barriers() -> list[SweptRead | PlacedRead]:
    """Every barrier part object in the open file, read back."""
    return [read_barrier(obj) for obj in bpy.data.objects if obj.name.startswith(BARRIER_PREFIX)]
