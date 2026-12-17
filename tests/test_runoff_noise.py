"""Smooth deterministic noise for the run-off macro (T-58, FR-9: no visible tiling)."""

import numpy as np

from stb_plus.runoff.noise import _fade, fbm, lattice_value, value_noise


def test_lattice_values_are_fixed_by_position_and_seed():
    ix, iy = np.array([0, 1, -5, 1000]), np.array([0, 2, 7, -3])
    first = lattice_value(ix, iy, 3)
    assert np.array_equal(first, lattice_value(ix, iy, 3))
    assert not np.array_equal(first, lattice_value(ix, iy, 4))
    assert ((first >= 0) & (first < 1)).all()


def test_value_noise_meets_the_lattice_and_is_continuous():
    ix, iy = np.array([2.0, -3.0]), np.array([5.0, 1.0])
    assert np.allclose(value_noise(ix, iy, 1), lattice_value(ix.astype(int), iy.astype(int), 1))
    x = np.linspace(0.0, 4.0, 4001)
    steps = np.abs(np.diff(value_noise(x, np.full_like(x, 0.3), 1)))
    assert steps.max() < 0.01


def test_fbm_is_centred_and_bounded():
    rng = np.random.default_rng(0)
    x, y = rng.uniform(0, 200, 20000), rng.uniform(0, 200, 20000)
    values = fbm(x, y, 7, 4)
    assert abs(values.mean()) < 0.05
    assert np.abs(values).max() <= 1.0
    assert np.array_equal(fbm(x, y, 7, 0), np.zeros_like(x))


def test_fade_is_flat_at_both_ends():
    assert np.allclose(_fade(np.array([0.0, 0.5, 1.0])), [0.0, 0.5, 1.0])
