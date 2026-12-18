"""Bake plans: the stock AC1 shaders' texture slots a node material bakes to (FR-33).

Public entry point of the `bake` category; no Blender dependency. `stb_plus.blender`
runs the bakes these plans describe.
"""

from stb_plus.bake.compare import ImageDifference, image_difference, uv_islands
from stb_plus.bake.fill import fill_uncovered
from stb_plus.bake.kn5_normals import NORMAL_SAMPLER, models_with_normals, with_normals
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
    max_side,
    stock_slots,
)
from stb_plus.bake.sun import Sun, document_sun, solar_position

__all__ = [
    "ALPHA_SUFFIX",
    "FLAT_NORMAL",
    "GROUP_PREFIX",
    "NORMAL_SAMPLER",
    "STOCK_SLOTS",
    "GroupInput",
    "ImageDifference",
    "Slot",
    "Sun",
    "capped_side",
    "contract_problems",
    "document_sun",
    "fill_uncovered",
    "group_contract",
    "group_name",
    "image_difference",
    "max_side",
    "models_with_normals",
    "solar_position",
    "stock_slots",
    "uv_islands",
    "with_normals",
]
