"""Knolls, ribs and swales laid over the terrain beyond the border (T-99; FR-8, FR-18)."""

import numpy as np

from stb_plus.terrain.detail import (
    DETAIL_M,
    FADE_IN_M,
    GRID_M,
    MICRO_RELIEF_M,
    detail_grids,
    micro_relief,
    relief_detail,
    ridged,
)

AXIS = np.arange(0.0, 500.0, 5.0)


def test_micro_relief_is_low_and_the_same_every_run():
    swells = micro_relief(AXIS, AXIS, 0)
    assert np.abs(swells).max() <= MICRO_RELIEF_M
    assert np.array_equal(swells, micro_relief(AXIS, AXIS, 0))
    assert not np.array_equal(swells, micro_relief(AXIS, AXIS, 1))


def test_ridged_noise_peaks_at_one():
    ribs = ridged(AXIS, AXIS, 0)
    assert ribs.max() <= 1.0
    assert ribs.min() >= -1.0
    assert ribs.max() > 0.9


def test_detail_grids_cover_every_point():
    xz = np.array([[-120.0, 40.0], [300.0, -260.0]])
    coarse, fine = detail_grids(xz, 0)
    assert coarse.spacing_m == GRID_M
    rows, cols = coarse.values.shape
    west, south = coarse.origin_m
    assert west <= -120.0
    assert west + (cols - 1) * GRID_M >= 300.0
    assert south <= -40.0
    assert south + (rows - 1) * GRID_M >= 260.0
    assert fine.values.shape == coarse.values.shape


def test_relief_detail_is_nothing_at_the_border_and_grows_out():
    rng = np.random.default_rng(1)
    xz = rng.uniform(-800.0, 800.0, (400, 2))
    at_border = relief_detail(xz, np.zeros(400))
    out = relief_detail(xz, np.full(400, 2.0 * FADE_IN_M))
    assert np.array_equal(at_border, np.zeros(400))
    assert np.abs(out).max() > 0.5
    assert np.abs(out).max() <= DETAIL_M + MICRO_RELIEF_M


def test_relief_detail_fades_where_the_rings_are_coarse():
    xz = np.random.default_rng(2).uniform(-800.0, 800.0, (400, 2))
    assert np.array_equal(relief_detail(xz, np.full(400, 5000.0)), np.zeros(400))
    assert relief_detail(np.zeros((0, 2)), np.zeros(0)).shape == (0,)
