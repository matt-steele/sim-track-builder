"""Wear noise (Road surface slice; FR-9): deterministic, bounded, seamless round a lap."""

import numpy as np
import pytest

from stb_plus.build.wear_noise import NoiseSpec, cell_random, fbm, hash_unit, value_noise


def test_hash_is_fixed_bounded_and_seed_dependent():
    i, j = np.arange(1000), np.arange(1000) * 7
    a = hash_unit(i, j, 1)
    assert np.array_equal(a, hash_unit(i, j, 1))
    assert a.min() >= 0.0
    assert a.max() <= 1.0
    assert not np.array_equal(a, hash_unit(i, j, 2))
    assert 0.4 < a.mean() < 0.6
    # Pinned values: any change to the hash changes every build's bytes.
    pinned = hash_unit(np.array([0, 1]), np.array([0, 0]), 5)
    assert pinned.tolist() == pytest.approx([0.989027, 0.353799], abs=1e-6)


def test_value_noise_is_smooth_bounded_and_hits_lattice_values():
    s = np.linspace(0.0, 50.0, 5001)
    x = np.full_like(s, 1.3)
    spec = NoiseSpec(5.0, 3)
    n = value_noise(s, x, spec)
    assert n.min() >= -1.0
    assert n.max() <= 1.0
    assert np.abs(np.diff(n)).max() < 0.01  # smooth at 1 cm steps on a 5 m cell
    on_lattice = value_noise(np.array([10.0]), np.array([5.0]), spec)
    assert on_lattice[0] == pytest.approx(hash_unit(np.array([2]), np.array([1]), 3)[0] * 2 - 1)


def test_noise_repeats_once_per_lap():
    spec = NoiseSpec(7.0, 9, octaves=3, lap_m=1000.0)
    x = np.array([0.0, 2.5, 7.1])
    start = fbm(np.zeros(3), x, spec)
    end = fbm(np.full(3, 1000.0), x, spec)
    assert np.allclose(start, end)
    open_spec = NoiseSpec(7.0, 9, octaves=3)
    assert not np.allclose(fbm(np.zeros(3), x, open_spec), fbm(np.full(3, 1000.0), x, open_spec))


def test_fbm_stays_in_range_and_cells_are_constant():
    s = np.linspace(0.0, 100.0, 2000)
    f = fbm(s, s * 0.1, NoiseSpec(3.0, 1, octaves=4))
    assert f.min() >= -1.0
    assert f.max() <= 1.0
    cells = cell_random(np.array([0.01, 0.04, 0.06]), np.zeros(3), 0.05, 4)
    assert cells[0] == cells[1]
    assert cells[1] != cells[2]
