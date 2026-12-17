"""Building the polished track: road grid, conformance to physics, physics passthrough.

Public entry point of the `build` category; no Blender dependency.
"""

from stb_plus.build.axes import from_blender, to_blender
from stb_plus.build.conform import DEFAULT_TOLERANCE_M, ConformReport, conform
from stb_plus.build.export import (
    ExportReport,
    export_package,
    export_track,
    remove_earlier_export,
)
from stb_plus.build.kn5_export import (
    REPLACED_SURFACES,
    PolishedModel,
    hide_meshes,
    polished_models,
    replaced_meshes,
    road_material,
)
from stb_plus.build.kn5_road import ROAD_GROUP, chunk_node_name, road_group
from stb_plus.build.output_check import output_problems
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
    "REPLACED_SURFACES",
    "ROAD_GROUP",
    "BuildPlan",
    "ConformReport",
    "ExportReport",
    "MeshData",
    "PhysicsMesh",
    "PolishedModel",
    "RoadGrid",
    "chunk_node_name",
    "chunk_rows",
    "conform",
    "driving_surface",
    "export_package",
    "export_track",
    "from_blender",
    "grid_faces",
    "hide_meshes",
    "output_problems",
    "passthrough_problems",
    "physics_manifest",
    "physics_meshes",
    "polished_models",
    "prepare",
    "remove_earlier_export",
    "replaced_meshes",
    "road_grid",
    "road_group",
    "road_material",
    "to_blender",
]
