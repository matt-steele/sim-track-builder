"""Terrain beyond the editor's ground, from the document's heights and open data (FR-18).

Public entry point of the `terrain` category; no Blender dependency. It uses `core`
and `ingest` only, so `build` can call it.
"""

from stb_plus.terrain.border import BorderError, Piece, ground_border
from stb_plus.terrain.build import (
    DEFAULT_REACH_M,
    TerrainBuild,
    TerrainOptions,
    TerrainSources,
    build_terrain,
    ring_distances,
)
from stb_plus.terrain.cover import (
    LAYER_OF_CLASS,
    LAYERS,
    UNKNOWN,
    LandCoverMap,
    layer_index,
)
from stb_plus.terrain.field import FieldError, GridField, heightmap_field
from stb_plus.terrain.heights import HeightModel, smoothstep, terrain_heights
from stb_plus.terrain.look import TerrainPaint, paint_terrain
from stb_plus.terrain.material import (
    MATERIAL_NAME,
    EditorGround,
    TerrainLook,
    default_terrain_look,
    terrain_material,
    terrain_textures,
)
from stb_plus.terrain.paint import MacroFrame, fit_frame, layer_mask, outside_distance
from stb_plus.terrain.rings import convex_hull

__all__ = [
    "DEFAULT_REACH_M",
    "LAYERS",
    "LAYER_OF_CLASS",
    "MATERIAL_NAME",
    "UNKNOWN",
    "BorderError",
    "EditorGround",
    "FieldError",
    "GridField",
    "HeightModel",
    "LandCoverMap",
    "MacroFrame",
    "Piece",
    "TerrainBuild",
    "TerrainLook",
    "TerrainOptions",
    "TerrainPaint",
    "TerrainSources",
    "build_terrain",
    "convex_hull",
    "default_terrain_look",
    "fit_frame",
    "ground_border",
    "heightmap_field",
    "layer_index",
    "layer_mask",
    "outside_distance",
    "paint_terrain",
    "ring_distances",
    "smoothstep",
    "terrain_heights",
    "terrain_material",
    "terrain_textures",
]
