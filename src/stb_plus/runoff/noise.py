"""Deterministic smooth noise on world positions, for the run-off's macro colour.

Value noise: a pseudo-random value at each whole lattice point (a hash of its
coordinates and a seed), blended with a quintic curve between them, so the result is
smooth, the same on every machine, and continuous across chart borders (it depends
on the world position only). `fbm` sums octaves of it.
"""

from __future__ import annotations

import numpy as np

HASH_X = np.uint64(0x9E3779B1)
"""Multiplier mixing the lattice x into the hash (a large odd constant)."""
HASH_Y = np.uint64(0x85EBCA77)
"""Multiplier mixing the lattice y into the hash."""
HASH_SEED = np.uint64(0xC2B2AE3D)
"""Multiplier mixing the seed into the hash."""
MIX = np.uint64(0x27D4EB2F165667C5)
"""Final avalanche multiplier (from the xxHash family)."""
SHIFT = np.uint64(29)
"""Shift of the avalanche steps."""
LOW_BITS = np.uint64(0xFFFFFF)
"""Mask of the 24 bits turned into a value."""
LOW_SCALE = float(1 << 24)
"""Values per unit of the 24-bit result."""
LACUNARITY = 2.0
"""Frequency factor between octaves."""
GAIN = 0.5
"""Amplitude factor between octaves."""


def lattice_value(ix: np.ndarray, iy: np.ndarray, seed: int) -> np.ndarray:
    """A value in [0, 1) for each whole lattice point (ix, iy), fixed by `seed`."""
    # why: wrap-around integer arithmetic is the point of a hash; silence numpy's warning.
    with np.errstate(over="ignore"):
        h = ix.astype(np.int64).view(np.uint64) * HASH_X
        h ^= iy.astype(np.int64).view(np.uint64) * HASH_Y
        h ^= np.uint64(seed) * HASH_SEED
        h ^= h >> SHIFT
        h *= MIX
        h ^= h >> SHIFT
    return np.asarray((h & LOW_BITS).astype(np.float64) / LOW_SCALE)


def value_noise(x: np.ndarray, y: np.ndarray, seed: int) -> np.ndarray:
    """Smooth noise in [0, 1) at (x, y), one lattice cell per unit."""
    # Step 1: the cell each point is in, and the quintic blend weights inside it.
    fx, fy = np.floor(x), np.floor(y)
    tx, ty = _fade(x - fx), _fade(y - fy)
    ix, iy = fx.astype(np.int64), fy.astype(np.int64)
    # Step 2: blend the four corner values.
    a = lattice_value(ix, iy, seed)
    b = lattice_value(ix + 1, iy, seed)
    c = lattice_value(ix, iy + 1, seed)
    d = lattice_value(ix + 1, iy + 1, seed)
    top = a + (b - a) * tx
    bottom = c + (d - c) * tx
    return np.asarray(top + (bottom - top) * ty)


def fbm(x: np.ndarray, y: np.ndarray, seed: int, octaves: int) -> np.ndarray:
    """Octaves of value noise, centred on 0 and scaled to about [-1, 1]."""
    total = np.zeros(np.broadcast(x, y).shape)
    amplitude, frequency, norm = 1.0, 1.0, 0.0
    for octave in range(octaves):
        total += amplitude * (value_noise(x * frequency, y * frequency, seed + octave) - 0.5)
        norm += amplitude * 0.5
        amplitude *= GAIN
        frequency *= LACUNARITY
    return np.asarray(total / norm) if norm else total


def _fade(t: np.ndarray) -> np.ndarray:
    """The quintic smoothstep 6t^5 - 15t^4 + 10t^3 (zero slope and curvature at 0 and 1)."""
    return np.asarray(t * t * t * (t * (t * 6.0 - 15.0) + 10.0))
