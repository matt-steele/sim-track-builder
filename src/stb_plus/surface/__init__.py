"""Road surface: the layered material's wear masks and recipe, without Blender (FR-35).

Public entry point of the `surface` category; no Blender dependency. The wear stage
(`stb_plus.build`'s `road_wear`) fills the masks; `compose` makes the wear maps from
them in numpy, and the Blender road material samples the same masks.
"""

from stb_plus.surface.masks import (
    MASK_IMAGES,
    RoadLayers,
    blank_layers,
    encode_image,
    field_range,
    mask_channel,
)
from stb_plus.surface.recipe import NEUTRAL, RECIPE, LayerRecipe, WearMaps, compose

__all__ = [
    "MASK_IMAGES",
    "NEUTRAL",
    "RECIPE",
    "LayerRecipe",
    "RoadLayers",
    "WearMaps",
    "blank_layers",
    "compose",
    "encode_image",
    "field_range",
    "mask_channel",
]
