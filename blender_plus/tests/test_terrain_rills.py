"""Erosion rills down the fall line of slopes (T-98; FR-9)."""

import numpy as np

from stb_plus.terrain import MacroFrame
from stb_plus.terrain.landform import Landform
from stb_plus.terrain.noise import point_noise, value_noise
from stb_plus.terrain.rills import STRETCH, grooves, rills

FRAME = MacroFrame(0.0, 0.0, 256.0)
SIDE = 128


def test_point_noise_matches_grid_noise():
    xs = np.arange(0.0, 90.0, 3.7)
    x, z = np.meshgrid(xs, xs)
    assert np.allclose(point_noise(x, z, 13.0, 2), value_noise(xs, xs, 13.0, 2))


def test_grooves_run_along_and_stay_in_zero_to_one():
    along, across = np.meshgrid(np.arange(0.0, 400.0, 1.0), np.arange(0.0, 400.0, 1.0))
    depth = grooves(along, across, 0)
    assert depth.min() >= 0.0
    assert depth.max() <= 1.0
    # Columns run along the grooves: they change far less that way than across them.
    along_change = np.abs(np.diff(depth, axis=1)).mean()
    across_change = np.abs(np.diff(depth, axis=0)).mean()
    assert along_change * STRETCH / 2.0 < across_change
    assert np.array_equal(depth, grooves(along, across, 0))


def test_rills_run_down_the_fall_line_and_only_on_slopes():
    zero = np.zeros((SIDE, SIDE))
    steep = Landform(FRAME, np.full((SIDE, SIDE), 0.6), zero, zero, zero)
    depth = rills(steep, FRAME, SIDE)
    assert depth.max() > 0.5
    # The fall line runs along x: grooves change far less along a row than down a column.
    assert np.abs(np.diff(depth, axis=1)).mean() < np.abs(np.diff(depth, axis=0)).mean()
    flat = Landform(FRAME, zero, zero, zero, zero)
    assert not rills(flat, FRAME, SIDE).any()
