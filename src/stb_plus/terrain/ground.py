"""The ground's look as fields over the plan: which layer shows where, and its macro colour.

AC1's stock multilayer shader draws `macro x (mask-weighted detail layers) x
magicMult`. The detail layers are the region's scans, tiled at their real size; on
their own they repeat every few metres and a hillside turns into wallpaper. Three
things break that up here, all laid in world metres so every texture frame that
samples them (the editor's ground and the terrain) agrees at the seam:

- the layer mask: land cover decides the main layer (with the region's near layer
  mixed in on and round the editor's ground), and noise patches of every
  other layer (tens of metres across) mix into it, so the scans' different tile
  sizes and tones never line up into one repeat;
- the macro colour: a few octaves of brightness and warm/cool noise, from metres
  to hundreds of metres, as soil, moisture and sun bleaching vary;
- ambient occlusion from the ground's relief (`relief.Relief`), darkening hollows
  and the feet of slopes;
- landforms (`landform.Landform`, painted by `weathering`): wash beds and banks,
  rocky steep faces, crests, hollows and warped patches, so the colour follows the
  shape of the land as it does from the air.
"""

from __future__ import annotations

from dataclasses import dataclass, field

import numpy as np

from stb_plus.terrain.cover import LAYERS, LandCoverMap, layer_index
from stb_plus.terrain.flora import FloraLook, canopy, forest_tone, meadow_tone
from stb_plus.terrain.heights import smoothstep
from stb_plus.terrain.landform import Landform
from stb_plus.terrain.noise import fbm
from stb_plus.terrain.paint import MacroFrame, outside_distance
from stb_plus.terrain.relief import Relief, box_mean, upsample
from stb_plus.terrain.verge import VERGE_SHADE, VERGE_WEIGHT, Verges, verge_strength
from stb_plus.terrain.weathering import (
    LandformLook,
    strengths,
    warped_patches,
    weathered_tone,
    weathered_weights,
)

NEAR_SHARE = 0.6
"""Weight of the near layer on the editor's ground; land cover shares the rest."""
NEAR_FADE_M = 300.0
"""Distance beyond the editor's ground over which the near layer fades out, metres."""
COARSE_FACTOR = 4
"""Land cover is worked out at the mask's side divided by this, then enlarged."""
LAND_BLUR_M = 6.0
"""Radius of each of the two box blurs that soften land-cover edges, metres."""
PATCH_WAVELENGTHS_M = (60.0, 20.0, 7.0)
"""Feature sizes of the noise that places each layer's patches, metres."""
PATCH_THRESHOLD = 0.25
"""Noise level above which a patch starts (about an eighth of the ground per layer)."""
PATCH_SOFTNESS = 0.12
"""Noise range over which a patch fades in: short, so patches have crisp edges as real ones do."""
PATCH_WEIGHT = 2.0
"""Weight of a full patch next to the land cover's own layer (weight 1): a patch takes over."""
MACRO_MEAN = 0.85
"""Mean macro brightness, leaving room above for the light patches."""
BRIGHTNESS_WAVELENGTHS_M = (400.0, 120.0, 30.0, 8.0)
"""Feature sizes of the macro's brightness noise, coarsest first, metres."""
BRIGHTNESS_AMPLITUDE = 0.18
"""Largest change in macro brightness from the noise, as a share."""
WARMTH_WAVELENGTHS_M = (250.0, 60.0)
"""Feature sizes of the macro's warm/cool noise, metres."""
WARMTH_AMPLITUDE = 0.05
"""Largest shift of red against blue from the warmth noise, as a share."""
BARE = LAYERS.index("bare")
"""Mask channel of the bare layer, which worn road shoulders show."""
SCRUB = LAYERS.index("scrub")
"""Mask channel of the scrub layer, which is the floor under trees."""
MACRO_SEED = 1000
"""Seed offset of the macro's noise, apart from the layer patches' seeds."""


