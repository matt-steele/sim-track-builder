"""Creating Blender collections and mesh objects from plain arrays."""

from __future__ import annotations

import bpy
import numpy as np

from stb_plus.build import MeshData

UV_LAYER = "UVMap"
"""Name of the UV layer written for meshes that carry UVs."""


def collection(name: str, parent: bpy.types.Collection | None = None) -> bpy.types.Collection:
    """The collection `name` under `parent` (the scene's root by default), made if missing."""
    parent = parent or bpy.context.scene.collection
    found = bpy.data.collections.get(name)
    if found is None:
        found = bpy.data.collections.new(name)
        parent.children.link(found)
    return found


def mesh_object(
    data: MeshData, target: bpy.types.Collection, clean: bool = False
) -> bpy.types.Object:
    """A new object holding `data`'s mesh, linked to `target`, with its tags as properties.

    Every face is kept as given, even a repeat (a card drawn from both sides repeats
    its corners in the other winding), so the Game collection can borrow the mesh for
    the kn5 that holds the same faces (`game_meshes`). `clean` lets Blender drop
    repeated and broken faces instead, for meshes nothing exports.
    """
    mesh = bpy.data.meshes.new(data.name)
    faces = np.asarray(data.faces, dtype=np.int32)
    sides = faces.shape[1]
    # Fill vertices, loops and polygons in bulk; every face has `sides` corners.
    mesh.vertices.add(len(data.vertices))
    mesh.vertices.foreach_set("co", np.asarray(data.vertices, dtype=np.float32).ravel())
    mesh.loops.add(faces.size)
    mesh.loops.foreach_set("vertex_index", faces.ravel())
    mesh.polygons.add(len(faces))
    mesh.polygons.foreach_set("loop_start", np.arange(0, faces.size, sides, dtype=np.int32))
    mesh.polygons.foreach_set("loop_total", np.full(len(faces), sides, dtype=np.int32))
    if data.uvs is not None:
        uv = mesh.uv_layers.new(name=UV_LAYER)
        per_loop = np.asarray(data.uvs, dtype=np.float32)[faces.ravel()]
        uv.data.foreach_set("uv", per_loop.ravel())
    mesh.update(calc_edges=True)
    if clean:
        mesh.validate(clean_customdata=False)
    obj = bpy.data.objects.new(data.name, mesh)
    for key, value in data.tags.items():
        obj[key] = value
    target.objects.link(obj)
    return obj


def mesh_vertices(obj: bpy.types.Object) -> np.ndarray:
    """An object's mesh vertices as an (n, 3) float32 array (object space)."""
    mesh = obj.data
    out = np.empty(len(mesh.vertices) * 3, dtype=np.float32)
    mesh.vertices.foreach_get("co", out)
    return out.reshape(-1, 3)
