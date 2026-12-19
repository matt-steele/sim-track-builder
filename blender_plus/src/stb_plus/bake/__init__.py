"""Bake plans: the stock AC1 shaders' texture slots a node material bakes to (FR-33).

Public entry point of the `bake` category; no Blender dependency. `stb_plus.blender`
runs the bakes these plans describe.
"""

from stb_plus.bake.ac_textures import ac_map, ac_side, ac_slots, scene_side, shrunk_slots
from stb_plus.bake.compare import ImageDifference, image_difference, uv_islands
from stb_plus.bake.fill import fill_uncovered
from stb_plus.bake.kn5_normals import NORMAL_SAMPLER, models_with_normals, with_normals
from stb_plus.bake.library import (
    BLEND_DIR,
    LIBRARY_VERSION,
    BlendLibrary,
    library_problems,
    library_record,
    load_library,
    template_name,
)
from stb_plus.bake.slots import (
    ALPHA_SUFFIX,
    FLAT_NORMAL,
    GROUP_PREFIX,
    STOCK_SLOTS,
    GroupInput,
    Slot,
    capped_side,
    contract_problems,
    group_contract,
    group_name,
    group_outputs,
    max_side,
    output_problems,
    stock_slots,
)
from stb_plus.bake.sun import Sun, document_sun, solar_position

__all__ = [
    "ALPHA_SUFFIX",
    "BLEND_DIR",
    "FLAT_NORMAL",
    "GROUP_PREFIX",
    "LIBRARY_VERSION",
    "NORMAL_SAMPLER",
    "STOCK_SLOTS",
    "BlendLibrary",
    "GroupInput",
    "ImageDifference",
    "Slot",
    "Sun",
    "ac_map",
    "ac_side",
    "ac_slots",
    "capped_side",
    "contract_problems",
    "document_sun",
    "fill_uncovered",
    "group_contract",
    "group_name",
    "group_outputs",
    "image_difference",
    "library_problems",
    "library_record",
    "load_library",
    "max_side",
    "models_with_normals",
    "output_problems",
    "scene_side",
    "shrunk_slots",
    "solar_position",
    "stock_slots",
    "template_name",
    "uv_islands",
    "with_normals",
]
