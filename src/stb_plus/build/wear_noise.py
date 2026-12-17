"""Deterministic noise on the road's own coordinates, for the wear maps.

Every value is a function of a place on the road (distance along the lap `s` and
distance across from the right edge `x`, both in metres) and a seed, never of a
texel. So two atlas strips that meet at a chunk seam read the same noise there, and
the same build always gives the same bytes. On a closed lap the lattice along `s`
repeats exactly once per lap, so the start line has no seam either.

The lattice values come from an integer hash (no random state), so the result is the
same on every platform and numpy version.
"""

from __future__ import annotations

from dataclasses import dataclass

import numpy as np

HASH_PRIMES = (0x8DA6B343, 0xD8163841, 0xCB1AB31F)
"""Odd multipliers that spread lattice coordinates and the seed over 32 bits."""
HASH_MIX = 0x7FEB352D
"""Multiplier of the final avalanche step (from the "lowbias32" integer hash)."""
UNIT_SCALE = 1.0 / 0xFFFFFFFF
"""Maps a 32-bit hash onto [0, 1]."""
OCTAVE_GAIN = 0.5
"""Amplitude of each octave relative to the one before."""
OCTAVE_LACUNARITY = 2.0
"""Frequency of each octave relative to the one before."""


@dataclass(frozen=True)
class NoiseSpec:
    """One noise field: lattice cell size (metres), seed, octaves.

    `lap_m` > 0 makes the field repeat every `lap_m` metres along the road (a closed
    lap); 0 leaves it open.
    """

    cell_m: float
    seed: int
    octaves: int = 1
    lap_m: float = 0.0


def hash_unit(i: np.ndarray, j: np.ndarray, seed: int) -> np.ndarray:
    """A value in [0, 1] for each integer lattice point (i, j), fixed by `seed`."""
    # Step 1: combine the coordinates and the seed in wrapping 32-bit arithmetic.
    with np.errstate(over="ignore"):
        h = (i.astype(np.uint32) * np.uint32(HASH_PRIMES[0])) ^ (
            j.astype(np.uint32) * np.uint32(HASH_PRIMES[1])
        )
        h ^= np.uint32((seed * HASH_PRIMES[2]) & 0xFFFFFFFF)
        # Step 2: avalanche, so neighbouring points get unrelated values.
        h ^= h >> np.uint32(16)
        h *= np.uint32(HASH_MIX)
        h ^= h >> np.uint32(15)
    return np.asarray(h.astype(np.float64) * UNIT_SCALE)


def value_noise(s: np.ndarray, x: np.ndarray, spec: NoiseSpec) -> np.ndarray:
    """Smooth noise in [-1, 1] at road places (s, x), one octave of `spec`.

    Bilinear between lattice values with a smoothstep weight. Along `s` the lattice
    index wraps once per lap when `spec.lap_m` is set, so the field joins at the
    start line.
    """
    # Step 1: lattice coordinates; on a lap, a whole number of cells per lap.
    period = max(1, round(spec.lap_m / spec.cell_m)) if spec.lap_m > 0 else 0
    cell_s = spec.lap_m / period if period else spec.cell_m
    fs, fx = s / cell_s, x / spec.cell_m
    i0, j0 = np.floor(fs), np.floor(fx)
    ts, tx = _smooth(fs - i0), _smooth(fx - j0)
    i0, j0 = i0.astype(np.int64), j0.astype(np.int64)
    i1 = i0 + 1
    if period:
        i0, i1 = i0 % period, i1 % period
    # Step 2: the four corner values, blended.
    seed = spec.seed
    a = hash_unit(i0, j0, seed) * (1 - tx) + hash_unit(i0, j0 + 1, seed) * tx
    b = hash_unit(i1, j0, seed) * (1 - tx) + hash_unit(i1, j0 + 1, seed) * tx
    return np.asarray((a * (1 - ts) + b * ts) * 2.0 - 1.0)


def fbm(s: np.ndarray, x: np.ndarray, spec: NoiseSpec) -> np.ndarray:
    """Fractal noise in about [-1, 1]: `spec.octaves` octaves of `value_noise`, each finer.

    Each octave halves the cell and the amplitude and takes its own seed; the sum is
    divided by the total amplitude, so the range does not grow with octaves.
    """
    total = np.zeros(np.broadcast(s, x).shape)
    amplitude, weight = 1.0, 0.0
    cell = spec.cell_m
    for octave in range(spec.octaves):
        layer = NoiseSpec(cell, spec.seed + octave, 1, spec.lap_m)
        total += amplitude * value_noise(s, x, layer)
        weight += amplitude
        amplitude *= OCTAVE_GAIN
        cell /= OCTAVE_LACUNARITY
    return total / weight


def cell_random(s: np.ndarray, x: np.ndarray, cell_m: float, seed: int) -> np.ndarray:
    """A value in [0, 1] that is constant over each `cell_m` square of road: white noise."""
    i = np.floor(s / cell_m).astype(np.int64)
    j = np.floor(x / cell_m).astype(np.int64)
    return hash_unit(i, j, seed)


def _smooth(t: np.ndarray) -> np.ndarray:
    """The smoothstep weight 3t^2 - 2t^3, so the noise has no creases at lattice lines."""
    return np.asarray(t * t * (3.0 - 2.0 * t))
