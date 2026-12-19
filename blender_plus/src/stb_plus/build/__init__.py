"""Building the polished track: road grid, conformance to physics, physics passthrough.

Public entry point of the `build` category; no Blender dependency.
"""

from stb_plus.build.axes import from_blender, to_blender
from stb_plus.build.barrier_frames import (
    PLACED_CONTRACT,
    PLACED_OUTPUTS,
    SWEPT_CONTRACT,
    SWEPT_OUTPUTS,
    part_values,
)
from stb_plus.build.barrier_parts import SECTIONS, SweptPart
from stb_plus.build.barrier_reads import PlacedRead, SweptRead
from stb_plus.build.barriers import BarrierFrame
from stb_plus.build.choices import (
    AUTO,
    MAX_EROSION,
    MAX_SEED,
    STAGES,
    BuildChoices,
    ChoiceError,
    check_choices,
    choice_lists,
    chosen_document,
    planned,
    preset_for,
    terrain_options,
    without_stages,
)
from stb_plus.build.conform import ConformReport, conform
from stb_plus.build.dressing import road_edges, track_dressing
from stb_plus.build.edge_check import edge_problems
from stb_plus.build.edge_detail import (
    RELIEF_CONTRACT,
    RELIEF_GROUP,
    EdgeDetail,
    contract_differences,
    load_edge_detail,
)
from stb_plus.build.edge_look import EDGE_MATERIALS, EdgeLook
from stb_plus.build.edge_look import tile_m as edge_tile_m
from stb_plus.build.edges import EdgeBuild, build_edges, with_barriers, with_kerbs
from stb_plus.build.export import (
    ExportOptions,
    ExportReport,
    export_package,
    export_track,
    remove_earlier_export,
    write_package,
)
from stb_plus.build.kerb_frames import (
    KERB_CONTRACT,
    KERB_MATERIAL,
    KERB_OUTPUTS,
    KerbFrame,
    group_values,
)
from stb_plus.build.kerbs import KerbRead
from stb_plus.build.kn5_edges import EDGE_GROUP, with_edges
from stb_plus.build.kn5_export import (
    PolishedModel,
    hide_meshes,
    polished_models,
    replaced_meshes,
    road_model,
    with_road,
)
from stb_plus.build.kn5_props import with_props
from stb_plus.build.kn5_road import ROAD_GROUP, bounding_sphere, chunk_node_name, road_group
from stb_plus.build.kn5_scatter import scatter_licences, with_scatter
from stb_plus.build.kn5_terrain import TERRAIN_GROUP, with_terrain
from stb_plus.build.line_frames import LineFrames, racing_line_frames
from stb_plus.build.output_check import output_problems
from stb_plus.build.package_compose import (
    ComposedPackage,
    compose_package,
    hidden_meshes,
    road_look,
)
from stb_plus.build.physics import (
    PhysicsMesh,
    driving_surface,
    passthrough_problems,
    physics_manifest,
    physics_meshes,
    surface_keys,
)
from stb_plus.build.plan import (
    KN5_NAME_TAG,
    BuildPlan,
    MeshData,
    decals_objects,
    prepare,
    props_objects,
    scatter_objects,
    shown_visuals,
)
from stb_plus.build.props_look import PropsLook, blended, props_look
from stb_plus.build.road import RoadGrid, chunk_rows, grid_faces, left_vector, road_grid
from stb_plus.build.road_atlas import ATLAS_PX, RoadAtlas, road_atlas
from stb_plus.build.road_look import (
    STOCK_SHADERS,
    RoadLook,
    WearExtras,
    default_look,
    licence_files,
    road_textures,
    worn_look,
)
from stb_plus.build.runoff_plan import runoff_objects
from stb_plus.build.scatter_site import GroundExtras, scatter_site, track_scatter
from stb_plus.build.scatter_terrain import (
    terrain_and_scatter,
    terrain_extras,
    with_terrain_scatter,
)
from stb_plus.build.terrain_check import terrain_problems, terrain_report
from stb_plus.build.terrain_plan import (
    prepare_terrain,
    scene_terrain_sources,
    terrain_licences,
    terrain_objects,
    terrain_sources,
)
from stb_plus.build.track_uvs import TRACK_SPACE_UV, chunk_track_uvs
from stb_plus.build.wear_loads import racing_loads

__all__ = [
    "ATLAS_PX",
    "AUTO",
    "EDGE_GROUP",
    "EDGE_MATERIALS",
    "KERB_CONTRACT",
    "KERB_MATERIAL",
    "KERB_OUTPUTS",
    "KN5_NAME_TAG",
    "MAX_EROSION",
    "MAX_SEED",
    "PLACED_CONTRACT",
    "PLACED_OUTPUTS",
    "RELIEF_CONTRACT",
    "RELIEF_GROUP",
    "ROAD_GROUP",
    "SECTIONS",
    "STAGES",
    "STOCK_SHADERS",
    "SWEPT_CONTRACT",
    "SWEPT_OUTPUTS",
    "TERRAIN_GROUP",
    "TRACK_SPACE_UV",
    "BarrierFrame",
    "BuildChoices",
    "BuildPlan",
    "ChoiceError",
    "ComposedPackage",
    "ConformReport",
    "EdgeBuild",
    "EdgeDetail",
    "EdgeLook",
    "ExportOptions",
    "ExportReport",
    "GroundExtras",
    "KerbFrame",
    "KerbRead",
    "LineFrames",
    "MeshData",
    "PhysicsMesh",
    "PlacedRead",
    "PolishedModel",
    "PropsLook",
    "RoadAtlas",
    "RoadGrid",
    "RoadLook",
    "SweptPart",
    "SweptRead",
    "WearExtras",
    "blended",
    "bounding_sphere",
    "build_edges",
    "check_choices",
    "choice_lists",
    "chosen_document",
    "chunk_node_name",
    "chunk_rows",
    "chunk_track_uvs",
    "compose_package",
    "conform",
    "contract_differences",
    "decals_objects",
    "default_look",
    "driving_surface",
    "edge_problems",
    "edge_tile_m",
    "export_package",
    "export_track",
    "from_blender",
    "grid_faces",
    "group_values",
    "hidden_meshes",
    "hide_meshes",
    "left_vector",
    "licence_files",
    "load_edge_detail",
    "output_problems",
    "part_values",
    "passthrough_problems",
    "physics_manifest",
    "physics_meshes",
    "planned",
    "polished_models",
    "prepare",
    "prepare_terrain",
    "preset_for",
    "props_look",
    "props_objects",
    "racing_line_frames",
    "racing_loads",
    "remove_earlier_export",
    "replaced_meshes",
    "road_atlas",
    "road_edges",
    "road_grid",
    "road_group",
    "road_look",
    "road_model",
    "road_textures",
    "runoff_objects",
    "scatter_licences",
    "scatter_objects",
    "scatter_site",
    "scene_terrain_sources",
    "shown_visuals",
    "surface_keys",
    "terrain_and_scatter",
    "terrain_extras",
    "terrain_licences",
    "terrain_objects",
    "terrain_options",
    "terrain_problems",
    "terrain_report",
    "terrain_sources",
    "to_blender",
    "track_dressing",
    "track_scatter",
    "with_barriers",
    "with_edges",
    "with_kerbs",
    "with_props",
    "with_road",
    "with_scatter",
    "with_terrain",
    "with_terrain_scatter",
    "without_stages",
    "worn_look",
    "write_package",
]
