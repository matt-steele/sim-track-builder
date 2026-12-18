"""What plants do to the ground's colour: dark forest floor under trees, lively meadows and verges.

The ground's layer scans carry the texture; this module shapes the macro colour and
the layer mask from land cover alone, so it adds no geometry and no samplers (the
material and its draw cost stay as they were). From the air and from the car, a
spruce stand's floor is dark brown needle litter with green moss in patches, darker
the deeper it lies in the stand; a meadow is not one green but lush and straw
patches; the grass beside the road is mown fresher and brighter than the field
beyond. Each is a multiplier of the macro colour, eased in by a 0..1 strength field
laid in world metres so both texture frames agree at the seam.

The region's pack sets the numbers (`pack.json`, key "flora"); a pack without the
key changes nothing.
"""

from __future__ import annotations

from collections.abc import Mapping
from dataclasses import dataclass
from typing import Any

import numpy as np

from stb_plus.terrain.cover import LandCoverMap
from stb_plus.terrain.heights import smoothstep
from stb_plus.terrain.noise import fbm
from stb_plus.terrain.paint import MacroFrame
from stb_plus.terrain.relief import box_mean, upsample
from stb_plus.terrain.weathering import NO_TONE, Tone, tone_mix, warped_patches

Grid = tuple[MacroFrame, int]
"""A texture frame and its side in texels: the grid a field is laid over."""

TREE_CLASS = 10
"""WorldCover code of tree cover."""
MEADOW_CLASSES = (30, 40, 90)
"""WorldCover codes of grassland, cropland and herbaceous wetland."""
COARSE_FACTOR = 4
"""Cover is worked out at the texture's side divided by this, then enlarged."""
EDGE_BLUR_M = 5.0
"""Radius of the box blur that softens a stand's edge, metres."""
DEEP_BLUR_M = 40.0
"""Radius of the wider blur that measures how deep inside a stand a place is, metres."""
LITTER_WAVELENGTHS_M = (11.0, 4.0)
"""Feature sizes of the needle litter's brightness noise, metres."""
SEED_OFFSET = 7000
"""Seed offset of the flora's noise, apart from the other fields."""
MOSS_SEED = 1
"""Offset (from `SEED_OFFSET`) of the moss patches; the meadow's use the next one."""
MEADOW_SEED = 2
"""Offset (from `SEED_OFFSET`) of the meadow's lush and straw patches."""
MEADOW_COVER = 0.3
"""Share of a meadow that is lush; as much again is straw."""
TONE_KEYS = ("floorTone", "mossTone", "lushTone", "strawTone", "vergeTone")
"""Manifest keys of `FloraLook`'s tones, in field order."""


@dataclass(frozen=True)
class FloraLook:
    """What plants do to the ground colour, for one region.

    Attributes:
        canopy_shade: brightness multiplier on the floor at a stand's edge (1: no shade).
        deep_shade: the same deep inside a stand.
        litter: share the needle litter's noise darkens or lightens the floor by.
        floor_tone: macro multipliers of the floor under trees (brown litter).
        moss_tone: macro multipliers where moss grows on the floor.
        moss_cover: share of the floor that is moss, 0..1.
        lush_tone: macro multipliers of a meadow's lush patches.
        straw_tone: macro multipliers of a meadow's dry patches.
        verge_tone: macro multipliers of the mown grass beside the road.
        forest_weight: weight added to the scrub layer under trees (the mask sums to about 1).

    """

    canopy_shade: float = 1.0
    deep_shade: float = 1.0
    litter: float = 0.0
    floor_tone: Tone = NO_TONE
    moss_tone: Tone = NO_TONE
    moss_cover: float = 0.0
    lush_tone: Tone = NO_TONE
    straw_tone: Tone = NO_TONE
    verge_tone: Tone = NO_TONE
    forest_weight: float = 0.0


