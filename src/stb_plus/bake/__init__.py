"""Bake plans: the stock AC1 shaders' texture slots a node material bakes to (FR-33).

Public entry point of the `bake` category; no Blender dependency. `stb_plus.blender`
runs the bakes these plans describe.
"""

from stb_plus.bake.compare import ImageDifference, image_difference
from stb_plus.bake.slots import (
    GROUP_PREFIX,
    STOCK_SLOTS,
    GroupInput,
    Slot,
    capped_side,
    contract_problems,
    group_contract,
    group_name,
    stock_slots,
)

__all__ = [
    "GROUP_PREFIX",
    "STOCK_SLOTS",
    "GroupInput",
    "ImageDifference",
    "Slot",
    "capped_side",
    "contract_problems",
    "group_contract",
    "group_name",
    "image_difference",
    "stock_slots",
]
