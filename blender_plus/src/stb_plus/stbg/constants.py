"""Values the `.stbg` handoff writer shares: format names, limits and the lookup tables.

Every number and name the writer needs lives here, so no module hard-codes one. The
spec is `docs/stbg/handoff/HANDOFF.md`; `stbg-check` and `stbg-pack` are the gates.
"""

from __future__ import annotations

HANDOFF_FORMAT = "stbg-handoff"
"""Value of `handoff_format`."""
HANDOFF_VERSION = "0.1.0"
"""Handoff spec version this writer follows."""
HANDOFF_FILE = "handoff.json"
"""Name of the document at the folder's root."""
MESH_DIR = "meshes"
"""Folder of the `.glb` files."""
TEXTURE_DIR = "textures"
"""Folder of the `.png` textures."""
NAME_PATTERN = r"[^a-z0-9_.-]+"
"""Characters the package never allows in a file name or id (replaced by `_`)."""
GENERATOR_NAME = "stb-blender-plus"
"""`generator.name` written into the handoff."""

CHUNK_SIZE_M = 1000.0
"""Chunk grid square, metres (`world.chunk_size_m`)."""
EXTENT_LIMIT_M = 25000.0
"""Largest world extent the package allows (`world.extent_limit_m`)."""
MAX_LOCAL_HEIGHT_M = 2000.0
"""Largest chunk-local height (`world.max_local_height_m`)."""
TILE_REACH_FRACTION = 0.75
"""A mesh whose chunk-local box reaches past this share of a chunk is split into tiles."""

DEFAULT_ROLE = "prop"
"""Mesh role when neither a surface nor a name says otherwise."""
SURFACE_ROLES = {
    "ROAD": "road",
    "PIT": "pit",
    "RUNOFF": "runoff",
    "GRAVEL": "runoff",
    "SAND": "runoff",
    "GRASS": "verge",
    "KERB": "kerb",
    "WALL": "wall",
}
"""Mesh role by the AC surface key of a physics mesh."""
LABEL_ROLES = {"MARKS": "decal", "ROAD": "road", "TERRAIN": "terrain"}
"""Mesh role by the leading word of a visual mesh's label (uppercased)."""
SURFACE_CLASSES = {
    "ROAD": "asphalt",
    "PIT": "asphalt",
    "RUNOFF": "asphalt",
    "GRAVEL": "gravel",
    "SAND": "sand",
    "GRASS": "grass",
    "KERB": "kerb_paint",
    "WALL": "barrier",
}
"""Material class of a physics surface by its AC key."""
MATERIAL_CLASS_WORDS = (
    ("armco", "barrier"),
    ("tyre", "barrier"),
    ("fence", "fence"),
    ("concrete", "concrete"),
    ("kerb", "kerb_paint"),
    ("paint", "line_paint"),
    ("line", "line_paint"),
    ("road", "asphalt"),
    ("asphalt", "asphalt"),
    ("tarmac", "asphalt"),
    ("pit", "asphalt"),
    ("gravel", "gravel"),
    ("sand", "sand"),
    ("grass", "grass"),
    ("dirt", "dirt"),
    ("rock", "rock"),
    ("terrain", "terrain"),
    ("land", "terrain"),
    ("glass", "glass"),
    ("metal", "metal"),
    ("build", "building"),
    ("tree", "foliage"),
    ("bark", "bark"),
)
"""(word in a material's name, material class), first match wins."""
GENERIC_CLASS = "generic"
GROUND_NAME_WORDS = ("horizon",)
"""Material names that draw with the runtime's ground shader (strata, de-tiling, haze fade)."""
GROUND_SHADER_PARAMS = {"tile_m": 8.0, "far_tile_m": 70.0}
"""Parameters that switch the ground shader on: metres one texture tile covers, near and far."""
"""Material class when no word matches."""
SAMPLER_SLOTS = {
    "txDiffuse": "albedo",
    "txNormal": "normal",
    "txDetail": "detail_albedo",
    "txNormalDetail": "detail_normal",
    # Multilayer road and land materials keep their grain in the R layer and its normal map.
    "txDetailR": "detail_albedo",
    "txDetailNM": "detail_normal",
}
"""kn5 sampler name to manifest map slot; other samplers have no intent slot yet."""
DEFAULT_ROUGHNESS = 1.0
"""Roughness of a kn5 material with no specular."""
FRICTION_FLOOR = 0.01
"""Smallest friction written (the schema needs it above 0)."""

