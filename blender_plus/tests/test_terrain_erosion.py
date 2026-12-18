"""Erosion: water gathers into drainage lines, cuts and fills, and the mask holds."""

from __future__ import annotations

import numpy as np
import pytest

from stb_plus.terrain import ErosionOptions, erode
from stb_plus.terrain.erosion import (
    carried,
    exchange,
    flow_share,
    hydraulic,
    inflow,
    outflow,
    rain,
    shifted,
    thermal,
    tilt,
    velocity,
)
from stb_plus.terrain.noise import fbm

CELL = 6.0
QUICK = ErosionOptions(steps=40, thermal_steps=4)


def hills(side: int = 96, height: float = 40.0) -> np.ndarray:
    axis = np.arange(side) * CELL
    return height * fbm(axis, axis, (300.0, 110.0, 40.0), 7)


def test_shifted_reads_the_neighbour_and_repeats_the_edge() -> None:
    grid = np.arange(12.0).reshape(3, 4)
    assert np.array_equal(shifted(grid, (0, 1))[:, :-1], grid[:, 1:])
    assert np.array_equal(shifted(grid, (0, 1))[:, -1], grid[:, -1])
    assert np.array_equal(shifted(grid, (-1, 0))[0], grid[0])


def test_rain_averages_the_set_amount_and_follows_the_seed() -> None:
    first, second = rain((64, 64), 1), rain((64, 64), 2)
    assert first.min() > 0.0
    assert first.mean() == pytest.approx(0.006, rel=0.2)
    assert not np.array_equal(first, second)


def test_water_runs_downhill_and_none_is_lost_or_made() -> None:
    ground = np.tile(np.linspace(10.0, 0.0, 8), (8, 1))
    water = np.full(ground.shape, 0.1)
    flux = outflow(np.zeros((4, 8, 8)), ground + water, water, CELL)
    west, east, south, north = flux
    assert east[:, :-1].min() > 0.0
    assert west.max() == 0.0
    assert south.max() == 0.0
    assert north.max() == 0.0
    # Edge cells push nothing off the grid; what leaves one cell arrives in another.
    assert east[:, -1].max() == 0.0
    assert inflow(flux).sum() == pytest.approx(flux.sum())
    speed_east, speed_north = velocity(flux, water, CELL)
    assert speed_east[:, 1:-1].min() > 0.0
    assert np.abs(speed_north).max() == 0.0


def test_outflow_never_takes_more_water_than_a_cell_holds() -> None:
    ground = np.zeros((5, 5))
    ground[2, 2] = 50.0
    water = np.full(ground.shape, 0.001)
    flux = outflow(np.zeros((4, 5, 5)), ground + water, water, CELL)
    step = 0.4 * np.sqrt(CELL / 9.81)
    assert flux.sum(axis=0)[2, 2] * step <= water[2, 2] * CELL * CELL * (1 + 1e-9)


def test_tilt_is_zero_on_the_flat_and_grows_with_slope() -> None:
    assert tilt(np.zeros((4, 4)), CELL).max() == 0.0
    ramp = np.tile(np.arange(6.0) * CELL, (6, 1))
    assert tilt(ramp, CELL)[2, 2] == pytest.approx(np.sqrt(0.5))


def test_carried_moves_a_load_downstream() -> None:
    load = np.zeros((5, 9))
    load[2, 3] = 1.0
    still = (np.zeros(load.shape), np.zeros(load.shape))
    east = (np.full(load.shape, 2.0), np.zeros(load.shape))
    assert np.array_equal(carried(load, still, 1.0), load)
    assert carried(load, east, 1.0)[2, 5] == pytest.approx(1.0)


def test_exchange_picks_up_below_capacity_drops_above_and_keeps_soil() -> None:
    load = np.array([[0.0, 1.0, 1.0]])
    capacity = np.array([[1.0, 0.0, 0.0]])
    mask = np.array([[1.0, 1.0, 0.0]])
    change, after = exchange(load, capacity, mask)
    assert change[0, 0] < 0.0 < change[0, 1]
    assert change[0, 2] == 0.0
    assert after[0, 2] == 1.0
    assert np.allclose(change + after, load)


