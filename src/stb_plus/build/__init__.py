"""Building the polished track: road grid, conformance to physics, physics passthrough.

Public entry point of the `build` category; no Blender dependency.
"""

from stb_plus.build.axes import from_blender, to_blender
from stb_plus.build.choices import (
    AUTO,
    MAX_EROSION,
    MAX_SEED,
    STAGES,
    BuildChoices,
    ChoiceError,
    ChoiceLists,
    check_choices,
    choice_lists,
    chosen_document,
    planned,
    terrain_options,
    without_stages,
)
from stb_plus.build.conform import DEFAULT_TOLERANCE_M, ConformReport, conform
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
from stb_plus.build.edges import EDGE_SURFACES, EdgeBuild, build_edges, with_kerbs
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
    REPLACED_SURFACES,
    PolishedModel,
    hide_meshes,
    polished_models,
    replaced_meshes,
    road_model,
    with_road,
)
from stb_plus.build.kn5_props import with_props
from stb_plus.build.kn5_road import ROAD_GROUP, chunk_node_name, road_group
from stb_plus.build.kn5_runoff import RUNOFF_GROUP, runoff_areas, with_runoff
from stb_plus.build.kn5_scatter import scatter_licences, with_scatter
from stb_plus.build.kn5_terrain import TERRAIN_GROUP, with_terrain
from stb_plus.build.markings import Markings, road_markings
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
)
from stb_plus.build.plan import (
    KN5_NAME_TAG,
    BuildPlan,
    MeshData,
    edge_objects,
    prepare,
    props_objects,
    scatter_objects,
    shown_visuals,
)
from stb_plus.build.props_look import PropsLook, blended, props_look
from stb_plus.build.road import COLUMNS, RoadGrid, chunk_rows, grid_faces, left_vector, road_grid
from stb_plus.build.road_atlas import ATLAS_PX, RoadAtlas, Strip, road_atlas
from stb_plus.build.road_look import (
    DEFAULT_PACK,
    STOCK_SHADERS,
    RoadLook,
    WearExtras,
    default_look,
    licence_files,
    road_material,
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
    TerrainPart,
    painted_part,
    prepare_terrain,
    scene_terrain_sources,
    terrain_licences,
    terrain_objects,
    terrain_sources,
)
from stb_plus.build.wear_compose import NEUTRAL, RECIPE, LayerRecipe, WearMaps, compose
from stb_plus.build.wear_loads import Drive, LoadField
from stb_plus.build.wear_maps import WEAR_PX, road_layers, road_wear
from stb_plus.build.wear_masks import MASK_IMAGES, RoadLayers, field_range, mask_channel

__all__ = [
    "ATLAS_PX",
    "AUTO",
    "COLUMNS",
    "DEFAULT_PACK",
    "DEFAULT_TOLERANCE_M",
    "EDGE_GROUP",
    "EDGE_MATERIALS",
    "EDGE_SURFACES",
    "KERB_CONTRACT",
    "KERB_MATERIAL",
    "KERB_OUTPUTS",
    "KN5_NAME_TAG",
    "MASK_IMAGES",
    "MAX_EROSION",
    "MAX_SEED",
    "NEUTRAL",
    "RECIPE",
    "RELIEF_CONTRACT",
    "RELIEF_GROUP",
    "REPLACED_SURFACES",
    "ROAD_GROUP",
    "RUNOFF_GROUP",
    "STAGES",
    "STOCK_SHADERS",
    "TERRAIN_GROUP",
    "WEAR_PX",
    "BuildChoices",
    "BuildPlan",
    "ChoiceError",
    "ChoiceLists",
    "ComposedPackage",
    "ConformReport",
    "Drive",
    "EdgeBuild",
    "EdgeDetail",
    "EdgeLook",
    "ExportOptions",
    "ExportReport",
    "GroundExtras",
    "KerbFrame",
    "KerbRead",
    "LayerRecipe",
    "LoadField",
    "Markings",
    "MeshData",
    "PhysicsMesh",
    "PolishedModel",
    "PropsLook",
    "RoadAtlas",
    "RoadGrid",
    "RoadLayers",
    "RoadLook",
    "Strip",
    "TerrainPart",
    "WearExtras",
    "WearMaps",
    "blended",
    "build_edges",
    "check_choices",
    "choice_lists",
    "chosen_document",
    "chunk_node_name",
    "chunk_rows",
    "compose",
    "compose_package",
    "conform",
    "contract_differences",
    "default_look",
    "driving_surface",
    "edge_objects",
    "edge_problems",
    "edge_tile_m",
    "export_package",
    "export_track",
    "field_range",
    "from_blender",
    "grid_faces",
    "group_values",
    "hidden_meshes",
    "hide_meshes",
    "left_vector",
    "licence_files",
    "load_edge_detail",
    "mask_channel",
    "output_problems",
    "painted_part",
    "passthrough_problems",
    "physics_manifest",
    "physics_meshes",
    "planned",
    "polished_models",
    "prepare",
    "prepare_terrain",
    "props_look",
    "props_objects",
    "remove_earlier_export",
    "replaced_meshes",
    "road_atlas",
    "road_edges",
    "road_grid",
    "road_group",
    "road_layers",
    "road_look",
    "road_markings",
    "road_material",
    "road_model",
    "road_textures",
    "road_wear",
    "runoff_areas",
    "runoff_objects",
    "scatter_licences",
    "scatter_objects",
    "scatter_site",
    "scene_terrain_sources",
    "shown_visuals",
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
    "with_edges",
    "with_kerbs",
    "with_props",
    "with_road",
    "with_runoff",
    "with_scatter",
    "with_terrain",
    "with_terrain_scatter",
    "without_stages",
    "worn_look",
    "write_package",
]
