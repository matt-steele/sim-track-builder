"""Building the polished track: road grid, conformance to physics, physics passthrough.

Public entry point of the `build` category; no Blender dependency.
"""

from stb_plus.build.axes import from_blender, to_blender
from stb_plus.build.conform import DEFAULT_TOLERANCE_M, ConformReport, conform
from stb_plus.build.physics import (
    PhysicsMesh,
    driving_surface,
    passthrough_problems,
    physics_manifest,
    physics_meshes,
)
from stb_plus.build.plan import BuildPlan, MeshData, prepare
from stb_plus.build.road import COLUMNS, RoadGrid, chunk_rows, grid_faces, road_grid

__all__ = [
    "COLUMNS",
    "DEFAULT_TOLERANCE_M",
    "BuildPlan",
    "ConformReport",
    "MeshData",
    "PhysicsMesh",
    "RoadGrid",
    "chunk_rows",
    "conform",
    "driving_surface",
    "from_blender",
    "grid_faces",
    "passthrough_problems",
    "physics_manifest",
    "physics_meshes",
    "prepare",
    "road_grid",
    "to_blender",
]