def test_hydraulic_gathers_water_into_a_few_drainage_lines() -> None:
    ground = hills()
    result = hydraulic(ground, CELL, np.ones(ground.shape), QUICK)
    assert result.flow.min() >= 0.0
    assert result.flow.max() == pytest.approx(1.0)
    # Drainage lines are narrow: most of the land carries little of the water.
    assert 0.005 < (result.flow > 0.5).mean() < 0.25
    # Water gathers in the low ground, not on the crests.
    low = ground < np.percentile(ground, 30)
    high = ground > np.percentile(ground, 70)
    assert result.flow[low].mean() > 2.0 * result.flow[high].mean()


def test_flow_share_is_zero_at_the_median_and_one_at_the_most() -> None:
    passed = np.array([[1.0, 1.0, 1.0, 10.0, 100.0]])
    share = flow_share(passed)
    assert share[0, 0] == 0.0
    assert share[0, -1] == 1.0
    assert share[0, 3] == pytest.approx(0.5)
    assert flow_share(np.zeros((2, 2))).max() == 0.0


def test_thermal_lowers_a_spike_keeps_soil_and_leaves_gentle_slopes() -> None:
    ground = np.zeros((9, 9))
    ground[4, 4] = 30.0
    slumped = thermal(ground, CELL, np.ones(ground.shape), 20)
    assert slumped[4, 4] < 30.0
    assert slumped[4, 5] > 0.0
    assert slumped.sum() == pytest.approx(ground.sum())
    gentle = np.tile(np.arange(9.0) * 0.5 * CELL, (9, 1))
    assert np.array_equal(thermal(gentle, CELL, np.ones(gentle.shape), 5), gentle)


def test_erode_cuts_gullies_and_fills_hollows_within_its_limit() -> None:
    ground = hills()
    result = erode(ground, CELL, np.ones(ground.shape), QUICK)
    change = result.heights - ground
    assert change.min() < -0.2
    assert change.max() > 0.05
    assert np.abs(change).max() <= QUICK.max_cut_m + 1e-9
    # Soil leaves the high ground and settles in the low ground.
    assert ground[change > 0.05].mean() < ground[change < -0.2].mean()


def test_erode_is_the_same_every_run_and_changes_with_the_seed() -> None:
    ground, mask = hills(64), np.ones((64, 64))
    first = erode(ground, CELL, mask, QUICK)
    again = erode(ground, CELL, mask, QUICK)
    other = erode(ground, CELL, mask, ErosionOptions(seed=5, steps=40, thermal_steps=4))
    assert np.array_equal(first.heights, again.heights)
    assert not np.array_equal(first.heights, other.heights)


def test_erode_changes_nothing_where_the_mask_is_zero() -> None:
    ground = hills(64)
    mask = np.ones(ground.shape)
    mask[:, :32] = 0.0
    result = erode(ground, CELL, mask, QUICK)
    assert np.array_equal(result.heights[:, :32], ground[:, :32])
    assert not np.array_equal(result.heights[:, 32:], ground[:, 32:])


def test_strength_scales_the_cut_and_zero_turns_erosion_off() -> None:
    ground, mask = hills(64), np.ones((64, 64))
    soft = erode(ground, CELL, mask, ErosionOptions(0.5, steps=40, thermal_steps=0))
    hard = erode(ground, CELL, mask, ErosionOptions(1.5, steps=40, thermal_steps=0))
    off = erode(ground, CELL, mask, ErosionOptions(0.0))
    assert np.abs(hard.heights - ground).mean() > 1.5 * np.abs(soft.heights - ground).mean()
    assert np.array_equal(off.heights, ground)
    assert off.flow.max() == 0.0


def test_erode_refuses_a_mask_of_another_shape_or_a_bad_cell() -> None:
    with pytest.raises(ValueError, match="mask"):
        erode(np.zeros((4, 4)), CELL, np.ones((3, 4)))
    with pytest.raises(ValueError, match="cell"):
        erode(np.zeros((4, 4)), 0.0, np.ones((4, 4)))