GATE_START = "start_finish"
"""Kind of the timing gate at distance 0."""
GATE_SECTOR = "sector"
"""Kind of every other timing gate."""
SPAWN_GRID = "grid"
"""Spawn kind of a starting slot."""
SPAWN_PIT = "pit"
"""Spawn kind of a pit box."""
SPAWN_HOTLAP = "hotlap"
"""Spawn kind of the hot-lap start."""
DEFAULT_START_TIME_H = 12.0
"""Start time when the document's sky has none."""
DEFAULT_LATITUDE_DEG = 0.0
"""Latitude when the document's sky has none."""
FOG_COLOR = [0.8, 0.85, 0.9]
"""Fog colour written (the runtime's default sky haze)."""
HAZE_TO_FOG_DENSITY = 0.001
"""Fog density per unit of the document's haze (0 to 1)."""
SCATTER_ROLES = {"rock": "prop"}
"""Mesh role of a scatter shape; any other shape (shrub, grass, pack models) is vegetation."""
VEGETATION_ROLE = "vegetation"
"""Mesh role of foliage."""
SCATTER_TEXTURE_KIND = 1
"""kn5 texture kind the pack's textures are wrapped in to reuse the material path."""
SCATTER_SPECULAR = 0.02
"""Specular of scatter materials, matching the kn5 scatter's matte look (`ksSpecular`)."""

MAPS_DIR = "maps"
"""Folder of the terrain and grass maps."""
PHYSICS_DIR = "physics"
"""Folder of the road surface grid."""
TERRAIN_HEIGHT_FILE = "maps/terrain_height.exr"
"""Handoff path of the terrain height map."""
TERRAIN_MATERIAL_FILE = "maps/terrain_material.png"
"""Handoff path of the terrain material map."""
TERRAIN_COLOR_FILE = "maps/terrain_color.png"
"""Handoff path of the terrain colour map."""
ROAD_GRID_FILE = "physics/road_surface.bin"
"""Handoff path of the road surface grid."""
GROUND_ROLES = frozenset({"road", "pit", "kerb", "verge", "runoff"})
"""Collision mesh roles that make up the terrain heightfield: all the ground a car drives on."""
ROAD_ROLES = frozenset({"road", "pit", "kerb", "runoff"})
"""Collision mesh roles that make up the road surface grid (road, pit lane, kerbs, run-off)."""
TERRAIN_CELL_M = 4.0
"""Metres between terrain samples, unless the area would need too many cells."""
TERRAIN_MAX_CELLS = 1 << 22
"""Most samples a terrain map may have (2048 x 2048); the cell grows to fit."""
TERRAIN_MAX_CLASSES = 32
"""Most material classes a terrain may name (the format's limit)."""
TERRAIN_FILL_PASSES = 64
"""Most one-cell growth passes that fill samples no ground mesh covers."""
CLASS_TINT = {
    "grass": (96, 120, 60),
    "dirt": (130, 105, 75),
    "sand": (200, 180, 130),
    "gravel": (140, 135, 130),
    "rock": (120, 115, 110),
    "terrain": (125, 110, 85),
    "asphalt": (60, 60, 62),
}
"""Colour map tint of each material class; any other class takes `DEFAULT_TINT`."""
DEFAULT_TINT = (128, 128, 128)
"""Colour map tint of a class `CLASS_TINT` lacks."""
ROAD_ALONG_M = 1.0
"""Metres between road grid columns (along the racing line)."""
ROAD_ACROSS_M = 0.5
"""Metres between road grid rows (across the racing line)."""
ROAD_MAX_ACROSS_M = 120.0
"""Furthest the road grid reaches either side of the racing line."""
ROAD_MAX_CELLS = 1 << 24
"""Most cells a road grid may have (the format's limit, 16 million)."""
ROAD_NO_SURFACE = 255
"""Surface id of a cell off the road."""
ROAD_MAGIC = b"STBR"
"""First four bytes of a road surface grid file."""
ROAD_LAYOUT = (0, 1)
"""Layout major and minor version of the road surface grid file."""
