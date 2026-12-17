"""Slopes, crests and drainage washes read from the ground's relief (T-98; FR-9)."""

import numpy as np
import pytest

from stb_plus.terrain import MacroFrame
from stb_plus.terrain.landform import (
    WASH_FULL_M2,
    WASH_START_M2,
    Landform,
    coarsen,
    convexity_of,
    drained_area,
    landform,
    meandered,
    receivers,
    wash_strength,
)
from stb_plus.terrain.relief import Relief

FRAME = MacroFrame(0.0, 0.0, 640.0)


def valley(side: int) -> np.ndarray:
    """Heights of a V valley running along the rows (down towards row 0), metres."""
    x = np.linspace(-1.0, 1.0, side)
    return np.add.outer(np.linspace(0.0, 20.0, side), 40.0 * np.abs(x))


def test_coarsen_averages_blocks_and_leaves_a_smaller_target_alone():
    image = np.arange(16.0).reshape(4, 4)
    assert coarsen(image, 2).tolist() == [[2.5, 4.5], [10.5, 12.5]]
    assert np.array_equal(coarsen(image, 4), image)


def test_receivers_point_downhill_and_none_at_a_low_corner():
    heights = np.add.outer(np.arange(4.0), np.arange(4.0))
    target = receivers(heights)
    assert target[3, 3] == 2 * 4 + 2  # the diagonal is steepest
    assert target[0, 0] == -1


def test_drained_area_gathers_a_valley_into_its_outlet():
    heights = valley(16)
    area = drained_area(heights, 2.0)
    assert area.min() == pytest.approx(4.0)
    assert area[0, 7] + area[0, 8] > area.sum() / 16  # the outlet carries far more than a cell
    assert area[0, 7] + area[0, 8] > 30.0 * 4.0


def test_wash_strength_rises_from_start_to_full():
    strength = wash_strength(np.array([0.0, WASH_START_M2, 4e4, WASH_FULL_M2, 1e9]))
    assert strength[0] == 0.0
    assert strength[1] == 0.0
    assert 0.0 < strength[2] < 1.0
    assert strength[3] == 1.0
    assert strength[4] == 1.0


def test_convexity_is_positive_on_a_crest_and_negative_in_a_hollow():
    bump = np.zeros((64, 64))
    bump[30:34, 30:34] = 5.0
    convexity = convexity_of(bump, 1.0)
    assert convexity[32, 32] > 0.0
    assert convexity_of(-bump, 1.0)[32, 32] < 0.0


def test_landform_finds_the_washes_in_the_valley_floor_and_steep_sides():
    side = 128
    heights = valley(side) * 4.0
    relief = Relief(FRAME, heights, np.ones((side, side)))
    found = landform(relief)
    assert found.washes.shape == (side, side)
    floor = found.washes[:20, side // 2 - 3 : side // 2 + 3].max()
    assert floor > 0.5
    assert found.washes[100, 5] < floor
    assert np.hypot(found.rise_x, found.rise_z)[64, 10] > 0.5


def test_landform_reads_its_fields_at_points():
    ramp = np.tile(np.linspace(0.0, 1.0, 8), (8, 1))
    found = Landform(FRAME, ramp, np.zeros((8, 8)), -ramp, ramp * 0.5)
    x, z = np.array([0.0, 640.0]), np.array([320.0, 320.0])
    assert found.at("slope", x, z).tolist() == [0.0, 1.0]
    assert found.at("rise_x", x, z).tolist() == [0.0, 1.0]
    assert found.at("convexity", x, z).tolist() == [0.0, -1.0]
    assert found.at("washes", x, z).tolist() == [0.0, 0.5]


def test_meandered_moves_washes_but_keeps_their_range():
    washes = np.zeros((64, 64))
    washes[:, 30:34] = 1.0
    out = meandered(washes, FRAME, 0)
    assert out.shape == washes.shape
    assert out.min() >= 0.0
    assert out.max() <= 1.0
    assert not np.array_equal(out, washes)
    assert np.array_equal(out, meandered(washes, FRAME, 0))
