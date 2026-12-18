"""The scatter taken back from the scene: what the Geometry Nodes group made is what ships.

Each scatter object of the plan is evaluated (its group realised) and read in the
kn5 frame, one value per vertex; `stb_plus.scatter.scene_mesh` keeps the plan's
mesh when nothing changed, so an untouched scene builds the same kn5 to the bit.
A scatter object a person deleted, or thinned to nothing, ships nothing.
"""

from __future__ import annotations

from dataclasses import replace

import bpy
import numpy as np

from stb_plus.build import BuildPlan, from_blender
from stb_plus.scatter import INDEX, ReadMesh, scene_mesh

TRIANGLE = 3
"""Corners per triangle."""


def read_scatter(plan: BuildPlan) -> BuildPlan:
    """`plan` with its scatter meshes as the scene's scatter objects now hold them."""
    if plan.scatter is None or not plan.scatter.meshes:
        return plan
    depsgraph = bpy.context.evaluated_depsgraph_get()
    meshes = []
    for mesh in plan.scatter.meshes:
        obj = bpy.data.objects.get(mesh.name)
        if obj is None:
            continue
        found = scene_mesh(mesh, read_mesh(obj.evaluated_get(depsgraph)))
        if len(found.triangles):
            meshes.append(found)
    return replace(plan, scatter=replace(plan.scatter, meshes=meshes))


def read_mesh(obj: bpy.types.Object) -> ReadMesh:
    """An evaluated object's mesh in the kn5 frame: per-vertex positions, UVs and normals.

    A vertex's UV and normal are those of its first corner (scatter models give every
    corner of a vertex the same ones). No UV layer reads as zeros.
    """
    data = obj.to_mesh()
    try:
        # Step 1: positions and triangles.
        count = len(data.vertices)
        positions = _floats(data.vertices, "co", count, 3)
        data.calc_loop_triangles()
        corners = np.empty(len(data.loop_triangles) * TRIANGLE, dtype=np.int32)
        data.loop_triangles.foreach_get("vertices", corners)
        # Step 2: each vertex's first corner gives its UV and normal.
        loops = np.empty(len(data.loops), dtype=np.int32)
        data.loops.foreach_get("vertex_index", loops)
        first = np.full(count, -1)
        first[loops[::-1]] = np.arange(len(loops))[::-1]
        normals = _floats(data.corner_normals, "vector", len(loops), 3)[first]
        uvs = np.zeros((count, 2))
        if data.uv_layers.active is not None:
            uvs = _floats(data.uv_layers.active.data, "uv", len(loops), 2)[first]
        return ReadMesh(
            from_blender(positions),
            corners.reshape(-1, TRIANGLE),
            uvs,
            from_blender(normals),
            _instances(data),
        )
    finally:
        obj.to_mesh_clear()


def _floats(items: bpy.types.bpy_prop_collection, key: str, count: int, width: int) -> np.ndarray:
    """`key` of every item of `items` as a (count, width) float64 array."""
    values = np.empty(count * width, dtype=np.float32)
    items.foreach_get(key, values)
    return values.reshape(count, width).astype(np.float64)


def _instances(data: bpy.types.Mesh) -> int:
    """How many instances the realised mesh holds (distinct `stb_index` values; 0 without)."""
    attribute = data.attributes.get(INDEX)
    if attribute is None or not len(attribute.data):
        return 0
    values = np.empty(len(attribute.data), dtype=np.int32)
    attribute.data.foreach_get("value", values)
    return len(np.unique(values))
