"""Ground stamps: what every rock, plant, prop and barrier does to the ground it stands on.

Objects dropped on a ground that ignores them read as peppered on. Real ground answers
whatever stands on it: it is darker in the contact shade at an object's foot, it
gathers debris round it (scree skirts round rocks, needle litter and moss round
trunks, blown grit against barriers) and it takes on the object's colour nearby. Each
object kind leaves a stamp here, written into the ground's layer mask and macro colour:

- contact: the macro darkened under and just round the object (by area, not by any
  light direction, so the game's sun still lights it at every hour);
- ring: a wider halo where the mask leans to the kind's debris layer and the macro
  takes its tint. Every object, however small against a texel, rings in full at its
  own texel, fading over the kind's spread (debris gathers round a rock whatever the
  texture's resolution). Its edge is frayed by noise and kept crisp, so skirts and
  litter patches read as irregular patches rather than soft round blobs.

Footprints are plan points (kn5 x, z) where an object meets the ground, by kind. They
are marked on a fine grid (`CELL_M`) and counted per texel, so a texel's coverage is
the share of it the objects really cover, whatever the texture's resolution, then
spread by Gaussians laid in metres, so both texture frames agree at the seam. The
region's pack sets the numbers (`pack.json`, key "stamps", one block per kind); kinds
without a block leave no stamp.
"""

from __future__ import annotations

from collections.abc import Mapping
from dataclasses import dataclass
from typing import Any

import numpy as np

from stb_plus.terrain.cover import LAYERS
from stb_plus.terrain.heights import smoothstep
from stb_plus.terrain.noise import fbm
from stb_plus.terrain.paint import MacroFrame

CELL_M = 0.25
"""Side of the fine grid footprints are marked on, metres."""
MIN_SIGMA_PX = 0.5
"""Smallest Gaussian spread, texels: below it a stamp stays in its own texel."""
CONTACT_GAIN = 2.0
"""Spread coverage is multiplied by this, so a fully covered texel's edge is in full shade."""
RAGGED_WAVELENGTHS_M = (9.0, 3.5)
"""Feature sizes of the noise that frays the debris rings' edges, metres."""
RAGGED = 0.8
"""How far that noise pushes a ring's strength up or down, as a share."""
RING_EDGE = (0.3, 0.4)
"""(start, width) of the frayed ring strength over which a ring fades in: a crisp edge."""
STAMP_SEED = 9000
"""Seed of the rings' noise, apart from the other fields."""
PAD_SIGMAS = 4.0
"""Margin round a frame, in spreads, inside which footprints still stamp it and the
Fourier blur's wrap-around is cropped away (a Gaussian is nil past four sigmas)."""
PEAK_MARGIN_PX = 1
"""Texels beyond the four-sigma reach on each side of the image `peak` measures on."""
WEIGHT_FLOOR = 1e-6
"""Smallest mask weight sum divided by, so a texel with no weight stays finite."""
NO_TINT = (1.0, 1.0, 1.0)
"""A tint that leaves the macro colour as it is."""

Footprints = Mapping[str, np.ndarray]
"""Plan points (n, 2) (kn5 x, z) where objects meet the ground, by object kind."""


@dataclass(frozen=True)
class StampLook:
    """What one kind of object does to the ground round it.

    Attributes:
        contact_m: spread (Gaussian sigma) of the contact shade, metres.
        shade: darkening of the macro in full contact shade, 0..1.
        ring_m: spread (Gaussian sigma) of the debris ring, metres.
        layer: the layer (`cover.LAYERS`) the mask leans to in the ring.
        ring_weight: weight added to that layer in a full ring (the land's own sum to 1).
        tint: (r, g, b) multipliers of the macro in a full ring.

    """

    contact_m: float
    shade: float
    ring_m: float
    layer: str
    ring_weight: float
    tint: tuple[float, float, float] = NO_TINT


def stamp_looks(manifest: Mapping[str, Any] | None) -> dict[str, StampLook]:
    """The `StampLook` of each kind a pack manifest's "stamps" block names; none without one.

    Raises ValueError for an unknown layer, a spread that is not positive, a shade
    outside 0..1, a negative ring weight or a tint without three multipliers.
    """
    looks = {}
    for kind, block in (manifest or {}).items():
        # Step 1: read the block, with the layer and tint checked.
        tint = tuple(float(v) for v in block.get("tint", NO_TINT))
        if len(tint) != len(NO_TINT):
            raise ValueError(f"stamp {kind!r}: tint needs three multipliers (r, g, b)")
        look = StampLook(
            float(block["contactM"]), float(block["shade"]), float(block["ringM"]),
            str(block["layer"]), float(block["ringWeight"]), (tint[0], tint[1], tint[2]),
        )  # fmt: skip
        # Step 2: the ranges.
        if look.layer not in LAYERS:
            raise ValueError(f"stamp {kind!r}: layer {look.layer!r} is not one of {LAYERS}")
        if min(look.contact_m, look.ring_m) <= 0.0 or not 0.0 <= look.shade <= 1.0:
            raise ValueError(f"stamp {kind!r}: spreads must be positive and shade in 0..1")
        if look.ring_weight < 0.0:
            raise ValueError(f"stamp {kind!r}: ring weight must not be negative")
        looks[str(kind)] = look
    return looks


