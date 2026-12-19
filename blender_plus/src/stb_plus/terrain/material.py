"""The ground's materials and textures: AC's stock multilayer shader over the region's scans.

Two materials draw the ground with the same four layers (`cover.LAYERS`: the near
layer, grass, scrub and bare, from the region's style pack) and the same detail
normal map: the editor's own ground material, re-pointed in place (its UVs are the
editor's frame, which the physics meshes fix), and the terrain's, in a frame that
holds the whole terrain. Each has its own mask and macro colour, painted from one
field (`ground.GroundField`) so the two agree at the seam. The layer textures are
shared. Everything new is named `polish_terrain_*` or `polish_ground_*`, so it never
meets an editor name. Without an editor ground only the terrain's material exists.
"""

from __future__ import annotations

import json
from collections.abc import Mapping
from dataclasses import dataclass, field, replace
from pathlib import Path

import numpy as np

from stb_plus.bake.ac_textures import ac_slots
from stb_plus.core import MANIFEST, Material, StylePack, Texture, encode_dds, load_pack
from stb_plus.terrain.cover import LAYERS
from stb_plus.terrain.flora import FloraLook, flora_look
from stb_plus.terrain.ground import MACRO_MEAN
from stb_plus.terrain.paint import MacroFrame
from stb_plus.terrain.stamps import StampLook, stamp_looks
from stb_plus.terrain.verge import Verges
from stb_plus.terrain.weathering import LandformLook, landform_look

PACKS_ROOT = Path(__file__).resolve().parents[3] / "assets" / "packs"
"""The folder holding every pack in the repository checkout."""
PACK_PREFIX = "tier2_terrain_"
"""Folder name of a region's terrain pack, before the region's name."""
DEFAULT_REGION = "temperate"
"""Region whose pack is used for a region with no terrain pack of its own."""
UNKNOWN_LAYER_KEY = "unknownLayer"
"""Manifest key naming the layer drawn where land cover has no data."""
TINT_KEY = "macroTint"
"""Manifest key of the region's macro cast, (r, g, b) multipliers."""
LANDFORM_KEY = "landform"
"""Manifest key of what landforms do to the region's ground (`weathering.landform_look`)."""
FLORA_KEY = "flora"
"""Manifest key of what plants do to the region's ground colour (`flora.flora_look`)."""
STAMPS_KEY = "stamps"
"""Manifest key of what each kind of object does to the ground round it (`stamps.stamp_looks`)."""
LAYER_ROLES = ("near", "grass", "scrub", "bare")
"""Pack role of each layer, in mask channel order (`cover.LAYERS`)."""
NORMAL_ROLE = "detailNormal"
"""Pack role of the detail normal map."""
SHADER = "ksMultilayer_fresnel_nm"
"""Stock AC1 multilayer shader, as the editor's ground uses."""
MATERIAL_NAME = "polish_terrain"
"""Name of the terrain material added to the kn5."""
TEXTURE_KIND = 1
"""Texture record type the editor writes for every DDS."""
MASK_NAME = "polish_terrain_mask.dds"
"""Embedded name of the terrain's layer mask."""
MACRO_NAME = "polish_terrain_macro.dds"
"""Embedded name of the terrain's macro colour."""
EDITOR_MASK_NAME = "polish_ground_mask.dds"
"""Embedded name of the editor's ground's new layer mask."""
EDITOR_MACRO_NAME = "polish_ground_macro.dds"
"""Embedded name of the editor's ground's new macro colour."""
NORMAL_NAME = "polish_terrain_nm.dds"
"""Embedded name of the shared detail normal map."""
LAYER_SAMPLERS = ("txDetailR", "txDetailG", "txDetailB", "txDetailA")
"""Detail samplers in mask channel order (`cover.LAYERS`)."""
LAYER_MULTIPLIERS = ("multR", "multG", "multB", "multA")
"""Each layer's tiling, in repeats per metre (AC tiles multilayer details in world x, z)."""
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


@dataclass(frozen=True)
class EditorGround:
    """The editor's ground material, the UV frame its ground is laid out on, and its model."""

    material: Material
    frame: MacroFrame
    model: str = ""


@dataclass(frozen=True)
class TerrainLook:
    """What the ground is drawn with: the region's pack and the editor's ground, if known.

    Attributes:
        pack: the region's terrain pack (`LAYER_ROLES` and `NORMAL_ROLE`).
        editor: the editor's ground, or None when the package has none to restyle.
        unknown_layer: the layer drawn where land cover has no data.
        tint: the region's macro cast, (r, g, b) multipliers.
        verges: the service roads whose shoulders the ground wears bare, or None.
        landform: what washes, faces, crests and patches do to the ground (the
            pack's "landform" block).
        flora: what trees, meadows and mown verges do to the ground (its "flora" block).
        stamps: what each kind of object does to the ground round it (its "stamps" block).

    """

    pack: StylePack = field(repr=False)
    editor: EditorGround | None = None
    unknown_layer: str = "bare"
    tint: tuple[float, float, float] = (1.0, 1.0, 1.0)
    verges: Verges | None = None
    landform: LandformLook = field(default_factory=LandformLook)
    flora: FloraLook = field(default_factory=FloraLook)
    stamps: Mapping[str, StampLook] = field(default_factory=dict)


