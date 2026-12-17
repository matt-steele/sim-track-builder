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

__all__ = [
    "DEFAULT_REACH_M",
    "LAYERS",
    "LAYER_OF_CLASS",
    "UNKNOWN",
    "BorderError",
    "FieldError",
    "GridField",
    "HeightModel",
    "LandCoverMap",
    "Piece",
    "TerrainBuild",
    "TerrainOptions",
    "TerrainSources",
    "build_terrain",
    "ground_border",
    "heightmap_field",
    "layer_index",
    "ring_distances",
    "smoothstep",
    "terrain_heights",
]
