"""The terrain's material and textures: AC's stock multilayer shader, as the editor's ground.

When the editor's ground material is known (`EditorGround`), the terrain copies it:
same shader, lighting, macro colour, detail normal map and red layer (the editor's
own ground texture), so the two match at the seam, and only the mask and the green,
blue and alpha layers (grass, scrub, bare from the style pack) are new. Without it
the terrain gets the same shader with a neutral macro and a flat normal map.
Everything new is named `polish_terrain_*`, so it never meets an editor name.
"""

from __future__ import annotations

from dataclasses import dataclass, field, replace
from pathlib import Path

import numpy as np

from stb_plus.core import Material, StylePack, Texture, encode_dds, load_pack
from stb_plus.terrain.cover import LAYERS
from stb_plus.terrain.paint import MacroFrame

DEFAULT_PACK = Path(__file__).resolve().parents[3] / "assets" / "packs" / "tier2_terrain"
"""The Tier 2 terrain pack in the repository checkout."""
SHADER = "ksMultilayer_fresnel_nm"
"""Stock AC1 multilayer shader, as the editor's ground uses."""
MATERIAL_NAME = "polish_terrain"
"""Name of the terrain material added to the kn5."""
TEXTURE_KIND = 1
"""Texture record type the editor writes for every DDS."""
MASK_NAME = "polish_terrain_mask.dds"
"""Embedded name of the layer mask."""
MACRO_NAME = "polish_terrain_macro.dds"
"""Embedded name of the neutral macro colour (no editor ground)."""
NORMAL_NAME = "polish_terrain_nm.dds"
"""Embedded name of the flat detail normal map (no editor ground)."""
LAYER_SAMPLERS = ("txDetailR", "txDetailG", "txDetailB", "txDetailA")
"""Detail samplers in mask channel order (`cover.LAYERS`)."""
LAYER_MULTIPLIERS = ("multR", "multG", "multB", "multA")
"""Each layer's tiling, in repeats per metre."""
SAMPLER_SLOTS = {"txDiffuse": 0, "txMask": 1, "txDetailR": 2, "txDetailG": 3, "txDetailB": 4,
                 "txDetailA": 5, "txDetailNM": 21}  # fmt: skip
"""Sampler slots, as the editor's (and Mugello's) multilayer materials number them."""
PROPERTIES = {
    "ksAmbient": 0.6,
    "ksDiffuse": 0.6,
    "ksSpecular": 0.0,
    "ksSpecularEXP": 10.0,
    "ksEmissive": 0.0,
    "ksAlphaRef": 0.0,
    "magicMult": 1.0,
    "fresnelC": 0.0,
    "fresnelEXP": 1.0,
    "fresnelMaxLevel": 0.0,
    "tarmacSpecularMultiplier": 0.0,
    "detailNMMult": 1024.0,
}
"""Shader settings without an editor ground: the editor's grass values on Cholla r2."""
NEUTRAL_MACRO = (255, 255, 255)
"""Macro colour without an editor ground: white leaves the detail as it is."""
FLAT_NORMAL = (128, 128, 255)
"""A normal map texel pointing straight out of the surface."""
FLAT_SIDE = 4
"""Side of a flat fill: one compression block."""


@dataclass(frozen=True)
class EditorGround:
    """The editor's ground material and the UV frame its ground is laid out on."""

    material: Material
    frame: MacroFrame


@dataclass(frozen=True)
class TerrainLook:
    """What the terrain is drawn with: the style pack and the editor's ground, if known."""

    pack: StylePack = field(repr=False)
    editor: EditorGround | None = None


def default_terrain_look(editor: EditorGround | None = None) -> TerrainLook:
    """The Tier 2 terrain pack over `editor`. Raises ValueError if the pack is broken."""
    return TerrainLook(load_pack(DEFAULT_PACK), editor)


def layer_texture_name(layer: str) -> str:
    """Embedded name of a land layer's detail texture."""
    return f"polish_terrain_{layer}.dds"


def terrain_material(look: TerrainLook) -> Material:
    """The terrain's material: the editor's ground material re-pointed, or a fresh one."""
    land = LAYERS[1:]
    tiling = {
        LAYER_MULTIPLIERS[LAYERS.index(layer)]: 1.0 / look.pack.textures[layer].tile_m
        for layer in land
    }
    samplers = {LAYER_SAMPLERS[LAYERS.index(layer)]: layer_texture_name(layer) for layer in land}
    if look.editor is not None:
        base = look.editor.material
        return replace(
            base,
            name=MATERIAL_NAME,
            properties={**base.properties, **tiling},
            samplers={**base.samplers, "txMask": MASK_NAME, **samplers},
        )
    # why: with no editor layer, red repeats the bare layer (the mask never asks for it).
    bare = look.pack.textures["bare"].tile_m
    return Material(
        name=MATERIAL_NAME,
        shader=SHADER,
        blend_mode=0,
        alpha_tested=False,
        depth_mode=0,
        properties={**PROPERTIES, LAYER_MULTIPLIERS[0]: 1.0 / bare, **tiling},
        samplers={
            "txDiffuse": MACRO_NAME,
            "txMask": MASK_NAME,
            LAYER_SAMPLERS[0]: layer_texture_name("bare"),
            **samplers,
            "txDetailNM": NORMAL_NAME,
        },
        sampler_slots=dict(SAMPLER_SLOTS),
    )


def terrain_textures(look: TerrainLook, mask: np.ndarray) -> list[Texture]:
    """The textures the terrain material adds: the mask, the land layers and any fills.

    `mask` is the uint8 RGBA layer mask (`paint.layer_mask`), stored as BC3 so its
    alpha (the bare layer's weight) survives.
    """
    textures = [Texture(TEXTURE_KIND, MASK_NAME, encode_dds(mask, "BC3"))]
    textures += [
        Texture(TEXTURE_KIND, layer_texture_name(layer), look.pack.textures[layer].data)
        for layer in LAYERS[1:]
    ]
    if look.editor is None:
        textures += [
            Texture(TEXTURE_KIND, MACRO_NAME, _flat(NEUTRAL_MACRO)),
            Texture(TEXTURE_KIND, NORMAL_NAME, _flat(FLAT_NORMAL)),
        ]
    return textures


def _flat(colour: tuple[int, int, int]) -> bytes:
    """A one-block BC1 texture of one colour (dev bible: flat fills take one block)."""
    return encode_dds(np.full((FLAT_SIDE, FLAT_SIDE, 3), colour, dtype=np.uint8), "BC1")