@dataclass(frozen=True)
class GroundField:
    """Everything the ground's mask and macro are sampled from.

    Attributes:
        hull: (h, 2) the editor's ground's anticlockwise convex hull, plan (east, north).
        cover: land-cover classes over the plan.
        relief: heights and ambient light of the ground.
        tint: (r, g, b) multipliers of the macro, the region's overall cast (1, 1, 1: none).
        seed: seed of every noise field, so a track can be varied on purpose.
        verges: the service roads whose shoulders are worn bare, or None.
        landform: the ground's washes, slopes and crests, or None to paint none.
        style: what the landforms do to the ground (the region's).
        flora: what trees, meadows and mown verges do to the ground's colour (the region's).

    """

    hull: np.ndarray = field(repr=False)
    cover: LandCoverMap
    relief: Relief
    tint: tuple[float, float, float] = (1.0, 1.0, 1.0)
    seed: int = 0
    verges: Verges | None = None
    landform: Landform | None = field(default=None, repr=False)
    style: LandformLook = field(default_factory=LandformLook)
    flora: FloraLook = field(default_factory=FloraLook)

    def worn(self, frame: MacroFrame, side: int) -> np.ndarray:
        """(side, side) strength of the worn road shoulders over `frame`; zeros without roads."""
        if self.verges is None:
            return np.zeros((side, side))
        return verge_strength(self.verges, frame, side, self.seed)

    def verge_tone(self, frame: MacroFrame, side: int) -> np.ndarray:
        """(side, side, 3) macro multipliers of the mown grass on and beside the editor's ground."""
        x, z = frame.texel_centres(side)
        near = 1.0 - smoothstep(outside_distance(self.hull, x, z) / NEAR_FADE_M)
        return np.asarray(1.0 + near[..., None] * (np.asarray(self.flora.verge_tone) - 1.0))

    def mask(self, frame: MacroFrame, side: int) -> np.ndarray:
        """uint8 (side, side, 4) layer weights over `frame`, row 0 at v = 0; each sums to 255."""
        weights = base_weights(self, frame, side)
        weights = weights + PATCH_WEIGHT * patches(*frame.texel_axes(side), self.seed)
        if self.landform is not None:
            found = strengths(self.landform, frame, side, None)
            weights = weathered_weights(self.style, found, weights)
        weights[..., SCRUB] += self.flora.forest_weight * canopy(self.cover, (frame, side))[0]
        weights[..., BARE] += VERGE_WEIGHT * self.worn(frame, side)
        weights /= weights.sum(axis=2, keepdims=True)
        return np.asarray(np.clip(np.rint(weights * 255.0), 0, 255).astype(np.uint8))

    def macro(self, frame: MacroFrame, side: int) -> np.ndarray:
        """uint8 (side, side, 3) macro colour over `frame`, row 0 at v = 0."""
        xs, zs = frame.texel_axes(side)
        seed = self.seed + MACRO_SEED
        brightness = 1.0 + BRIGHTNESS_AMPLITUDE * fbm(xs, zs, BRIGHTNESS_WAVELENGTHS_M, seed)
        warmth = WARMTH_AMPLITUDE * fbm(xs, zs, WARMTH_WAVELENGTHS_M, seed + 1)
        x, z = np.meshgrid(xs, zs)
        grey = MACRO_MEAN * brightness * self.relief.light_at(x, z)
        grey *= 1.0 - VERGE_SHADE * self.worn(frame, side)
        rgb = np.stack([grey * (1.0 + warmth), grey, grey * (1.0 - warmth)], axis=2)
        rgb *= np.asarray(self.tint, dtype=np.float64)
        if self.landform is not None:
            found = strengths(self.landform, frame, side, self.seed)
            spots = warped_patches(frame, side, self.style.patch_cover, self.seed)
            rgb *= weathered_tone(self.style, found, spots)
        rgb *= forest_tone(self.flora, self.cover, (frame, side), self.seed)
        rgb *= meadow_tone(self.flora, self.cover, (frame, side), self.seed)
        rgb *= self.verge_tone(frame, side)
        return np.asarray(np.clip(np.rint(rgb * 255.0), 0, 255).astype(np.uint8))


def base_weights(ground: GroundField, frame: MacroFrame, side: int) -> np.ndarray:
    """(side, side, 4) layer weights before the patches: the near layer, then land cover.

    The near layer (`LAYERS[0]`) has `NEAR_SHARE` on the editor's ground and fades out
    over `NEAR_FADE_M` beyond it, so the editor's ground never stands out as a patch
    of its own; the land layers share the rest by class, blurred for soft edges. Land
    cover is worked out at a quarter of the side (its classes are 10 m cells) and
    enlarged smoothly.
    """
    # Step 1: one-hot land layers at a quarter of the side, blurred twice, enlarged.
    coarse = max(1, side // COARSE_FACTOR)
    x, z = frame.texel_centres(coarse)
    layers = np.eye(len(LAYERS))[
        layer_index(ground.cover.classes_at(x, z), ground.cover.unknown_layer)
    ]
    radius = max(1, round(LAND_BLUR_M * coarse / frame.size_m))
    for _ in range(2):
        layers = np.stack([box_mean(layers[..., k], radius) for k in range(len(LAYERS))], axis=2)
    while layers.shape[0] < side:
        layers = upsample(layers)
    # Step 2: the near layer over them, by distance from the editor's ground.
    x, z = frame.texel_centres(side)
    distance = outside_distance(ground.hull, x, z)
    near = NEAR_SHARE * (1.0 - smoothstep(distance / NEAR_FADE_M))
    weights = layers[:side, :side] * (1.0 - near)[..., None]
    weights[..., 0] += near
    return np.asarray(weights)


def patches(xs: np.ndarray, zs: np.ndarray, seed: int) -> np.ndarray:
    """(rows, cols, 4) patch strength of each layer, 0..1, from its own noise field."""
    out = []
    for layer in range(len(LAYERS)):
        noise = fbm(xs, zs, PATCH_WAVELENGTHS_M, seed + layer)
        out.append(smoothstep((noise - PATCH_THRESHOLD) / PATCH_SOFTNESS))
    return np.stack(out, axis=2)
