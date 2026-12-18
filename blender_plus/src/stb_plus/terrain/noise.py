"""Smooth value noise over the plan, the same on every run and every machine.

The ground's look (`ground.GroundField`) breaks its layers and colour up with
noise laid in world metres, so the editor's ground and the terrain, painted into
different texture frames, sample one field and meet without a seam. Noise is
sampled on grids (a texture frame's texel centres), so each lattice value is
hashed once and shared by every texel in its cells. The lattice
values come from integer hashing, never a random generator's state, so a texel's
value depends only on where it is and the seed.
"""

from __future__ import annotations

from collections.abc import Sequence

import numpy as np

HASH_PRIMES = (0x8DA6B343, 0xD8163841, 0xCB1AB31F)
"""Odd multipliers that mix the lattice x, the lattice z and the seed into one word."""
HASH_SHIFT = np.uint64(15)
"""Bits shifted in each xor-shift round of the hash."""
HASH_MULTIPLIER = np.uint64(0x2C1B3C6D)
"""Multiplier of the hash's avalanche rounds."""
WORD_MASK = np.uint64(0xFFFFFFFF)
"""Keeps the hash in 32 bits."""
WORD_RANGE = float(0xFFFFFFFF)
"""Largest 32-bit word, to map a hash onto 0..1."""
OCTAVE_FALLOFF = 0.6
"""Each finer octave's amplitude relative to the one before."""


def lattice_value(ix: np.ndarray, iz: np.ndarray, seed: int) -> np.ndarray:
    """Hash of integer lattice points (ix, iz) under `seed`, as floats in -1..1."""
    mask = WORD_MASK
    ix, iz = np.broadcast_arrays(np.asarray(ix), np.asarray(iz))
    h = (ix.astype(np.int64).astype(np.uint64) * np.uint64(HASH_PRIMES[0])) & mask
    h ^= (iz.astype(np.int64).astype(np.uint64) * np.uint64(HASH_PRIMES[1])) & mask
    h ^= (np.uint64(seed & 0xFFFFFFFF) * np.uint64(HASH_PRIMES[2])) & mask
    # Two avalanche rounds, so neighbouring lattice points get unrelated values.
    for _ in range(2):
        h ^= h >> HASH_SHIFT
        h = (h * HASH_MULTIPLIER) & mask
    h ^= h >> HASH_SHIFT
    return np.asarray(h.astype(np.float64) / WORD_RANGE * 2.0 - 1.0)


def value_noise(xs: np.ndarray, zs: np.ndarray, wavelength_m: float, seed: int) -> np.ndarray:
    """Smooth noise in -1..1 on the grid of plan axes `xs` (columns) and `zs` (rows).

    Features are about `wavelength_m` wide. Lattice values are hashed once per
    lattice node the grid covers, then blended by a smoothstep across each cell, so
    the field and its slope are continuous. Returns (len(zs), len(xs)). Raises
    ValueError for a wavelength that is not positive.
    """
    if wavelength_m <= 0.0:
        raise ValueError(f"noise wavelength must be positive, got {wavelength_m}")
    # Step 1: each axis's cell and the smoothstep weight across it.
    cells, weights = [], []
    for axis in (xs, zs):
        g = np.asarray(axis, dtype=np.float64) / wavelength_m
        cell = np.floor(g)
        f = g - cell
        cells.append(cell.astype(np.int64))
        weights.append(f * f * (3.0 - 2.0 * f))
    (cx, cz), (sx, sz) = cells, weights
    # Step 2: the lattice values over the covered nodes, hashed once each.
    x0, z0 = int(np.min(cx)), int(np.min(cz))
    nx = np.arange(x0, int(np.max(cx)) + 2)
    nz = np.arange(z0, int(np.max(cz)) + 2)
    lattice = lattice_value(nx[None, :], nz[:, None], seed)
    # Step 3: blend the four corners of each point's cell, along x then z.
    ix, iz = cx - x0, cz - z0
    top = lattice[iz][:, ix] + (lattice[iz][:, ix + 1] - lattice[iz][:, ix]) * sx[None, :]
    bottom = lattice[iz + 1][:, ix]
    bottom = bottom + (lattice[iz + 1][:, ix + 1] - bottom) * sx[None, :]
    return np.asarray(top + (bottom - top) * sz[:, None])


def fbm(xs: np.ndarray, zs: np.ndarray, wavelengths_m: Sequence[float], seed: int) -> np.ndarray:
    """Octaves of `value_noise` on the grid of axes `xs` and `zs`, coarsest first, in -1..1.

    Each octave has its own seed and `OCTAVE_FALLOFF` times the amplitude of the one
    before. Returns (len(zs), len(xs)). Raises ValueError when no wavelength is given.
    """
    if not wavelengths_m:
        raise ValueError("fbm needs at least one wavelength")
    total = np.zeros((len(zs), len(xs)), dtype=np.float64)
    weight, weights = 1.0, 0.0
    for octave, wavelength in enumerate(wavelengths_m):
        total += weight * value_noise(xs, zs, wavelength, seed * len(wavelengths_m) + octave)
        weights += weight
        weight *= OCTAVE_FALLOFF
    return np.asarray(total / weights)


def point_noise(x: np.ndarray, z: np.ndarray, wavelength_m: float, seed: int) -> np.ndarray:
    """Smooth noise in -1..1 at scattered plan points (x, z), of the same kind as `value_noise`.

    For coordinates that are not a grid's (rotated or stretched axes). Each point hashes
    its own cell's four corners. Raises ValueError for a wavelength that is not positive.
    """
    if wavelength_m <= 0.0:
        raise ValueError(f"noise wavelength must be positive, got {wavelength_m}")
    gx = np.asarray(x, dtype=np.float64) / wavelength_m
    gz = np.asarray(z, dtype=np.float64) / wavelength_m
    cx, cz = np.floor(gx), np.floor(gz)
    fx, fz = gx - cx, gz - cz
    sx, sz = fx * fx * (3.0 - 2.0 * fx), fz * fz * (3.0 - 2.0 * fz)
    ix, iz = cx.astype(np.int64), cz.astype(np.int64)
    top = lattice_value(ix, iz, seed)
    top = top + (lattice_value(ix + 1, iz, seed) - top) * sx
    bottom = lattice_value(ix, iz + 1, seed)
    bottom = bottom + (lattice_value(ix + 1, iz + 1, seed) - bottom) * sx
    return np.asarray(top + (bottom - top) * sz)
