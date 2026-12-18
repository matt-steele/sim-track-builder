"""World-space value noise for the ground's look (T-80; FR-9, NFR-4)."""

import numpy as np
import pytest

from stb_plus.terrain.noise import fbm, lattice_value, value_noise


def test_lattice_values_are_fixed_spread_and_seeded():
    ix, iz = np.meshgrid(np.arange(-50, 50), np.arange(-50, 50))
    values = lattice_value(ix, iz, 7)
    assert values.min() >= -1.0
    assert values.max() <= 1.0
    assert abs(values.mean()) < 0.05
    assert np.array_equal(values, lattice_value(ix, iz, 7))
    assert not np.array_equal(values, lattice_value(ix, iz, 8))
    # Neighbours are unrelated: no long runs of the same sign along a row.
    assert np.corrcoef(values[:, :-1].ravel(), values[:, 1:].ravel())[0, 1] < 0.1


def test_value_noise_meets_the_lattice_at_nodes_and_is_smooth_between():
    xs = np.arange(0.0, 50.0, 0.5)
    noise = value_noise(xs, xs, 10.0, 3)
    assert noise.shape == (len(xs), len(xs))
    assert noise[0, 0] == pytest.approx(lattice_value(np.array(0), np.array(0), 3))
    assert noise[20, 40] == pytest.approx(lattice_value(np.array(2), np.array(1), 3))
    # Half a metre apart on a 10 m wavelength never jumps by more than a small step.
    assert np.abs(np.diff(noise, axis=1)).max() < 0.25
    assert np.abs(np.diff(noise, axis=0)).max() < 0.25


def test_value_noise_does_not_depend_on_the_grid_it_is_sampled_on():
    coarse = value_noise(np.array([-12.5, 3.0]), np.array([7.25]), 8.0, 1)
    fine = value_noise(np.arange(-20.0, 10.0, 0.25), np.arange(0.0, 10.0, 0.25), 8.0, 1)
    assert coarse[0, 0] == pytest.approx(fine[29, 30])
    assert coarse[0, 1] == pytest.approx(fine[29, 92])


def test_value_noise_refuses_a_wavelength_that_is_not_positive():
    with pytest.raises(ValueError, match="positive"):
        value_noise(np.zeros(1), np.zeros(1), 0.0, 0)


def test_fbm_stays_in_range_and_needs_a_wavelength():
    xs = np.arange(0.0, 500.0, 2.0)
    total = fbm(xs, xs, (100.0, 30.0, 8.0), 5)
    assert total.shape == (250, 250)
    assert total.min() >= -1.0
    assert total.max() <= 1.0
    assert total.std() > 0.1
    with pytest.raises(ValueError, match="wavelength"):
        fbm(xs, xs, (), 0)