def coverage(points_xz: np.ndarray, frame: MacroFrame, side: int) -> np.ndarray:
    """float32 (side, side) share of each texel the footprint points cover, row 0 at v = 0.

    Each point marks its `CELL_M` cell; a texel's coverage is its marked cells over all
    its cells (at most 1). Points outside the frame are left out.
    """
    out = np.zeros((side, side), dtype=np.float32)
    points = np.asarray(points_xz, dtype=np.float64).reshape(-1, 2)
    if not len(points):
        return out
    # Step 1: the distinct fine cells marked, in the frame's own origin.
    cells = np.unique(np.floor((points - (frame.x0, frame.z0)) / CELL_M).astype(np.int64), axis=0)
    # Step 2: each cell's texel (by its centre), and the cells a texel holds.
    texel_m = frame.size_m / side
    col, row = (np.floor((cells + 0.5) * CELL_M / texel_m).astype(np.int64)).T
    inside = (col >= 0) & (col < side) & (row >= 0) & (row < side)
    np.add.at(out, (row[inside], col[inside]), 1.0)
    out *= min(1.0, (CELL_M / texel_m) ** 2)
    return np.asarray(np.minimum(out, 1.0), dtype=np.float32)


def spread(image: np.ndarray, sigma_px: float) -> np.ndarray:
    """float32 `image` blurred by a Gaussian of `sigma_px` texels (wrapping at the edges).

    Below `MIN_SIGMA_PX` the image is returned as it is. The blur is done in Fourier
    space, so its cost does not grow with the spread.
    """
    if sigma_px < MIN_SIGMA_PX:
        return np.asarray(image, dtype=np.float32)
    rows, cols = image.shape
    # Step 1: the Gaussian's transfer function over the image's frequencies.
    fy = np.fft.fftfreq(rows)[:, None]
    fx = np.fft.rfftfreq(cols)[None, :]
    gain = np.exp(-2.0 * (np.pi * sigma_px) ** 2 * (fx**2 + fy**2))
    # Step 2: filter and back.
    blurred = np.fft.irfft2(np.fft.rfft2(image) * gain, s=image.shape)
    return np.asarray(blurred, dtype=np.float32)


def peak(sigma_px: float) -> float:
    """The centre value a single full texel keeps after `spread` by `sigma_px` texels."""
    side = 2 * (int(np.ceil(PAD_SIGMAS * max(sigma_px, MIN_SIGMA_PX))) + PEAK_MARGIN_PX)
    delta = np.zeros((side, side), dtype=np.float32)
    delta[side // 2, side // 2] = 1.0
    return float(spread(delta, sigma_px)[side // 2, side // 2])


def stamp_fields(
    points_xz: np.ndarray, look: StampLook, frame: MacroFrame, side: int
) -> tuple[np.ndarray, np.ndarray]:
    """(contact, ring) 0..1 strengths over `frame` of one kind's footprints, each (side, side).

    The footprints are laid on the frame grown by `PAD_SIGMAS` spreads on every side,
    so an object just outside the frame still stamps it (both frames agree at the seam)
    and the blur's wrap-around falls in the margin, which is cropped away.
    """
    # Step 1: the frame grown by a margin of whole texels, and the coverage over it.
    texel_m = frame.size_m / side
    sigmas = (look.contact_m / texel_m, look.ring_m / texel_m)
    pad = int(np.ceil(PAD_SIGMAS * max(*sigmas, MIN_SIGMA_PX)))
    grown = MacroFrame(
        frame.x0 - pad * texel_m, frame.z0 - pad * texel_m, (side + 2 * pad) * texel_m
    )
    cover = coverage(points_xz, grown, side + 2 * pad)
    # Step 2: spread, then cropped back to the frame.
    inner = (slice(pad, pad + side), slice(pad, pad + side))
    contact = np.clip(spread(cover, sigmas[0])[inner] * CONTACT_GAIN, 0.0, 1.0)
    present = (cover > 0.0).astype(np.float32)
    ring = np.clip(spread(present, sigmas[1])[inner] / peak(sigmas[1]), 0.0, 1.0)
    return contact, ring


def frayed(ring: np.ndarray, noise: np.ndarray) -> np.ndarray:
    """`ring` strengths pushed about by `noise` (-1..1) and faded in over `RING_EDGE`."""
    pushed = ring * (1.0 + RAGGED * noise)
    start, width = RING_EDGE
    return np.asarray(smoothstep((pushed - start) / width), dtype=np.float32)


def stamped(
    painted: tuple[np.ndarray, np.ndarray],
    frame: MacroFrame,
    footprints: Footprints,
    looks: Mapping[str, StampLook],
) -> tuple[np.ndarray, np.ndarray]:
    """The uint8 (mask, macro) of `painted` over `frame` with every kind's stamps written in.

    The mask's four weights still sum to 255 (give or take rounding); kinds without
    a look or footprints change nothing.
    """
    mask, macro = painted
    side = mask.shape[0]
    weights = mask.astype(np.float32) / 255.0
    colour = macro.astype(np.float32) / 255.0
    noise = fbm(*frame.texel_axes(side), RAGGED_WAVELENGTHS_M, STAMP_SEED)
    for kind, points in footprints.items():
        look = looks.get(kind)
        if look is None or not len(points):
            continue
        # Step 1: the kind's contact shade and debris ring over this frame.
        contact, ring = stamp_fields(points, look, frame, side)
        ring = frayed(ring, noise)
        # Step 2: the mask leans to the debris layer; the macro darkens and takes the tint.
        weights[..., LAYERS.index(look.layer)] += look.ring_weight * ring
        colour *= (1.0 - look.shade * contact)[..., None]
        colour *= 1.0 + ring[..., None] * (np.asarray(look.tint, dtype=np.float32) - 1.0)
    weights /= np.maximum(weights.sum(axis=2, keepdims=True), WEIGHT_FLOOR)
    return (
        np.asarray(np.clip(np.rint(weights * 255.0), 0, 255).astype(np.uint8)),
        np.asarray(np.clip(np.rint(colour * 255.0), 0, 255).astype(np.uint8)),
    )
