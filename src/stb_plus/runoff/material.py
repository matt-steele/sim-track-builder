"""A run-off surface's kn5 material and textures, from its library recipe.

Each sampler of the recipe becomes one embedded texture: a pack role is the pack's
DDS as shipped, a flat colour is one compression block (dev bible: flat fills take
one block; BC3 when it has alpha), and the per-track `macro` is the surface's macro
image as BC3 (alpha 0, so the detail multiplies everywhere). Names start with
`polish_` so they never meet the editor's, and flat fills are named by colour so
two surfaces share one.
"""

from __future__ import annotations

import numpy as np

from stb_plus.core import Material, Texture, encode_dds
from stb_plus.library import SamplerSource
from stb_plus.runoff.build import RunoffSurface

TEXTURE_KIND = 1
"""Texture record type the editor writes for every DDS."""
FLAT_SIDE = 4
"""Side of a flat fill: one compression block."""
OPAQUE = 255
"""Alpha of an opaque flat colour."""
MACRO = "macro"
"""The per-track texture a run-off recipe's diffuse names."""
NAME_PREFIX = "polish_"
"""Prefix of every texture and material name made here."""


def material_name(surface: RunoffSurface) -> str:
    """The kn5 material name of `surface` (its mesh prefix without the trailing underscore)."""
    return surface.style.prefix.rstrip("_")


def texture_name(surface: RunoffSurface, sampler: str) -> str:
    """The embedded texture name for one sampler of `surface`."""
    source = surface.material.samplers[sampler]
    if source.flat is not None:
        return NAME_PREFIX + "flat_" + "".join(f"{v:02x}" for v in source.flat) + ".dds"
    return f"{material_name(surface)}_{sampler.removeprefix('tx').lower()}.dds"


def surface_textures(surface: RunoffSurface) -> list[Texture]:
    """The textures `surface`'s material samples, in its sampler order.

    Raises ValueError for a per-track texture other than the macro.
    """
    return [
        Texture(TEXTURE_KIND, texture_name(surface, sampler), _texture_bytes(surface, source))
        for sampler, source in surface.material.samplers.items()
    ]


def surface_material(surface: RunoffSurface) -> Material:
    """`surface`'s material: the recipe's shader and settings, the detail on the atlas's scale."""
    samplers = list(surface.material.samplers)
    properties = dict(surface.material.properties)
    properties["detailUVMultiplier"] = surface.atlas.detail_multiplier
    return Material(
        name=material_name(surface),
        shader=surface.material.shader,
        blend_mode=0,
        alpha_tested=False,
        depth_mode=0,
        properties=properties,
        samplers={s: texture_name(surface, s) for s in samplers},
        sampler_slots={s: slot for slot, s in enumerate(samplers)},
    )


def _texture_bytes(surface: RunoffSurface, source: SamplerSource) -> bytes:
    """The DDS bytes of one sampler source of `surface`."""
    if source.pack is not None and source.role is not None:
        return surface.packs[source.pack].textures[source.role].data
    if source.flat is not None:
        colour = np.full((FLAT_SIDE, FLAT_SIDE, len(source.flat)), source.flat, dtype=np.uint8)
        return encode_dds(colour, "BC1" if source.flat[-1] == OPAQUE else "BC3")
    if source.track == MACRO:
        return encode_dds(surface.macro, "BC3")
    raise ValueError(f"{material_name(surface)}: no texture for {source}")
