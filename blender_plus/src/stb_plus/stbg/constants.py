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
"""Material class when no word matches."""
SAMPLER_SLOTS = {
    "txDiffuse": "albedo",
    "txNormal": "normal",
    "txDetail": "detail_albedo",
    "txNormalDetail": "detail_normal",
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
