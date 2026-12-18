"""The scatter taken back from the scene: what the Geometry Nodes group made is what ships.

Each scatter object of the plan is evaluated (its group realised) and read in the
kn5 frame, one value per vertex; `stb_plus.scatter.scene_mesh` keeps the plan's
mesh when nothing changed, so an untouched scene builds the same kn5 to the bit.
A scatter object a person deleted, or thinned to nothing, ships nothing.
"""

from __future__ import annotations

from collections.abc import Iterator
from contextlib import contextmanager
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
    objects = {m.name: bpy.data.objects.get(m.name) for m in plan.scatter.meshes}
    shown = [obj for obj in objects.values() if obj is not None]
    with _evaluated(shown):
        depsgraph = bpy.context.evaluated_depsgraph_get()
        meshes = []
        for mesh in plan.scatter.meshes:
            obj = objects[mesh.name]
            if obj is None:
                continue
            found = scene_mesh(mesh, read_mesh(obj.evaluated_get(depsgraph)))
            if len(found.triangles):
                meshes.append(found)
    return replace(plan, scatter=replace(plan.scatter, meshes=meshes))


@contextmanager
def _evaluated(objects: list[bpy.types.Object]) -> Iterator[None]:
    """`objects` and their modifiers shown in the viewport while inside, as they were after.

    Hidden objects and modifiers turned off in the viewport are not evaluated, so a far
    card hidden on screen (or a group switched off to see the points) would read as
    bare points and ship nothing; the game reads what they hold.
    """
    before = [(o, o.hide_viewport, [m.show_viewport for m in o.modifiers]) for o in objects]
    for obj in objects:
        obj.hide_viewport = False
        for modifier in obj.modifiers:
            modifier.show_viewport = True
    try:
        yield
    finally:
        for obj, hidden, modifiers in before:
            obj.hide_viewport = hidden
            for modifier, shown in zip(obj.modifiers, modifiers, strict=True):
                modifier.show_viewport = shown


def read_mesh(obj: bpy.types.Object) -> ReadMesh:
    """An evaluated object's mesh in the kn5 frame: per-vertex positions, UVs and normals.

    The object's own transform counts (a scatter object moved in Blender moves its
    instances in the game).

    A vertex's UV and normal are those of its first corner (scatter models give every
    corner of a vertex the same ones). No UV layer reads as zeros.
    """
    data = obj.to_mesh()
    try:
        # Step 1: positions and triangles.
        count = len(data.vertices)
        world = np.array(obj.matrix_world, dtype=np.float64)
        positions = _floats(data.vertices, "co", count, 3) @ world[:3, :3].T + world[:3, 3]
        data.calc_loop_triangles()
        corners = np.empty(len(data.loop_triangles) * TRIANGLE, dtype=np.int32)
        data.loop_triangles.foreach_get("vertices", corners)
        # Step 2: each vertex's first corner gives its UV and normal.
        loops = np.empty(len(data.loops), dtype=np.int32)
        data.loops.foreach_get("vertex_index", loops)
        first = np.full(count, -1)
        first[loops[::-1]] = np.arange(len(loops))[::-1]
        normals = _turned(_floats(data.corner_normals, "vector", len(loops), 3)[first], world)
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


def _turned(normals: np.ndarray, world: np.ndarray) -> np.ndarray:
    """Unit `normals` turned by the 4x4 `world` transform (inverse transpose: scale-safe)."""
    turned = normals @ np.linalg.inv(world[:3, :3])
    lengths = np.linalg.norm(turned, axis=1, keepdims=True)
    return turned / np.where(lengths > 0.0, lengths, 1.0)


def _instances(data: bpy.types.Mesh) -> int:
    """How many instances the realised mesh holds (distinct `stb_index` values; 0 without)."""
    attribute = data.attributes.get(INDEX)
    if attribute is None or not len(attribute.data):
        return 0
    values = np.empty(len(attribute.data), dtype=np.int32)
    attribute.data.foreach_get("value", values)
    return len(np.unique(values))
