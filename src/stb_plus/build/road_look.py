"""The polished road's material and textures: a stock AC shader over the road atlas.

`ksPerPixelMultiMap_NMDetail` is a stock AC1 shader (the editor's own run-off uses
it), so the base package needs no CSP (FR-13). Its diffuse is sampled at the road's
atlas UVs and holds the baked AO, with alpha 0 so the detail texture shows in full;
the detail (the CC0 asphalt from the style pack) is sampled at `uv *
detailUVMultiplier` and multiplies the diffuse. Without a bake the diffuse is a
single white block (neutral AO). The normal and maps textures are flat fills, one
block each (dev bible: flat fills take one compression block).
"""

from __future__ import annotations

from dataclasses import dataclass
from pathlib import Path

import numpy as np

from stb_plus.build.road_atlas import ATLAS_PX, RoadAtlas
from stb_plus.core import Material, StylePack, Texture, encode_dds, load_pack

DEFAULT_PACK = Path(__file__).resolve().parents[3] / "assets" / "packs" / "tier1_asphalt"
"""The Tier 1 asphalt pack in the repository checkout (docs/DECISIONS.md)."""
LICENCE_FOLDER = "LICENSES"
"""Folder of the output package that receives each pack's licence file."""

SHADER = "ksPerPixelMultiMap_NMDetail"
"""The road's shader: stock AC1, detail texture over a per-texel diffuse."""
STOCK_SHADERS = frozenset(
    {"ksPerPixel", "ksPerPixelAT", "ksPerPixelNM", "ksPerPixelMultiMap", SHADER, "ksTree",
     "ksMultilayer", "ksMultilayer_fresnel_nm", "ksPerPixelAlpha", "ksPerPixelReflection"}
)  # fmt: skip
"""Stock shaders the output check accepts on the polished road."""
MATERIAL_NAME = "polish_road"
"""Name of the road material added to the kn5."""
TEXTURE_KIND = 1
"""Texture record type the editor writes for every DDS."""
TEXTURE_NAMES = {
    "txDiffuse": "polish_road_ao.dds",
    "txNormal": "polish_flat_nm.dds",
    "txMaps": "polish_road_maps.dds",
    "txDetail": "polish_asphalt.dds",
    "txNormalDetail": "polish_asphalt_nm.dds",
}
"""Embedded texture name per sampler (prefixed so they never meet the editor's names)."""
SAMPLER_ORDER = ("txDiffuse", "txNormal", "txMaps", "txDetail", "txNormalDetail")
"""Samplers in slot order, as the editor's run-off material numbers them."""
PACK_ROLES = {"txDetail": "detail", "txNormalDetail": "detailNormal"}
"""Which style-pack texture fills each detail sampler."""
PROPERTIES = {
    "ksAmbient": 0.6,
    "ksDiffuse": 0.6,
    "ksSpecular": 0.1,
    "ksSpecularEXP": 10.0,
    "ksEmissive": 0.0,
    "ksAlphaRef": 0.0,
    "useDetail": 1.0,
    "detailNormalBlend": 1.0,
}
"""Shader settings: the editor's road lighting values, with the detail fully on."""
FLAT_NORMAL = (128, 128, 255)
"""A normal map texel pointing straight out of the surface."""
FLAT_MAPS = (255, 255, 0)
"""Maps texel: full specular and gloss, no reflection (as the editor's run-off)."""
FLAT_SIDE = 4
"""Side of a flat fill: one compression block."""


@dataclass(frozen=True)
class RoadLook:
    """What the road is drawn with: the style pack and, after a bake, the AO image.

    `ao` is uint8 (ATLAS_PX, ATLAS_PX), top row first, in the atlas's UV layout; None
    means no bake, and the road's diffuse is neutral white.
    """

    pack: StylePack
    ao: np.ndarray | None = None


def default_look() -> RoadLook:
    """The Tier 1 asphalt pack with no baked AO. Raises ValueError if the pack is broken."""
    return RoadLook(load_pack(DEFAULT_PACK))


def licence_files(look: RoadLook) -> dict[str, bytes]:
    """Package-relative path and bytes of each licence the road's textures need."""
    path = f"{LICENCE_FOLDER}/{look.pack.name}.txt"
    return {path: look.pack.licence_text.encode("utf-8")}


def ao_texture(ao: np.ndarray | None) -> bytes:
    """The diffuse DDS (BC3): AO in RGB, alpha 0 so the detail shows fully.

    Raises ValueError when `ao` is not uint8 (ATLAS_PX, ATLAS_PX).
    """
    if ao is None:
        grey = np.full((FLAT_SIDE, FLAT_SIDE), 255, dtype=np.uint8)
    elif ao.dtype != np.uint8 or ao.shape != (ATLAS_PX, ATLAS_PX):
        raise ValueError(f"AO must be uint8 ({ATLAS_PX}, {ATLAS_PX}), got {ao.dtype} {ao.shape}")
    else:
        grey = ao
    rgba = np.zeros((*grey.shape, 4), dtype=np.uint8)
    rgba[:, :, :3] = grey[:, :, None]
    return encode_dds(rgba, "BC3")


def flat_texture(colour: tuple[int, int, int]) -> bytes:
    """A one-block BC1 DDS of a single colour."""
    return encode_dds(np.full((FLAT_SIDE, FLAT_SIDE, 3), colour, dtype=np.uint8), "BC1")


def road_textures(look: RoadLook) -> list[Texture]:
    """The road's five textures in sampler order, named as in `TEXTURE_NAMES`."""
    data = {
        "txDiffuse": ao_texture(look.ao),
        "txNormal": flat_texture(FLAT_NORMAL),
        "txMaps": flat_texture(FLAT_MAPS),
    }
    for sampler, role in PACK_ROLES.items():
        data[sampler] = look.pack.textures[role].data
    return [Texture(TEXTURE_KIND, TEXTURE_NAMES[s], data[s]) for s in SAMPLER_ORDER]


def road_material(atlas: RoadAtlas) -> Material:
    """The road material, its detail repeating every tile of the atlas."""
    properties = dict(PROPERTIES) | {"detailUVMultiplier": atlas.detail_multiplier}
    return Material(
        name=MATERIAL_NAME,
        shader=SHADER,
        blend_mode=0,
        alpha_tested=False,
        depth_mode=0,
        properties=properties,
        samplers={s: TEXTURE_NAMES[s] for s in SAMPLER_ORDER},
        sampler_slots={s: slot for slot, s in enumerate(SAMPLER_ORDER)},
    )
