"""Terrain beyond the editor's ground, from the document's heights and open data (FR-18).

Public entry point of the `terrain` category; no Blender dependency. It uses `core`
and `ingest` only, so `build` can call it.
"""

from stb_plus.terrain.border import BorderError, Piece, ground_border
from stb_plus.terrain.build import (
    DEFAULT_REACH_M,
    PAINT_PX,
    TerrainBuild,
    TerrainOptions,
    TerrainSources,
    build_terrain,
    detailed_distances,
    far_field,
    ring_distances,
)
from stb_plus.terrain.cover import (
    LAYER_OF_CLASS,
    LAYERS,
    UNKNOWN,
    LandCoverMap,
    layer_index,
)
from stb_plus.terrain.erosion import Eroded, ErosionOptions, erode
from stb_plus.terrain.field import FieldError, GridField, heightmap_field
from stb_plus.terrain.ground import GroundField
from stb_plus.terrain.heights import HeightModel, smoothstep, terrain_heights
from stb_plus.terrain.horizon import (
    HORIZON_MATERIAL,
    HORIZON_REACH_M,
    HORIZON_TEXTURE,
    build_horizon,
    mean_rgb,
)
from stb_plus.terrain.look import (
    EditorPaint,
    TerrainPaint,
    paint_horizon,
    paint_terrain,
    stamped_paint,
    terrain_frame,
)
from stb_plus.terrain.material import (
    MATERIAL_NAME,
    EditorGround,
    TerrainLook,
    baked_textures,
    default_terrain_look,
    ground_material,
    terrain_look,
)
from stb_plus.terrain.material import SHADER as TERRAIN_SHADER
from stb_plus.terrain.paint import MacroFrame, fit_frame, layer_mask, outside_distance
from stb_plus.terrain.relief import Relief, ground_relief
from stb_plus.terrain.rings import convex_hull
from stb_plus.terrain.scene import (
    SceneTerrain,
    moved_curve,
    moved_point,
    scene_heights,
    scene_sources,
)
from stb_plus.terrain.shape import TerrainShape, terrain_shape
from stb_plus.terrain.stamps import Footprints, StampLook, stamp_looks
from stb_plus.terrain.verge import Verges, verge_strength
from stb_plus.terrain.work_masks import MASKS, WorkMasks, on_landform, work_masks
from stb_plus.terrain.working import WorkingGrid, working_grid

__all__ = [
    "DEFAULT_REACH_M",
    "HORIZON_MATERIAL",
    "HORIZON_REACH_M",
    "HORIZON_TEXTURE",
    "LAYERS",
    "LAYER_OF_CLASS",
    "MASKS",
    "MATERIAL_NAME",
    "PAINT_PX",
    "TERRAIN_SHADER",
    "UNKNOWN",
    "BorderError",
    "EditorGround",
    "EditorPaint",
    "Eroded",
    "ErosionOptions",
    "FieldError",
    "Footprints",
    "GridField",
    "GroundField",
    "HeightModel",
    "LandCoverMap",
    "MacroFrame",
    "Piece",
    "Relief",
    "SceneTerrain",
    "StampLook",
    "TerrainBuild",
    "TerrainLook",
    "TerrainOptions",
    "TerrainPaint",
    "TerrainShape",
    "TerrainSources",
    "Verges",
    "WorkMasks",
    "WorkingGrid",
    "baked_textures",
    "build_horizon",
    "build_terrain",
    "convex_hull",
    "default_terrain_look",
    "detailed_distances",
    "erode",
    "far_field",
    "fit_frame",
    "ground_border",
    "ground_material",
    "ground_relief",
    "heightmap_field",
    "layer_index",
    "layer_mask",
    "mean_rgb",
    "moved_curve",
    "moved_point",
    "on_landform",
    "outside_distance",
    "paint_horizon",
    "paint_terrain",
    "ring_distances",
    "scene_heights",
    "scene_sources",
    "smoothstep",
    "stamp_looks",
    "stamped_paint",
    "terrain_frame",
    "terrain_heights",
    "terrain_look",
    "terrain_shape",
    "verge_strength",
    "work_masks",
    "working_grid",
]
