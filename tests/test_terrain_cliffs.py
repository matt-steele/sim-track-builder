"""Cliffs: ground too steep to hold soil stands as stepped rock, its debris rests below."""

from __future__ import annotations

import numpy as np

from stb_plus.terrain import ErosionOptions
from stb_plus.terrain.cliffs import (
    CLIFF_CUT_M,
    HARD_POWER,
    REPOSE,
    SOIL_HOLD,
    bedding,
    cliff_faces,
    exposure,
    slide,
    stepped,
    strata,
)

CELL = 5.0
SIDE = 96


def bank(rise: float, side: int = SIDE) -> np.ndarray:
    """Flat ground, then a slope of `rise` (rise over run) from x = 100 m, then flat at 120 m."""
    x = np.arange(side) * CELL
    return np.tile(np.clip((x - 100.0) * rise, 0.0, 120.0), (side, 1))


def test_strata_cover_the_range_in_rising_beds_some_hard_and_follow_the_seed() -> None:
    beds = strata(-37.0, 210.0, 3)
    assert beds.floors[0] <= -37.0
    assert beds.floors[-1] >= 210.0
    assert np.all(np.diff(beds.floors) > 0.0)
    assert len(beds.hard) == len(beds.floors) - 1
    assert beds.hard.any()
    assert not beds.hard.all()
    np.testing.assert_array_equal(strata(-37.0, 210.0, 3).floors, beds.floors)
    assert not np.array_equal(strata(-37.0, 210.0, 4).floors, beds.floors)
    index, floor, thickness = beds.split(np.array([-37.0, 0.0, 209.9]))
    assert np.all(floor <= [-37.0, 0.0, 209.9])
    assert np.all(floor + thickness > [-37.0, 0.0, 209.9])
    assert np.all(np.diff(index) > 0)


def test_exposure_is_bare_only_where_the_ground_is_too_steep_for_soil() -> None:
    gentle = exposure(bank(SOIL_HOLD * 0.6), CELL)
    assert gentle.max() == 0.0
    steep = exposure(bank(0.8), CELL)
    assert steep[48, 40] == 1.0
    assert steep[48, 5] == 0.0
    assert steep[48, -5] == 0.0


def test_bedding_dips_and_warps_the_beds_and_gives_a_hardness_share() -> None:
    lift, share = bedding((SIDE, SIDE), CELL, 0)
    assert lift.shape == share.shape == (SIDE, SIDE)
    assert np.ptp(lift) > 1.0
    assert share.min() >= 0.0
    assert share.max() <= 1.0
    np.testing.assert_array_equal(bedding((SIDE, SIDE), CELL, 0)[0], lift)


def test_stepping_makes_ledges_and_faces_out_of_an_even_slope() -> None:
    ground = bank(0.7)
    steps = stepped(ground, CELL, 0)
    run = np.diff(steps[48, 25:60]) / CELL
    # An even 0.7 becomes flatter ledges between faces far steeper than it.
    assert run.min() < 0.45
    assert run.max() > 1.2
    # The steepest a hard bed can go is set by its power, never past its thickness.
    assert np.abs(steps - ground).max() < 20.0
    assert HARD_POWER > 1.0


def test_debris_slides_off_bare_rock_and_rests_at_its_repose_without_loss() -> None:
    rock = bank(1.0)
    debris = np.zeros_like(rock)
    debris[:, 30] = 4.0
    bare = np.zeros_like(rock)
    loose = slide(rock, debris, bare, CELL)
    assert np.isclose(loose.sum(), debris.sum())
    assert loose[:, 30].max() < 4.0
    assert loose.min() >= 0.0
    # Most of it ran down off the slope and came to rest near its foot.
    assert loose[:, :30].sum() > loose[:, 31:].sum()
    surface = (rock + loose)[48]
    lying = loose[48] > 0.05
    assert np.all((np.abs(np.diff(surface)) / CELL)[lying[1:] & lying[:-1]] < REPOSE + 0.2)


def test_cliff_faces_step_steep_ground_drop_aprons_and_mark_cliff_and_scree() -> None:
    ground = bank(0.8)
    mask = np.ones_like(ground)
    cliffs = cliff_faces(ground, CELL, mask, ErosionOptions())
    run = np.diff(cliffs.heights[48]) / CELL
    assert run.max() > 1.2
    assert cliffs.cliff.max() > 0.9
    assert cliffs.scree.max() > 0.9
    # Debris lies at and below the foot (x = 100 m is column 20), above the old ground.
    assert (cliffs.heights - ground)[48, 18:23].max() > 0.5
    assert np.abs(cliffs.heights - ground).max() <= CLIFF_CUT_M + 1e-9
    # Gentle ground and the flats far from the bank are left alone.
    assert np.array_equal(cliffs.heights[:, :12], ground[:, :12])
    gentle = cliff_faces(bank(0.2), CELL, mask, ErosionOptions())
    np.testing.assert_array_equal(gentle.heights, bank(0.2))
    assert gentle.cliff.max() == 0.0
    assert gentle.scree.max() == 0.0


def test_the_mask_holds_the_ground_still_but_its_steep_slopes_are_still_bare() -> None:
    ground = bank(0.8)
    held = cliff_faces(ground, CELL, np.zeros_like(ground), ErosionOptions())
    np.testing.assert_array_equal(held.heights, ground)
    assert held.cliff.max() > 0.9
    assert held.scree.max() == 0.0
    off = cliff_faces(ground, CELL, np.ones_like(ground), ErosionOptions(strength=0.0))
    np.testing.assert_array_equal(off.heights, ground)
    assert off.cliff.max() == 0.0
    seeded = cliff_faces(ground, CELL, np.ones_like(ground), ErosionOptions(seed=5))
    again = cliff_faces(ground, CELL, np.ones_like(ground), ErosionOptions(seed=5))
    np.testing.assert_array_equal(seeded.heights, again.heights)
