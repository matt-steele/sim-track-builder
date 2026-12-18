"""Game mesh objects that share the generated scene mesh they duplicate.

The build draws each kn5 mesh twice: the scene object people look at and the Game copy
the package is written from. When a scene mesh object has the kn5 node's name, a world
matrix of exactly identity, and holds exactly the kn5 mesh (the same triangles in the
same order, and positions that are the kn5 positions turned into Blender's frame, bit
for bit), Game uses that mesh instead of a copy. The mesh gains the kn5 point
attributes and `kn5_frame = "blender"`; `game_read` turns its positions back exactly,
so the kn5 bytes stay the same. The scene object keeps its own look: its material,
UVs and shading are untouched, and the Game object takes the kn5 material on an object
slot.
"""

from __future__ import annotations

import bpy
import numpy as np
from mathutils import Matrix

from stb_plus.build import to_blender

FRAME_KEY = "kn5_frame"
"""Mesh ID property: `blender` when the mesh holds kn5 positions in Blender's frame."""
BLENDER_FRAME = "blender"
"""`FRAME_KEY` value of a shared scene mesh."""
TURN_BACK = Matrix(to_blender(np.eye(3)).tolist()).to_4x4()
"""Blender-frame points back into the kn5 frame, so a shared mesh shows in place in Game."""
TRIANGLE = 3
"""Corners per kn5 face."""


def blender_frame(positions: np.ndarray) -> np.ndarray:
    """kn5 positions (n, 3) in Blender's frame, (x, -z, y), exactly (signs and zeros kept)."""
    return np.stack([positions[:, 0], -positions[:, 2], positions[:, 1]], axis=1)


def kn5_frame(positions: np.ndarray) -> np.ndarray:
    """The exact inverse of `blender_frame`: (x, z, -y)."""
    return np.stack([positions[:, 0], positions[:, 2], -positions[:, 1]], axis=1)


def scene_meshes(exclude: set[str]) -> dict[str, bpy.types.Object]:
    """Mesh objects that may lend their mesh, by name: not physics, not in `exclude`."""
    return {
        obj.name: obj
        for obj in bpy.data.objects
        if obj.type == "MESH" and obj.get("stb_role") != "physics" and obj.name not in exclude
    }


def shared_mesh(
    obj: bpy.types.Object | None, positions: np.ndarray, faces: np.ndarray
) -> bpy.types.Mesh | None:
    """`obj`'s mesh when it holds exactly these kn5 `positions` and `faces`, else None."""
    if obj is None or obj.data.users != 1 or not len(obj.data.materials):
        return None
    if not np.array_equal(np.array(obj.matrix_world), np.eye(4)):
        return None
    data = obj.data
    if len(data.vertices) != len(positions) or len(data.loops) != len(faces):
        return None
    totals = np.empty(len(data.polygons), dtype=np.int32)
    data.polygons.foreach_get("loop_total", totals)
    corners = np.empty(len(data.loops), dtype=np.int32)
    data.loops.foreach_get("vertex_index", corners)
    if np.any(totals != TRIANGLE) or not np.array_equal(corners, faces):
        return None
    co = np.empty(len(positions) * 3, dtype=np.float32)
    data.vertices.foreach_get("co", co)
    wanted = blender_frame(np.asarray(positions, dtype=np.float32))
    if not np.array_equal(co.view(np.uint32), wanted.ravel().view(np.uint32)):
        return None
    data[FRAME_KEY] = BLENDER_FRAME
    return data


def unshare(data: bpy.types.Mesh, names: list[str]) -> None:
    """Takes Game's point attributes `names` and frame mark off a scene mesh it lent."""
    for name in names:
        attribute = data.attributes.get(name)
        if attribute is not None:
            data.attributes.remove(attribute)
    if FRAME_KEY in data:
        del data[FRAME_KEY]
