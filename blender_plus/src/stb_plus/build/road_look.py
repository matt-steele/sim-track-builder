"""The polished road's material and textures: a stock AC shader over the road atlas.

`ksPerPixelMultiMap_NMDetail` is a stock AC1 shader (the editor's own run-off uses
it), so the base package needs no CSP (FR-13). Its diffuse is sampled at the road's
atlas UVs and holds the baked AO, with alpha 0 so the detail texture shows in full;
the detail (the CC0 asphalt from the style pack) is sampled at `uv *
detailUVMultiplier` and multiplies the diffuse. Without a bake the diffuse is a
single white block (neutral AO).

With wear maps (`wear_maps`), the diffuse is the wear colour times the AO (the AO
scaled up to the wear size), the normal texture is the wear's macro normal map and the
maps texture its specular and gloss; the lighting is divided by the wear's `NEUTRAL`
so unworn asphalt draws as it did. The wear's alpha (painted lines) goes in the
diffuse's alpha, where the shader draws the diffuse instead of multiplying the
detail. Without wear, the normal and maps textures are flat fills, one block each
(dev bible: flat fills take one compression block).
"""

from __future__ import annotations

from dataclasses import dataclass, replace
from pathlib import Path
from typing import Any

import numpy as np

from stb_plus.bake.ac_textures import ac_slots
from stb_plus.build.markings import Markings
from stb_plus.budgets.measure import ROAD_AO_TEXTURE, ROAD_MACRO_NORMAL_TEXTURE, ROAD_MAPS_TEXTURE
from stb_plus.build.road import RoadGrid
from stb_plus.build.road_atlas import ATLAS_PX, RoadAtlas, road_atlas
from stb_plus.build.wear_loads import Drive, LoadField
from stb_plus.build.wear_maps import road_wear
from stb_plus.core import (
    Material,
    PackageSource,
    StylePack,
    Texture,
    encode_dds,
    load_pack,
    read_ai,
)
from stb_plus.surface import NEUTRAL, WearMaps

DEFAULT_PACK = Path(__file__).resolve().parents[3] / "assets" / "packs" / "tier1_asphalt"
"""The Tier 1 asphalt pack in the repository checkout (docs/decisions/)."""
FAST_LANE = "ai/fast_lane.ai"
"""The package's racing line, which lays the rubber and tyre marks."""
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
    "txDiffuse": ROAD_AO_TEXTURE,
    "txNormal": ROAD_MACRO_NORMAL_TEXTURE,
    "txMaps": ROAD_MAPS_TEXTURE,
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
LIT_BY_COLOUR = ("ksAmbient", "ksDiffuse")
"""Settings that scale the diffuse colour, divided by `NEUTRAL` when the road has wear."""
FLAT_NORMAL = (128, 128, 255)
"""A normal map texel pointing straight out of the surface."""
FLAT_MAPS = (255, 255, 0)
"""Maps texel: full specular and gloss, no reflection (as the editor's run-off)."""
FLAT_SIDE = 4
"""Side of a flat fill: one compression block."""
NORMAL_DROP_LEVELS = 1
"""Top mip levels left out of the road's wear normal map (T-71). The normal only bends
light by a few levels: on Cholla its half-size level differs from the full one by under
one level on average and by more than 8 on 0.3% of texels. Dropping the top level saves
three quarters of its bytes (8 MiB on Cholla), and every level the GPU samples at a
distance is the same as before. The colour, paint and maps keep their full size."""


@dataclass(frozen=True)
class RoadLook:
    """What the road is drawn with: the style pack, the AO image and the wear maps.

    `ao` is uint8 (ATLAS_PX, ATLAS_PX), top row first, in the atlas's UV layout; None
    means no bake, and the road's diffuse is neutral white. `wear` None means an
    unworn road (flat normal and maps). `baked` holds the road material's node graph
    baked to its slots (uint8 images by sampler, first row v = 0; `txDiffuse` with
    its alpha): when present the textures are these, not composed from `ao` and `wear`.
    `baked` is at the scene's full resolution; `texture_px` is the preset's largest
    side for the kn5 (None: only the loader's), applied when the textures are written.
    """

    pack: StylePack
    ao: np.ndarray | None = None
    wear: WearMaps | None = None
    baked: dict[str, np.ndarray] | None = None
    texture_px: int | None = None


def default_look() -> RoadLook:
    """The Tier 1 asphalt pack with no baked AO. Raises ValueError if the pack is broken."""
    return RoadLook(load_pack(DEFAULT_PACK))


@dataclass(frozen=True)
class WearExtras:
    """What else shapes the road's wear: the painted `markings` and the measured `loads`.

    Either may be None: no painted lines, or loads estimated from the racing line.
    """

    markings: Markings | None = None
    loads: LoadField | None = None


def worn_look(
    look: RoadLook, grid: RoadGrid, source: PackageSource, extras: WearExtras | None = None
) -> RoadLook:
    """`look` with wear maps for the conformed `grid`, driven along the package's racing line.

    A package without `FAST_LANE` gets wear from a line down the middle (no loads).
    `extras` add the painted lines and the editor's measured g-loads (which replace
    the loads estimated from the line). Raises FormatError if the racing line is damaged.
    """
    extras = extras or WearExtras()
    line = read_ai(source.read(FAST_LANE)) if FAST_LANE in source.paths() else None
    atlas = road_atlas(grid, look.pack.textures["detail"].tile_m)
    wear = road_wear(grid, atlas, Drive(line, extras.loads), extras.markings)
    return replace(look, wear=wear)


