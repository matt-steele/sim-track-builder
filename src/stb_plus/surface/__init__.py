"""Road surface: the layered material's wear masks and recipe, without Blender (FR-35).

Public entry point of the `surface` category; no Blender dependency. The wear stage
(`stb_plus.build`'s `road_wear`) fills the masks; `compose` makes the wear maps from
them in numpy, and the Blender road material samples the same masks through node groups
built to the contracts in `groups`.
"""

from stb_plus.surface.groups import (
    ROAD_FIELDS,
    ROAD_GROUP_PREFIX,
    TO_LINEAR,
    GroupContract,
    group_contracts,
    group_problems,
)
from stb_plus.surface.masks import (
    MASK_IMAGES,
    RoadLayers,
    blank_layers,
    encode_image,
    field_range,
    mask_channel,
)
from stb_plus.surface.recipe import NEUTRAL, RECIPE, LayerRecipe, WearMaps, compose
from stb_plus.surface.slots import shrunk_slots

__all__ = [
    "MASK_IMAGES",
    "NEUTRAL",
    "RECIPE",
    "ROAD_FIELDS",
    "ROAD_GROUP_PREFIX",
    "TO_LINEAR",
    "GroupContract",
    "LayerRecipe",
    "RoadLayers",
    "WearMaps",
    "blank_layers",
    "compose",
    "encode_image",
    "field_range",
    "group_contracts",
    "group_problems",
    "mask_channel",
    "shrunk_slots",
]
