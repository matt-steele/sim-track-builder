"""Game mesh objects that share the generated scene mesh they duplicate.

The build draws each kn5 mesh twice: the scene object people look at and the Game copy
the package is written from. When a scene mesh object draws the kn5 node (it has the
node's name, or names it in its `stb_kn5_name` tag), sits in place (an identity world
matrix, to a micrometre), and holds exactly the kn5 mesh (the same triangles in the
same order once each face is cut into a fan from its first corner, as a quad
(0, 1, 2), (0, 2, 3), and positions that are the kn5 positions turned into Blender's
frame, bit for bit), Game uses that mesh instead of a copy. Physics meshes lend theirs
too: they are the source's bytes either way. The mesh gains the kn5 point attributes
and `kn5_frame = "blender"`; `game_read` cuts its faces and turns its positions back
the same way, so the kn5 bytes stay the same. The scene object keeps its own look: its
material, UVs and shading are untouched, and the Game object takes the kn5 material on
an object slot.
"""

from __future__ import annotations

import bpy
import numpy as np
from mathutils import Matrix

from stb_plus.build import KN5_NAME_TAG, to_blender

FRAME_KEY = "kn5_frame"
"""Mesh ID property: `blender` when the mesh holds kn5 positions in Blender's frame."""
BLENDER_FRAME = "blender"
"""`FRAME_KEY` value of a shared scene mesh."""
TURN_BACK = Matrix(to_blender(np.eye(3)).tolist()).to_4x4()
"""Blender-frame points back into the kn5 frame, so a shared mesh shows in place in Game."""
TRIANGLE = 3
"""Corners per kn5 face."""
PLACE_TOLERANCE = 1e-6
"""Largest difference from identity in a lender's world matrix (metres): display only.

The AO bake lifts the road and puts it back, which can leave a float32 residue."""


def blender_frame(positions: np.ndarray) -> np.ndarray:
    """kn5 positions (n, 3) in Blender's frame, (x, -z, y), exactly (signs and zeros kept)."""
    return np.stack([positions[:, 0], -positions[:, 2], positions[:, 1]], axis=1)


def kn5_frame(positions: np.ndarray) -> np.ndarray:
    """The exact inverse of `blender_frame`: (x, z, -y)."""
    return np.stack([positions[:, 0], positions[:, 2], -positions[:, 1]], axis=1)


def scene_meshes(exclude: set[str]) -> dict[str, bpy.types.Object]:
    """Mesh objects that may lend their mesh, by the kn5 node they draw: not in `exclude`."""
    return {
        str(obj.get(KN5_NAME_TAG, obj.name)): obj
        for obj in bpy.data.objects
        if obj.type == "MESH" and obj.name not in exclude
    }


def fan_corners(totals: np.ndarray, corners: np.ndarray) -> np.ndarray:
    """Triangle corners of faces with `totals` corners each, cut as fans from the first.

    Raises ValueError for a face of fewer than three corners.
    """
    if np.any(totals < TRIANGLE):
        raise ValueError("a face has fewer than three corners")
    # Step 1: each face's first loop, and the face and step of every triangle.
    starts = np.cumsum(totals) - totals
    cuts = totals - (TRIANGLE - 1)
    face = np.repeat(np.arange(len(totals)), cuts)
    step = np.arange(int(cuts.sum())) - np.repeat(np.cumsum(cuts) - cuts, cuts) + 1
    # Step 2: (first, step, step + 1) loops of each face, as vertex indices.
    loops = np.stack([starts[face], starts[face] + step, starts[face] + step + 1], axis=1)
    return np.asarray(corners[loops.ravel()], dtype=np.int32)


def mesh_corners(data: bpy.types.Mesh) -> tuple[np.ndarray, np.ndarray]:
    """A mesh's corners per face and its loops' vertex indices."""
    totals = np.empty(len(data.polygons), dtype=np.int32)
    data.polygons.foreach_get("loop_total", totals)
    corners = np.empty(len(data.loops), dtype=np.int32)
    data.loops.foreach_get("vertex_index", corners)
    return totals, corners


def shared_mesh(
    obj: bpy.types.Object | None, positions: np.ndarray, faces: np.ndarray
) -> bpy.types.Mesh | None:
    """`obj`'s mesh when it holds exactly these kn5 `positions` and `faces`, else None."""
    if obj is None or obj.data.users != 1 or not len(obj.data.materials):
        return None
    if not np.allclose(np.array(obj.matrix_world), np.eye(4), rtol=0.0, atol=PLACE_TOLERANCE):
        return None
    data = obj.data
    if len(data.vertices) != len(positions) or not _same_faces(data, faces):
        return None
    co = np.empty(len(positions) * 3, dtype=np.float32)
    data.vertices.foreach_get("co", co)
    wanted = blender_frame(np.asarray(positions, dtype=np.float32))
    if not np.array_equal(co.view(np.uint32), wanted.ravel().view(np.uint32)):
        return None
    data[FRAME_KEY] = BLENDER_FRAME
    return data


def _same_faces(data: bpy.types.Mesh, faces: np.ndarray) -> bool:
    """Whether the mesh's faces, cut into fans, are the kn5 triangle corners `faces`."""
    totals, corners = mesh_corners(data)
    if np.any(totals < TRIANGLE) or int((totals - 2).sum()) * TRIANGLE != len(faces):
        return False
    return bool(np.array_equal(fan_corners(totals, corners), faces))


def unshare(data: bpy.types.Mesh, names: list[str]) -> None:
    """Takes Game's point attributes `names` and frame mark off a scene mesh it lent."""
    for name in names:
        attribute = data.attributes.get(name)
        if attribute is not None:
            data.attributes.remove(attribute)
    if FRAME_KEY in data:
        del data[FRAME_KEY]
