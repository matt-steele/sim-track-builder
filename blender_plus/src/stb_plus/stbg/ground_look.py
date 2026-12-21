"""Macro variation for the terrain colour map: patchy lawn instead of one flat green.

Each grass sample's tint is scaled by smooth value noise at two scales: broad patches (worn
and lush areas) and a finer mottle. Every number comes from the intermediate document's
`groundLook` block, so a preset tunes it and the Godot export applies it headlessly. The
defaults change nothing, so a document with no block exports as before. The noise is seeded,
so one document always gives the same map.
"""

from __future__ import annotations

from collections.abc import Mapping
from dataclasses import dataclass
from typing import Any

import numpy as np

SEED_MIX = 0x9E3779B1
"""Multiplier that spreads a lattice cell's coordinates into a hash."""
HASH_BITS = 0xFFFFFFFF
"""Mask that keeps a hash to 32 bits."""
HASH_MAX = float(HASH_BITS)
"""Largest hash, for scaling one to 0..1."""
CHANNEL_MAX = 255.0
"""Largest 8-bit colour value."""
LOOK_KEY = "groundLook"
"""Key of the look block in the intermediate document."""


NEUTRAL_TINT = (1.0, 1.0, 1.0)
"""A tint that leaves the colour alone."""


@dataclass(frozen=True)
class GroundLook:
    """How much the ground colour varies, and at what scale."""

    seed: int = 1
    patch_m: float = 40.0
    patch_amount: float = 0.0
    mottle_m: float = 9.0
    mottle_amount: float = 0.0
    gain: float = 1.0
    tint: tuple[float, float, float] = (1.0, 1.0, 1.0)

    @property
    def active(self) -> bool:
        """True when any variation, brightness gain or tint is asked for."""
        return (
            self.patch_amount > 0.0
            or self.mottle_amount > 0.0
            or self.gain != 1.0
            or self.tint != NEUTRAL_TINT
        )


def _tint(value: Any) -> tuple[float, float, float]:
    """A red, green, blue multiplier from a three-number list."""
    red, green, blue = (float(part) for part in value)
    return (red, green, blue)


def parse_look(
    document: Mapping[str, Any], defaults: Mapping[str, Any] | None = None
) -> GroundLook:
    """The document's `groundLook` block as a `GroundLook`; missing keys keep the defaults.

    `defaults` is the biome's block (the scatter pack's `lawn`): the document's own keys win
    over it, key by key.

    Raises ValueError for an amount below 0 or a scale that is not above 0.
    """
    block = {**dict(defaults or {}), **(document.get(LOOK_KEY) or {})}
    look = GroundLook(
        seed=int(block.get("seed", 1)),
        patch_m=float(block.get("patchM", 40.0)),
        patch_amount=float(block.get("patchAmount", 0.0)),
        mottle_m=float(block.get("mottleM", 9.0)),
        mottle_amount=float(block.get("mottleAmount", 0.0)),
        gain=float(block.get("gain", 1.0)),
        tint=_tint(block.get("tint", NEUTRAL_TINT)),
    )
    if min(look.patch_amount, look.mottle_amount) < 0.0:
        raise ValueError("groundLook amounts must not be negative")
    if look.gain <= 0.0 or min(look.tint) < 0.0:
        raise ValueError("groundLook gain must be above zero and tint not negative")
    if min(look.patch_m, look.mottle_m) <= 0.0:
        raise ValueError("groundLook scales must be above zero")
    return look


def lattice_value(ix: np.ndarray, iz: np.ndarray, seed: int) -> np.ndarray:
    """A repeatable 0..1 value for each integer lattice point."""
    h = (ix.astype(np.uint64) * 73856093) ^ (iz.astype(np.uint64) * 19349663) ^ (seed * SEED_MIX)
    h = (h ^ (h >> 13)) * 1274126177 & HASH_BITS
    return np.asarray((h ^ (h >> 16)) & HASH_BITS, dtype=np.float64) / HASH_MAX


def value_noise(x: np.ndarray, z: np.ndarray, seed: int) -> np.ndarray:
    """Smooth 0..1 noise at world-scaled coordinates (one lattice cell per unit)."""
    x0, z0 = np.floor(x), np.floor(z)
    fx, fz = x - x0, z - z0
    # Smoothstep keeps the cell edges from showing.
    sx, sz = fx * fx * (3 - 2 * fx), fz * fz * (3 - 2 * fz)
    ix, iz = x0.astype(np.int64), z0.astype(np.int64)
    top = (1 - sx) * lattice_value(ix, iz, seed) + sx * lattice_value(ix + 1, iz, seed)
    bottom = (1 - sx) * lattice_value(ix, iz + 1, seed) + sx * lattice_value(ix + 1, iz + 1, seed)
    return np.asarray((1 - sz) * top + sz * bottom)


def shade(colours: np.ndarray, mask: np.ndarray, cell_m: float, look: GroundLook) -> np.ndarray:
    """`colours` (rows, columns, 3 uint8) with the masked samples varied by `look`.

    `mask` marks the samples to vary (the lawn); the rest are returned unchanged.
    """
    if not look.active:
        return colours
    rows, columns = mask.shape
    z, x = np.mgrid[0:rows, 0:columns].astype(np.float64) * cell_m
    # Noise centred on 0 (-0.5..0.5), scaled by each amount, summed into one brightness factor.
    patch = value_noise(x / look.patch_m, z / look.patch_m, look.seed) - 0.5
    mottle = value_noise(x / look.mottle_m, z / look.mottle_m, look.seed + 1) - 0.5
    factor = 1.0 + patch * look.patch_amount * 2 + mottle * look.mottle_amount * 2
    out = colours.astype(np.float64)
    # The brightness factor, then the overall gain and the per-channel tint.
    out[mask] *= (factor[mask] * look.gain)[:, None] * np.asarray(look.tint)
    return np.asarray(np.clip(out, 0.0, CHANNEL_MAX).astype(np.uint8))