def wear_report(look: RoadLook) -> dict[str, Any]:
    """What drove the road's rubber, for the export report: `loads` is FR-35's source.

    `racingLine` (the editor's measured g), `aiLine` (estimated from the AI line) or
    `curvature` (guessed from the road's shape: the lowest fidelity), and where the
    rubber really lies in the masks (`wear_check`). Empty for a road without masks.
    """
    layers = look.wear.layers if look.wear is not None else None
    return {} if layers is None else {"loads": layers.source} | layers.report


def licence_files(look: RoadLook) -> dict[str, bytes]:
    """Package-relative path and bytes of each licence the road's textures need."""
    path = f"{LICENCE_FOLDER}/{look.pack.name}.txt"
    return {path: look.pack.licence_text.encode("utf-8")}


def ao_texture(ao: np.ndarray | None, wear: WearMaps | None = None) -> bytes:
    """The diffuse DDS (BC3): AO (times the wear colour) in RGB, the paint in alpha.

    Alpha is 0 (the detail shows in full) except where the wear paints lines.

    Raises ValueError when `ao` is not uint8 (ATLAS_PX, ATLAS_PX).
    """
    # Step 1: the AO, checked; none means no occlusion.
    if ao is not None and (ao.dtype != np.uint8 or ao.shape != (ATLAS_PX, ATLAS_PX)):
        raise ValueError(f"AO must be uint8 ({ATLAS_PX}, {ATLAS_PX}), got {ao.dtype} {ao.shape}")
    side = ATLAS_PX if ao is not None else FLAT_SIDE
    grey = ao if ao is not None else np.full((side, side), 255, dtype=np.uint8)
    # Step 2: with wear, the AO scaled to the wear size multiplies the wear colour.
    if wear is None:
        rgba = np.zeros((side, side, 4), dtype=np.uint8)
        rgba[:, :, :3] = grey[:, :, None]
    else:
        rgba = np.zeros((*wear.colour.shape[:2], 4), dtype=np.uint8)
        rgba[:, :, :3] = wear_diffuse(grey, wear.colour)
        rgba[:, :, 3] = wear.alpha
    return encode_dds(rgba, "BC3")


def wear_diffuse(grey: np.ndarray, colour: np.ndarray) -> np.ndarray:
    """`colour` (n, n, 3) times the AO `grey` (m, m) scaled up to n bilinearly, as uint8."""
    big = upsample(upsample(grey.astype(np.float32), colour.shape[0]).T, colour.shape[1]).T
    shaded = colour.astype(np.float32) * (big / 255.0)[:, :, None]
    return np.asarray(np.rint(shaded), dtype=np.uint8)


def upsample(image: np.ndarray, size: int) -> np.ndarray:
    """`image` rows scaled to `size` by linear steps between texel centres (edges held)."""
    count = image.shape[0]
    centres = np.clip((np.arange(size) + 0.5) * count / size - 0.5, 0.0, count - 1)
    low = np.floor(centres).astype(np.int64)
    high = np.minimum(low + 1, count - 1)
    t = (centres - low)[:, None]
    return np.asarray(image[low] * (1.0 - t) + image[high] * t)


def flat_texture(colour: tuple[int, int, int]) -> bytes:
    """A one-block BC1 DDS of a single colour."""
    return encode_dds(np.full((FLAT_SIDE, FLAT_SIDE, 3), colour, dtype=np.uint8), "BC1")


def road_textures(look: RoadLook) -> list[Texture]:
    """The road's five textures in sampler order, named as in `TEXTURE_NAMES`."""
    data = _baked_textures(look) if look.baked is not None else _composed_textures(look)
    for sampler, role in PACK_ROLES.items():
        data[sampler] = look.pack.textures[role].data
    return [Texture(TEXTURE_KIND, TEXTURE_NAMES[s], data[s]) for s in SAMPLER_ORDER]


def _composed_textures(look: RoadLook) -> dict[str, bytes]:
    """The three atlas textures composed from the AO and the wear maps (no node bake)."""
    if look.wear is None:
        normal, maps = flat_texture(FLAT_NORMAL), flat_texture(FLAT_MAPS)
    else:
        normal = encode_dds(look.wear.normal, "BC1", drop_levels=NORMAL_DROP_LEVELS)
        maps = encode_dds(look.wear.maps, "BC1")
    return {"txDiffuse": ao_texture(look.ao, look.wear), "txNormal": normal, "txMaps": maps}


def _baked_textures(look: RoadLook) -> dict[str, bytes]:
    """The three atlas textures from the baked slots; an unworn road keeps one-block maps."""
    # Step 1: the scene's full-resolution slots, reduced to what the kn5 may hold.
    baked = ac_slots(look.baked, look.texture_px) if look.baked else {}
    diffuse = encode_dds(baked["txDiffuse"], "BC3")
    if look.wear is None:
        return {
            "txDiffuse": diffuse,
            "txNormal": flat_texture(FLAT_NORMAL),
            "txMaps": flat_texture(FLAT_MAPS),
        }
    normal = encode_dds(baked["txNormal"], "BC1", drop_levels=NORMAL_DROP_LEVELS)
    return {"txDiffuse": diffuse, "txNormal": normal, "txMaps": encode_dds(baked["txMaps"], "BC1")}


def road_material(atlas: RoadAtlas, worn: bool = False) -> Material:
    """The road material, its detail repeating every tile of the atlas.

    `worn` divides the colour lighting by the wear's `NEUTRAL`, so a neutral wear
    texel draws the asphalt exactly as the unworn road.
    """
    properties = dict(PROPERTIES) | {"detailUVMultiplier": atlas.detail_multiplier}
    if worn:
        properties |= {name: PROPERTIES[name] / NEUTRAL for name in LIT_BY_COLOUR}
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
