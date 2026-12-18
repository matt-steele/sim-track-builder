"""The shipped kerbs in the `.blend`: one object per kerb, its mesh made by the kerb group.

Each kerb object holds its frame (`stb_plus.build.KerbFrame`: one vertex per station on
the road edge, with the outward vector, width and lap distance as point attributes)
and a nodes modifier running `KERB_GROUP` on it against the KERB physics meshes, which
it lays the kerb on. The kn5 kerbs are what the group builds: `read_kerb` reads the
evaluated mesh back (kn5 frame) for `stb_plus.build.with_kerbs`, so a kerb changed in
the `.blend` (its frame or the group's inputs) is the kerb that ships.
"""

from __future__ import annotations

import bpy
import numpy as np

from stb_plus.blender.edges import COLLECTION, KERB_PREFIX, material_for
from stb_plus.blender.kerb_group import MISSED, PULLED, UV_POINTS, kerb_group
from stb_plus.blender.node_math import set_inputs
from stb_plus.blender.objects import collection
from stb_plus.build import (
    KERB_MATERIAL,
    EdgeLook,
    KerbFrame,
    KerbRead,
    edge_tile_m,
    from_blender,
    group_values,
    to_blender,
)

PHYSICS = "STB kerb physics"
"""Collection of the KERB physics meshes the kerbs lay on (not in the scene: they are)."""
KERB_SURFACE = "KERB"
"""Surface tag of the physics meshes kerbs lay on."""


def kerb_physics() -> bpy.types.Collection:
    """The collection of every KERB physics object, for the kerb group to lay kerbs on."""
    found = bpy.data.collections.get(PHYSICS) or bpy.data.collections.new(PHYSICS)
    for obj in bpy.data.objects:
        if obj.get("stb_surface") == KERB_SURFACE and obj.name not in found.objects:
            found.objects.link(obj)
    return found


def add_kerbs(frames: tuple[KerbFrame, ...], look: EdgeLook) -> list[bpy.types.Object]:
    """A kerb object for every one of `frames`, drawn with the kerb material of `look`."""
    physics = kerb_physics()
    tile = edge_tile_m(look, KERB_MATERIAL)
    material = material_for(KERB_MATERIAL, look)
    objects = []
    for frame in frames:
        obj = kerb_object(frame, collection(COLLECTION))
        obj.data.materials.append(material)
        modifier = obj.modifiers.new(KERB_MATERIAL, "NODES")
        modifier.node_group = kerb_group()
        set_inputs(modifier, group_values(frame, tile) | {"Physics": physics})
        objects.append(obj)
    return objects


def kerb_object(frame: KerbFrame, target: bpy.types.Collection) -> bpy.types.Object:
    """An object whose mesh is `frame`'s points (Blender space) with its point attributes."""
    mesh = bpy.data.meshes.new(KERB_PREFIX + frame.element)
    points = np.asarray(to_blender(frame.inner), dtype=np.float32)
    mesh.vertices.add(len(points))
    mesh.vertices.foreach_set("co", points.ravel())
    values = {
        "stb_out": ("FLOAT_VECTOR", "vector", to_blender(frame.out)),
        "stb_width": ("FLOAT", "value", frame.widths),
        "stb_s": ("FLOAT", "value", frame.s),
    }
    for name, (kind, field, data) in values.items():
        attribute = mesh.attributes.new(name, kind, "POINT")
        attribute.data.foreach_set(field, np.asarray(data, dtype=np.float32).ravel())
    mesh.update()
    obj = bpy.data.objects.new(mesh.name, mesh)
    obj["stb_role"], obj["stb_element"], obj["stb_material"] = "edge", frame.element, KERB_MATERIAL
    target.objects.link(obj)
    return obj


def read_kerb(obj: bpy.types.Object) -> KerbRead:
    """The kerb `obj`'s group builds, read back in the kn5 frame."""
    stations = len(obj.data.vertices)
    evaluated = obj.evaluated_get(bpy.context.evaluated_depsgraph_get())
    mesh = evaluated.to_mesh()
    try:
        points = np.empty(len(mesh.vertices) * 3, dtype=np.float32)
        mesh.vertices.foreach_get("co", points)
        uvs = np.empty(len(mesh.vertices) * 2, dtype=np.float32)
        mesh.attributes[UV_POINTS].data.foreach_get("vector", uvs)
        flags = {}
        for name in (MISSED, PULLED):
            found = np.empty(len(mesh.vertices), dtype=bool)
            mesh.attributes[name].data.foreach_get("value", found)
            # The skirt repeats the outer edge's search, so only the top counts.
            flags[name] = int(found.reshape(stations, -1)[:, :-1].sum())
    finally:
        evaluated.to_mesh_clear()
    grid = from_blender(points.reshape(stations, -1, 3))
    return KerbRead(
        str(obj["stb_element"]), grid, uvs.reshape(stations, -1, 2).astype(np.float64),
        flags[MISSED], flags[PULLED],
    )  # fmt: skip


def read_kerbs() -> list[KerbRead]:
    """Every kerb object in the open file, read back."""
    return [read_kerb(obj) for obj in bpy.data.objects if obj.name.startswith(KERB_PREFIX)]
