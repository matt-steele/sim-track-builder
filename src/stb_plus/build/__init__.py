"""Building the polished track: road grid, conformance to physics, physics passthrough.

Public entry point of the `build` category; no Blender dependency.
"""

from stb_plus.build.axes import from_blender, to_blender
from stb_plus.build.conform import DEFAULT_TOLERANCE_M, ConformReport, conform
from stb_plus.build.edge_check import edge_problems
from stb_plus.build.edge_look import EDGE_MATERIALS, EdgeLook
from stb_plus.build.edges import EDGE_SURFACES, EdgeBuild, build_edges
from stb_plus.build.export import (
    ExportOptions,
    ExportReport,
    export_package,
    export_track,
    remove_earlier_export,
)
from stb_plus.build.kn5_edges import EDGE_GROUP, with_edges
from stb_plus.build.kn5_export import (
    REPLACED_SURFACES,
    PolishedModel,
    hide_meshes,
    polished_models,
    replaced_meshes,
    road_model,
    with_road,
)
from stb_plus.build.kn5_road import ROAD_GROUP, chunk_node_name, road_group
from stb_plus.build.kn5_runoff import RUNOFF_GROUP, runoff_areas, with_runoff
from stb_plus.build.kn5_scatter import scatter_licences, with_scatter
from stb_plus.build.output_check import output_problems
from stb_plus.build.physics import (
    PhysicsMesh,
    driving_surface,
    passthrough_problems,
    physics_manifest,
    physics_meshes,
)
from stb_plus.build.plan import BuildPlan, MeshData, edge_objects, prepare, scatter_objects
from stb_plus.build.road import COLUMNS, RoadGrid, chunk_rows, grid_faces, road_grid
from stb_plus.build.road_atlas import ATLAS_PX, RoadAtlas, Strip, road_atlas
from stb_plus.build.road_look import (
    DEFAULT_PACK,
    STOCK_SHADERS,
    RoadLook,
    default_look,
    licence_files,
    road_material,
    road_textures,
)
from stb_plus.build.runoff_plan import runoff_objects
from stb_plus.build.scatter_site import scatter_site, track_scatter

__all__ = [
    "ATLAS_PX",
    "COLUMNS",
    "DEFAULT_PACK",
    "DEFAULT_TOLERANCE_M",
    "EDGE_GROUP",
    "EDGE_MATERIALS",
    "EDGE_SURFACES",
    "REPLACED_SURFACES",
    "ROAD_GROUP",
    "RUNOFF_GROUP",
    "STOCK_SHADERS",
    "BuildPlan",
    "ConformReport",
    "EdgeBuild",
    "EdgeLook",
    "ExportOptions",
    "ExportReport",
    "MeshData",
    "PhysicsMesh",
    "PolishedModel",
    "RoadAtlas",
    "RoadGrid",
    "RoadLook",
    "Strip",
    "build_edges",
    "chunk_node_name",
    "chunk_rows",
    "conform",
    "default_look",
    "driving_surface",
    "edge_objects",
    "edge_problems",
    "export_package",
    "export_track",
    "from_blender",
    "grid_faces",
    "hide_meshes",
    "licence_files",
    "output_problems",
    "passthrough_problems",
    "physics_manifest",
    "physics_meshes",
    "polished_models",
    "prepare",
    "remove_earlier_export",
    "replaced_meshes",
    "road_atlas",
    "road_grid",
    "road_group",
    "road_material",
    "road_model",
    "road_textures",
    "runoff_areas",
    "runoff_objects",
    "scatter_licences",
    "scatter_objects",
    "scatter_site",
    "to_blender",
    "track_scatter",
    "with_edges",
    "with_road",
    "with_runoff",
    "with_scatter",
]
