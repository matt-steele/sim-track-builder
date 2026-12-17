"""Painted lines in the road's wear maps: drawn from `markings`, then worn like real paint.

The road's stock shader (`ksPerPixelMultiMap_NMDetail`) multiplies its diffuse by the
asphalt detail where the diffuse's alpha is 0 and draws the diffuse as it is where
the alpha is 1. Paint therefore goes in the alpha: a painted texel draws its own
colour instead of a multiplier, so a white line can be white over dark asphalt. The
alpha stops at `PAINT_ALPHA`, so the asphalt's grain still shows through the paint,
as it does through a real line.

Wear, per texel of paint:

- chips: paint flakes off in irregular blobs (fractal noise against a threshold),
  more where tyres run over it: the rubber layer, laid by the racing line, wears
  lines away at apexes and exits; pinholes speckle even fresh paint;
- rubber over paint: what the tyres leave darkens the paint that remains;
- grime: broad dirty patches, so no two metres of line are the same white;
- sealed cracks cut through the paint (the overband goes on after the line).

Paint stands a little proud of the asphalt (normal map) and is a touch glossier
(maps); both follow what is left after the wear.
"""

from __future__ import annotations

import numpy as np

from stb_plus.build.markings import Markings, Stripe
from stb_plus.build.wear_noise import NoiseSpec, cell_random, fbm
from stb_plus.build.wear_paint import Block, coverage

PAINT_RGB = (0.86, 0.86, 0.83)
"""Colour of clean white road paint as it should draw (a little off white)."""
PAINT_ALPHA = 0.85
"""Diffuse alpha of full paint: the rest lets the asphalt grain through."""
DETAIL_MEAN = 90.0 / 255.0
"""Mean brightness of the asphalt detail (the style pack is levelled to 90)."""
AGE_WEAR = 0.12
"""Wear every line has from weather and time alone (0: fresh, 1: gone)."""
TRAFFIC_WEAR = 0.7
"""Extra wear where the racing line's rubber is full."""
CHIP_NOISE = NoiseSpec(0.16, 211, octaves=4)
"""The blobs paint flakes off in."""
CHIP_SOFT = 0.06
"""Softness of a chip's edge, in noise units."""
PINHOLE = (0.06, 0.012)
"""Pinholes: cell size (metres) and share of cells missing their paint."""
GRIME_NOISE = NoiseSpec(1.8, 223, octaves=3)
"""Broad dirty patches on the paint."""
GRIME_AMPLITUDE = 0.07
"""How much grime darkens or lightens the paint."""
RUBBER_ON_PAINT = 0.75
"""How much full rubber (or a full tyre mark) darkens the paint under it."""
DUST_COLOUR = (0.45, 0.41, 0.35)
"""Colour the edge dust draws as on paint (the asphalt's dust tone)."""
DUST_ON_PAINT = 0.4
"""How far full dust pulls the paint towards `DUST_COLOUR`."""
LAUNCH_STRENGTH = 0.5
"""Darkening of a launch streak at the rear tyre, fading to nothing at its far end."""
LAUNCH_BREAKUP = NoiseSpec(0.4, 229, octaves=2)
"""Makes a launch streak patchy, as rubber goes down in bursts of wheelspin."""


def stripe_coverage(block: Block, stripe: Stripe, shift: float) -> tuple[slice, np.ndarray]:
    """The block rows `stripe` (moved `shift` along) touches, and its coverage there."""
    # Step 1: the rows, and the stripe's middle and half length along the road.
    s0, s1 = stripe.s0 + shift, stripe.s1 + shift
    band = block.rows(s0 - block.texel_m, s1 + block.texel_m)
    s, x, width = block.s[band], block.x[band], block.width[band]
    along = coverage(np.abs(s - (s0 + s1) / 2.0), (s1 - s0) / 2.0, block.texel_m)
    # Step 2: across, from the chosen edge, with an open end stopping just past the far edge.
    from_edge = width - x if stripe.from_left else x
    x1 = np.minimum(stripe.x1, width + block.texel_m)
    across = coverage(
        np.abs(from_edge - (stripe.x0 + x1) / 2.0), (x1 - stripe.x0) / 2.0, block.texel_m
    )
    cover = along * across
    # Step 3: dashes, each a stripe of its own along the road.
    if stripe.dash is not None:
        on, off = stripe.dash
        local = np.mod(s - s0, on + off)
        cover = cover * coverage(np.abs(local - on / 2.0), on / 2.0, block.texel_m)
    return band, cover


