"""How landforms colour the ground: wash beds and banks, rocky faces, crests, hollows, patches.

`landform.Landform` says where the washes, steep faces, crests and hollows are;
this module says what each does to the ground's macro colour and layer mask, by
the region's `LandformLook` (from the ground pack's `pack.json`, key "landform"):
a desert's wash beds are pale sand with darker scrub lining the banks and its
steep faces dark with rock varnish; a temperate valley's streams are damp and
dark, its crests dry. Patches (a desert's gravel pavements, a meadow's lusher
spots) are noise whose coordinates are pushed about by more noise (domain
warping), so their outlines wander like real ones instead of being round blobs,
with edges a few metres soft rather than tens.

Every field is laid in world metres, so both texture frames (the editor's ground
and the terrain) read the same washes and patches across the seam.
"""

from __future__ import annotations

from collections.abc import Mapping
from dataclasses import dataclass
from typing import Any

import numpy as np

from stb_plus.terrain.cover import LAYERS
from stb_plus.terrain.heights import smoothstep
from stb_plus.terrain.landform import Landform
from stb_plus.terrain.noise import fbm
from stb_plus.terrain.paint import MacroFrame
from stb_plus.terrain.relief import box_mean, sample_grid
from stb_plus.terrain.rills import rills

Tone = tuple[float, float, float]
"""(r, g, b) multipliers of the macro colour; (1, 1, 1) leaves it as it is."""

STEEP_FROM = 0.35
"""Slope (rise over run) at which faces start to show rock."""
STEEP_SPAN = 0.35
"""Slope range over which faces go from no rock to full rock."""
CONVEXITY_SPAN = 0.06
"""Height above (below) the surroundings per metre of radius that counts as a full
crest (hollow)."""
BANK_RADIUS_M = 9.0
"""How far a wash's banks reach beyond its bed, metres."""
BANK_GAIN = 2.5
"""Gain on how much more wash lies round a texel than in it, which marks the banks."""
WASH_WEIGHT = 1.6
"""Weight added to the wash layer at a full-strength wash bed (land layers sum to about 1)."""
ROCK_WEIGHT = 1.4
"""Weight added to the rock layer on a full-steep face."""
PATCH_WAVELENGTHS_M = (220.0, 70.0, 22.0)
"""Feature sizes of the patches' noise, coarsest first, metres."""
WARP_WAVELENGTHS_M = (120.0, 40.0)
"""Feature sizes of the noise that pushes the patches' coordinates about, metres."""
WARP_M = 25.0
"""Farthest the warp pushes a patch's coordinates, metres."""
PATCH_SOFTNESS = 0.3
"""Noise range over which a patch's edge fades, so it is a few metres soft."""
PATCH_SEED = 4000
"""Seed offset of the patches and their warp, apart from the other noise."""
NO_TONE: Tone = (1.0, 1.0, 1.0)
"""A tone that changes nothing."""


@dataclass(frozen=True)
class LandformLook:
    """What each landform does to the ground, for one region.

    Attributes:
        wash_tone: macro multipliers in a full-strength wash bed.
        bank_tone: macro multipliers along a wash's banks.
        rock_tone: macro multipliers on a full-steep face.
        crest_tone: macro multipliers on a full crest.
        hollow_tone: macro multipliers in a full hollow.
        patch_tone: macro multipliers inside a patch.
        patch_cover: share of the ground the patches cover, 0..1.
        wash_layer: the layer (`cover.LAYERS`) wash beds draw more of.
        rock_layer: the layer steep faces draw more of.
        rill_shade: share the macro darkens by in a full-depth rill groove.

    """

    wash_tone: Tone = NO_TONE
    bank_tone: Tone = NO_TONE
    rock_tone: Tone = NO_TONE
    crest_tone: Tone = NO_TONE
    hollow_tone: Tone = NO_TONE
    patch_tone: Tone = NO_TONE
    patch_cover: float = 0.0
    wash_layer: str = "grass"
    rock_layer: str = "bare"
    rill_shade: float = 0.0


TONE_KEYS = ("washTone", "bankTone", "rockTone", "crestTone", "hollowTone", "patchTone")
"""Manifest keys of `LandformLook`'s tones, in field order."""


def landform_look(manifest: Mapping[str, Any] | None) -> LandformLook:
    """The `LandformLook` a pack manifest's "landform" block describes; no effect without one.

    Raises ValueError for a layer that is not a land layer or a cover outside 0..1.
    """
    if not manifest:
        return LandformLook()
    tones = [tuple(float(v) for v in manifest.get(key, NO_TONE)) for key in TONE_KEYS]
    if any(len(tone) != len(NO_TONE) for tone in tones):
        raise ValueError("every landform tone needs three multipliers (r, g, b)")
    cover = float(manifest.get("patchCover", 0.0))
    shade = float(manifest.get("rillShade", 0.0))
    wash, rock = str(manifest.get("washLayer", "grass")), str(manifest.get("rockLayer", "bare"))
    if not (0.0 <= cover <= 1.0 and 0.0 <= shade <= 1.0) or {wash, rock} - set(LAYERS[1:]):
        raise ValueError(f"landform needs cover and shade in 0..1, layers from {LAYERS[1:]}")
    wash_tone, bank_tone, rock_tone, crest_tone, hollow_tone, patch_tone = (
        (tone[0], tone[1], tone[2]) for tone in tones
    )
    return LandformLook(
        wash_tone, bank_tone, rock_tone, crest_tone, hollow_tone, patch_tone,
        cover, wash, rock, shade,
    )  # fmt: skip