def terrain_look(region: str | None = None, editor: EditorGround | None = None) -> TerrainLook:
    """The terrain pack of `region` (the default region's if it has none) over `editor`.

    Raises ValueError if the pack is broken.
    """
    folder = PACKS_ROOT / f"{PACK_PREFIX}{region}"
    if region is None or not (folder / MANIFEST).is_file():
        folder = PACKS_ROOT / f"{PACK_PREFIX}{DEFAULT_REGION}"
    manifest = json.loads((folder / MANIFEST).read_text(encoding="utf-8"))
    red, green, blue = (float(v) for v in manifest.get(TINT_KEY, (1.0, 1.0, 1.0)))
    unknown = str(manifest.get(UNKNOWN_LAYER_KEY, "bare"))
    look = TerrainLook(load_pack(folder), editor, unknown, (red, green, blue))
    flora, stamps = flora_look(manifest.get(FLORA_KEY)), stamp_looks(manifest.get(STAMPS_KEY))
    landform = landform_look(manifest.get(LANDFORM_KEY))
    return replace(look, landform=landform, flora=flora, stamps=stamps)


def default_terrain_look(editor: EditorGround | None = None) -> TerrainLook:
    """The default region's terrain look over `editor`. Raises ValueError if the pack is broken."""
    return terrain_look(None, editor)


def layer_texture_name(layer: str) -> str:
    """Embedded name of a ground layer's detail texture (`cover.LAYERS` name)."""
    return f"polish_terrain_{layer}.dds"


def ground_material(look: TerrainLook, frame: MacroFrame, base: Material | None) -> Material:
    """The multilayer material drawing `look`'s layers over UVs in `frame`.

    With `base` (the editor's ground material) it keeps that material's name, lighting
    and slots and samples the editor's new mask and macro; without it, it is the
    terrain's own material. Each layer tiles at its scan's real size; the detail
    normal map, sampled at the UVs, tiles at its own; `magicMult` undoes the macro's
    mean, so the scans keep their measured brightness on average.
    """
    textures = look.pack.textures
    tiling = {
        multiplier: 1.0 / textures[role].tile_m
        for multiplier, role in zip(LAYER_MULTIPLIERS, LAYER_ROLES, strict=True)
    }
    tuning = tiling | {
        "magicMult": 1.0 / MACRO_MEAN,
        "detailNMMult": frame.size_m / textures[NORMAL_ROLE].tile_m,
    }
    samplers = {
        s: layer_texture_name(layer) for s, layer in zip(LAYER_SAMPLERS, LAYERS, strict=True)
    }
    samplers["txDetailNM"] = NORMAL_NAME
    if base is not None:
        own = {"txDiffuse": EDITOR_MACRO_NAME, "txMask": EDITOR_MASK_NAME}
        return replace(
            base,
            properties={**base.properties, **tuning},
            samplers={**base.samplers, **samplers, **own},
            sampler_slots={**SAMPLER_SLOTS, **base.sampler_slots},
        )
    return Material(
        name=MATERIAL_NAME,
        shader=SHADER,
        blend_mode=0,
        alpha_tested=False,
        depth_mode=0,
        properties={**PROPERTIES, **tuning},
        samplers={"txDiffuse": MACRO_NAME, "txMask": MASK_NAME, **samplers},
        sampler_slots=dict(SAMPLER_SLOTS),
    )


def shared_textures(look: TerrainLook) -> list[Texture]:
    """The layer textures and the detail normal map, which both ground materials sample."""
    roles = dict(zip(LAYERS, LAYER_ROLES, strict=True))
    textures = [
        Texture(TEXTURE_KIND, layer_texture_name(layer), look.pack.textures[roles[layer]].data)
        for layer in LAYERS
    ]
    return [*textures, Texture(TEXTURE_KIND, NORMAL_NAME, look.pack.textures[NORMAL_ROLE].data)]


def painted_textures(names: tuple[str, str], mask: np.ndarray, macro: np.ndarray) -> list[Texture]:
    """A frame's (mask name, macro name) textures.

    The mask is BC3, as its alpha is the bare layer's weight; the macro colour BC1.
    """
    return [
        Texture(TEXTURE_KIND, names[0], encode_dds(mask, "BC3")),
        Texture(TEXTURE_KIND, names[1], encode_dds(np.ascontiguousarray(macro), "BC1")),
    ]


def baked_textures(
    textures: list[Texture], baked: dict[str, np.ndarray], limit: int | None = None
) -> list[Texture]:
    """`textures` with the terrain's mask and macro replaced by their baked slots.

    `baked` holds the terrain material's graph baked to its shader's slots
    (`txMask` with its alpha, `txDiffuse`), uint8, first row at v = 0, at the scene's
    full resolution; they are reduced to the kn5's side (the loader's and the preset's
    `limit`) here.
    """
    ac = ac_slots(baked, limit)
    fresh = painted_textures((MASK_NAME, MACRO_NAME), ac["txMask"], ac["txDiffuse"])
    by_name = {texture.name: texture for texture in fresh}
    return [by_name.get(texture.name, texture) for texture in textures]