def shifts(lap_m: float) -> tuple[float, ...]:
    """Where a stripe is drawn along the road: once, or also a lap earlier and later."""
    return (0.0, -lap_m, lap_m) if lap_m > 0 else (0.0,)


def paint_stripes(block: Block, markings: Markings, out: dict[str, np.ndarray]) -> None:
    """The stripes into `out["paint"]`, and the launch streaks into `out["marks"]`."""
    for stripe in markings.stripes:
        for shift in shifts(markings.lap_m):
            band, cover = stripe_coverage(block, stripe, shift)
            if cover.size:
                out["paint"][band] = np.maximum(out["paint"][band], cover)
    for launch in markings.launches:
        streak = launch.stripe
        for shift in shifts(markings.lap_m):
            band, cover = stripe_coverage(block, streak, shift)
            if not cover.size:
                continue
            # why: a launch lays most rubber where the tyre first spins, at the rear.
            gone = np.abs(block.s[band] - launch.rear - shift) / (streak.s1 - streak.s0)
            fade = np.clip(1.0 - gone, 0.0, 1.0)
            breakup = 0.6 + 0.4 * fbm(block.s[band], block.x[band], LAUNCH_BREAKUP)
            darkening = cover * fade * breakup * LAUNCH_STRENGTH
            out["marks"][band] = np.maximum(out["marks"][band], darkening)


def paint_wear(block: Block, out: dict[str, np.ndarray]) -> np.ndarray:
    """The share of paint left on each texel (0 to 1), after chips, pinholes and sealant."""
    # Step 1: how worn each texel is: age everywhere, traffic where the rubber is.
    wear = AGE_WEAR + TRAFFIC_WEAR * np.clip(out["rubber"] + out["marks"], 0.0, 1.0)
    # Step 2: chips where the noise falls below the wear; noise is about [-1, 1].
    noise = fbm(block.s, block.x, CHIP_NOISE) * 0.5 + 0.5
    intact = np.clip((noise - wear) / CHIP_SOFT + 0.5, 0.0, 1.0)
    cell, share = PINHOLE
    intact = intact * (cell_random(block.s, block.x, cell, 227) >= share)
    return np.asarray(out["paint"] * intact * (1.0 - out["sealant"]))


def paint_texels(block: Block, out: dict[str, np.ndarray]) -> np.ndarray:
    """The colour of paint per texel, (rows, cols, 3), in the asphalt colour's units.

    Those units are the wear colour before `NEUTRAL`: a multiplier of the detail where
    the alpha is 0, so paint (drawn through the alpha) is divided by the blend that
    the shader applies to a fully painted texel.
    """
    # Step 1: grimy paint, darkened by the rubber and tyre marks over it.
    grime = 1.0 + GRIME_AMPLITUDE * fbm(block.s, block.x, GRIME_NOISE)
    dirt = np.clip(out["rubber"] + out["marks"], 0.0, 1.0)
    value = (grime * (1.0 - RUBBER_ON_PAINT * dirt))[..., None] * np.asarray(PAINT_RGB)
    # Step 2: dust settles on it too, then the shader's blend is divided out.
    dust = (DUST_ON_PAINT * out["dust"])[..., None]
    value = value * (1.0 - dust) + np.asarray(DUST_COLOUR) * dust
    return np.asarray(value / ((1.0 - PAINT_ALPHA) * DETAIL_MEAN + PAINT_ALPHA))


def with_paint(
    texels: np.ndarray, paint: np.ndarray, out: dict[str, np.ndarray]
) -> tuple[np.ndarray, np.ndarray]:
    """(texels, alpha): the asphalt colour `texels` mixed with the `paint` colour.

    Both are (rows, cols, 3) in the same units; `out["painted"]` is the share of paint
    left on each texel, and the alpha is that share of `PAINT_ALPHA`.
    """
    share = out["painted"][..., None]
    return texels * (1.0 - share) + paint * share, out["painted"] * PAINT_ALPHA
