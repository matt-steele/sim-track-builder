"""The small relief of bare rock and scree: thin beds, fissures, blocks and rubble."""

from __future__ import annotations

import numpy as np

from stb_plus.terrain.crannies import (
    FISSURE_M,
    THIN_BED_M,
    fissures,
    rock_detail,
    thin_beds,
)

SIDE = 128
TEXEL = 1.25
AXES = (np.arange(SIDE) * TEXEL, np.arange(SIDE) * TEXEL)


def face() -> np.ndarray:
    """A steep face rising 1.5 m per metre to the east."""
    return np.tile(AXES[0] * 1.5, (SIDE, 1))


def test_thin_beds_step_the_heights_and_average_out() -> None:
    heights = np.linspace(0.0, 10 * THIN_BED_M, 4001)[:-1]
    change = thin_beds(heights)
    assert abs(change.mean()) < 0.01
    stepped = heights + change
    run = np.diff(stepped) / np.diff(heights)
    assert run.min() < 0.2
    assert run.max() > 2.0


def test_fissures_cut_grooves_across_a_face_that_run_up_it() -> None:
    cut = fissures(face(), AXES, 0)
    assert cut.max() <= 0.0
    assert cut.min() < -0.5 * FISSURE_M
    # Grooves change fast along the face (north to south here) and slowly up it.
    along = np.abs(np.diff(cut, axis=0)).mean()
    up = np.abs(np.diff(cut, axis=1)).mean()
    assert along > 2.0 * up


def test_rock_detail_is_zero_on_soil_and_follows_cliff_and_scree() -> None:
    heights = face()
    none = np.zeros((2, SIDE, SIDE))
    np.testing.assert_array_equal(rock_detail(heights, none, AXES), np.zeros((SIDE, SIDE)))
    cliff = none.copy()
    cliff[0] = 1.0
    scree = none.copy()
    scree[1] = 1.0
    rough = rock_detail(heights, cliff, AXES)
    rubble = rock_detail(heights, scree, AXES)
    assert np.ptp(rough) > 1.0
    assert 0.0 < np.ptp(rubble) < np.ptp(rough)
    np.testing.assert_array_equal(rock_detail(heights, cliff, AXES, seed=0), rough)
    assert not np.array_equal(rock_detail(heights, cliff, AXES, seed=1), rough)