def flora_look(manifest: Mapping[str, Any] | None) -> FloraLook:
    """The `FloraLook` a pack manifest's "flora" block describes; no effect without one.

    Raises ValueError for a tone without three multipliers or a share outside 0..1.
    """
    if not manifest:
        return FloraLook()
    tones = [tuple(float(v) for v in manifest.get(key, NO_TONE)) for key in TONE_KEYS]
    if any(len(tone) != len(NO_TONE) for tone in tones):
        raise ValueError("every flora tone needs three multipliers (r, g, b)")
    shares = [float(manifest.get(key, 0.0)) for key in ("litter", "mossCover")]
    shades = [float(manifest.get(key, 1.0)) for key in ("canopyShade", "deepShade")]
    if not all(0.0 <= v <= 1.0 for v in (*shares, *shades)):
        raise ValueError("flora shares and shades must be in 0..1")
    floor, moss, lush, straw, verge = ((t[0], t[1], t[2]) for t in tones)
    return FloraLook(
        shades[0], shades[1], shares[0], floor, moss, shares[1], lush, straw, verge,
        float(manifest.get("forestWeight", 0.0)),
    )  # fmt: skip


def class_share(
    cover: LandCoverMap, codes: tuple[int, ...], grid: Grid, blur_m: float
) -> np.ndarray:
    """(side, side) 0..1 share of land of the class `codes` round each texel, blurred `blur_m`.

    Worked out at a quarter of the side and enlarged smoothly; zeros without cover data.
    """
    frame, side = grid
    coarse = max(1, side // COARSE_FACTOR)
    x, z = frame.texel_centres(coarse)
    share = np.isin(cover.classes_at(x, z), codes).astype(np.float64)
    radius = max(1, round(blur_m * coarse / frame.size_m))
    for _ in range(2):
        share = box_mean(share, radius)
    while share.shape[0] < side:
        share = upsample(share)
    return np.asarray(share[:side, :side])


def canopy(cover: LandCoverMap, grid: Grid) -> tuple[np.ndarray, np.ndarray]:
    """(side, side) tree-cover share and how deep inside a stand each texel lies, both 0..1."""
    edge = class_share(cover, (TREE_CLASS,), grid, EDGE_BLUR_M)
    deep = class_share(cover, (TREE_CLASS,), grid, DEEP_BLUR_M)
    return edge, smoothstep((deep - 0.5) * 2.0) * edge


def forest_tone(look: FloraLook, cover: LandCoverMap, grid: Grid, seed: int) -> np.ndarray:
    """(side, side, 3) macro multipliers of the forest floor: litter, moss and canopy shade."""
    frame, side = grid
    # Step 1: how much tree cover, and how deep in the stand, each texel has.
    edge, deep = canopy(cover, grid)
    seed += SEED_OFFSET
    # Step 2: brown litter, broken by noise, with moss in warped patches.
    xs, zs = frame.texel_axes(side)
    litter = 1.0 + look.litter * fbm(xs, zs, LITTER_WAVELENGTHS_M, seed)
    moss = warped_patches(frame, side, look.moss_cover, seed + MOSS_SEED) * edge
    parts = [(edge, look.floor_tone), (moss, look.moss_tone)]
    # Step 3: shade by the canopy, more deep inside the stand.
    shade = 1.0 - edge * (1.0 - look.canopy_shade) - deep * (look.canopy_shade - look.deep_shade)
    return np.asarray(tone_mix(parts) * (litter * shade)[..., None])


def meadow_tone(look: FloraLook, cover: LandCoverMap, grid: Grid, seed: int) -> np.ndarray:
    """(side, side, 3) macro multipliers of the meadows: lush patches, straw patches."""
    frame, side = grid
    # Step 1: where the meadows are, softly.
    meadow = class_share(cover, MEADOW_CLASSES, grid, EDGE_BLUR_M)
    seed += SEED_OFFSET + MEADOW_SEED
    # Step 2: two independent patch fields, lush and straw, each inside the meadows.
    lush = warped_patches(frame, side, MEADOW_COVER, seed) * meadow
    straw = warped_patches(frame, side, MEADOW_COVER, seed + 10) * meadow * (1.0 - lush)
    return tone_mix([(lush, look.lush_tone), (straw, look.straw_tone)])