def warped_patches(frame: MacroFrame, side: int, cover: float, seed: int) -> np.ndarray:
    """(side, side) 0..1 strength of the patches over `frame`: domain-warped noise, thresholded.

    About `cover` of the ground is inside a patch; none when `cover` is 0.
    """
    if cover <= 0.0:
        return np.zeros((side, side))
    xs, zs = frame.texel_axes(side)
    seed += PATCH_SEED
    # Step 1: a warp field pushes each texel's lookup point about.
    dx = WARP_M * fbm(xs, zs, WARP_WAVELENGTHS_M, seed + 1)
    dz = WARP_M * fbm(xs, zs, WARP_WAVELENGTHS_M, seed + 2)
    # Step 2: the noise on a frame grown by the warp, read at the pushed points.
    margin = 2.0 * WARP_M
    grown = MacroFrame(frame.x0 - margin, frame.z0 - margin, frame.size_m + 2.0 * margin)
    gx, gz = grown.texel_axes(side)
    noise = fbm(gx, gz, PATCH_WAVELENGTHS_M, seed)
    x, z = np.meshgrid(xs, zs)
    warped = sample_grid(noise, grown, x + dx, z + dz)
    # Step 3: threshold at the level that leaves `cover` of the ground inside.
    level = float(np.quantile(noise, 1.0 - cover))
    return smoothstep((warped - level) / PATCH_SOFTNESS)


def tone_mix(parts: list[tuple[np.ndarray, Tone]]) -> np.ndarray:
    """(rows, cols, 3) product of each tone eased in by its 0..1 strength field."""
    out = np.ones((*parts[0][0].shape, 3))
    for strength, tone in parts:
        out *= 1.0 + strength[..., None] * (np.asarray(tone) - 1.0)
    return out


@dataclass(frozen=True)
class Strengths:
    """0..1 strength of each landform over one texture frame.

    Attributes:
        wash: wash beds.
        bank: wash banks (just beyond the beds).
        rock: steep faces.
        crest: crests.
        hollow: hollows.
        rill: rill grooves down the fall line.

    """

    wash: np.ndarray
    bank: np.ndarray
    rock: np.ndarray
    crest: np.ndarray
    hollow: np.ndarray
    rill: np.ndarray


def strengths(landform: Landform, frame: MacroFrame, side: int, seed: int | None = 0) -> Strengths:
    """Each landform's strength over a `side` texture of `frame`.

    `seed` varies the rills; None leaves them out (zeros), for the mask, which has no
    use for them and they are the costliest part.
    """
    x, z = frame.texel_centres(side)
    wash = landform.at("washes", x, z)
    radius = max(1, round(BANK_RADIUS_M * side / frame.size_m))
    bank = np.clip(BANK_GAIN * (box_mean(wash, radius) - wash), 0.0, 1.0)
    rock = smoothstep((landform.at("slope", x, z) - STEEP_FROM) / STEEP_SPAN)
    convexity = landform.at("convexity", x, z) / CONVEXITY_SPAN
    crest, hollow = np.clip(convexity, 0, 1), np.clip(-convexity, 0, 1)
    rill = np.zeros((side, side)) if seed is None else rills(landform, frame, side, seed)
    return Strengths(wash, bank, rock, crest, hollow, rill)


def weathered_tone(look: LandformLook, found: Strengths, patches: np.ndarray) -> np.ndarray:
    """(side, side, 3) macro multipliers from the landforms' `found` strengths and `patches`."""
    return tone_mix([
        (found.hollow, look.hollow_tone), (found.crest, look.crest_tone),
        (patches * (1.0 - found.wash), look.patch_tone), (found.rock, look.rock_tone),
        (found.rill * (1.0 - found.wash), (1.0 - look.rill_shade,) * 3),
        (found.bank, look.bank_tone), (found.wash, look.wash_tone),
    ])  # fmt: skip


def weathered_weights(look: LandformLook, found: Strengths, weights: np.ndarray) -> np.ndarray:
    """`weights` (side, side, 4) with more of the wash layer in beds and rock on steep faces."""
    out = np.array(weights, dtype=np.float64)
    out[..., LAYERS.index(look.wash_layer)] += WASH_WEIGHT * found.wash
    out[..., LAYERS.index(look.rock_layer)] += ROCK_WEIGHT * found.rock
    return out
