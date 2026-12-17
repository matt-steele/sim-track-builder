"""The run-off copies as meshes for the Blender layer, prepared without Blender."""

from __future__ import annotations

import numpy as np

from stb_plus.build.axes import to_blender
from stb_plus.build.plan import MeshData
from stb_plus.runoff import RunoffBuild

UV_COLUMNS = slice(6, 8)
"""Columns of a kn5 vertex holding its UV."""


def runoff_objects(runoff: RunoffBuild | None) -> list[MeshData]:
    """Every run-off copy as a mesh to create in Blender space, with its atlas UVs and tags.

    Tags name the copy's surface and the physics mesh it draws for (`stb_source`).
    """
    if runoff is None:
        return []
    return [
        MeshData(
            mesh.name,
            to_blender(np.asarray(mesh.vertices[:, 0:3], dtype=np.float64)),
            np.asarray(mesh.indices, dtype=np.int64).reshape(-1, 3),
            np.asarray(mesh.vertices[:, UV_COLUMNS], dtype=np.float64),
            {"stb_role": "runoff", "stb_surface": surface.style.surface, "stb_source": mesh.source},
        )
        for surface in runoff.surfaces
        for mesh in surface.meshes
    ]
