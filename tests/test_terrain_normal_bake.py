"""The baked normal map: the relief the terrain's triangles lose, at the terrain's UVs."""

from __future__ import annotations

import numpy as np

from stb_plus.terrain import WorkingGrid
from stb_plus.terrain.normal_bake import (
    FINE_PX,
    GROOVE_M,
    LOST_LIMIT_M,
    MIN_REFINE,
    bake_relief_normal,
    fine_heights,
    lost_relief,
    normal_map,
    refine_for,
    refined,
)
from stb_plus.terrain.paint import MacroFrame

SIDE = 64
FRAME = MacroFrame(0.0, 0.0, 320.0)
FLAT = (128, 128, 255, 255)
REFINE = FINE_PX // SIDE
MID = SIDE * REFINE // 2


def _grid(mask: float = 1.0, cliff: float = 0.0) -> WorkingGrid:
    """A grid whose erosion cut a 3 m gully along column 32 of a flat base at 10 m.

    `cliff` marks every cell that much bare rock.
    """
    x, _ = FRAME.texel_centres(SIDE)
    base = np.full((SIDE, SIDE), 10.0)
    gully = base - 3.0 * np.exp(-(((x - 160.0) / 12.0) ** 2))
    flow = np.where(np.abs(x - 160.0) < 5.0, 1.0, 0.0)
    rock, zero = np.full((SIDE, SIDE), cliff), np.zeros((SIDE, SIDE))
    return WorkingGrid(FRAME, base, gully, flow, np.full((SIDE, SIDE), mask), rock, zero)


def _flat_mesh_points() -> np.ndarray:
    """Samples of a mesh that kept the base's 10 m everywhere (it lost the gully)."""
    x, z = FRAME.texel_centres(SIDE)
    return np.c_[x.ravel(), np.full(x.size, 10.0), z.ravel()]


def test_a_slope_tilts_the_normal_against_the_rise() -> None:
    u = np.tile(np.arange(8.0), (8, 1))
    east = normal_map(u, 1.0)
    assert east.shape == (8, 8, 4)
    assert east.dtype == np.uint8
    assert east[4, 4, 0] < 128
    assert east[4, 4, 1] in (127, 128)
    assert east[4, 4, 3] == 255
    south = normal_map(u.T, 1.0)
    assert south[4, 4, 1] < 128
    assert south[4, 4, 0] in (127, 128)
    assert tuple(normal_map(np.zeros((4, 4)), 1.0)[0, 0]) == FLAT


def test_fine_heights_refine_the_grid_and_sink_the_beds_only_where_erosion_ran() -> None:
    fine = fine_heights(_grid())
    assert fine.shape == (SIDE * REFINE, SIDE * REFINE)
    assert fine[MID, MID] < 7.0 - 0.5 * GROOVE_M
    np.testing.assert_array_equal(fine_heights(_grid(), seed=0), fine)
    assert not np.array_equal(fine_heights(_grid(), seed=1), fine)
    # Where erosion was not allowed, the refined grid is the eroded grid, to the bit.
    still = fine_heights(_grid(mask=0.0))
    assert still[MID, 4] == 10.0


def test_the_refined_grid_reaches_the_relief_map_but_never_past_it_on_big_grids() -> None:
    assert refine_for(512) * 512 == FINE_PX
    assert refine_for(256) * 256 == FINE_PX
    assert refine_for(1024) == MIN_REFINE
    assert refine_for(4096) == MIN_REFINE
    image = np.arange(16.0).reshape(4, 4)
    fine = refined(image)
    assert fine.shape == (FINE_PX, FINE_PX)
    assert np.isclose(fine.mean(), image.mean())


def test_bare_rock_roughens_the_fine_heights_only_where_erosion_ran() -> None:
    soil = fine_heights(_grid())
    rock = fine_heights(_grid(cliff=1.0))
    assert np.ptp(rock[:, :8] - soil[:, :8]) > 1.0
    held = fine_heights(_grid(mask=0.0, cliff=1.0))
    np.testing.assert_array_equal(held, fine_heights(_grid(mask=0.0)))


def test_lost_relief_is_what_the_mesh_does_not_carry() -> None:
    points = _flat_mesh_points()
    lost = lost_relief(_grid(), points)
    assert lost[MID, MID] < -2.5
    assert np.abs(lost[:, 0]).max() == 0.0
    assert np.abs(lost[-1]).max() == 0.0
    assert np.abs(lost).max() <= LOST_LIMIT_M
    assert np.abs(lost_relief(_grid(mask=0.0), points)).max() == 0.0


def test_the_bake_shows_the_gullys_walls_and_is_flat_elsewhere() -> None:
    wide = MacroFrame(-160.0, -160.0, 640.0)
    baked = bake_relief_normal(_grid(), _flat_mesh_points(), wide, 128)
    assert baked.shape == (128, 128, 4)
    row = baked[64]
    # The gully runs along kn5 z at x = 160: its west wall falls east, its east wall west.
    assert row[62, 0] > 140
    assert row[66, 0] < 116
    assert row[62, 2] < 255
    assert tuple(baked[64, 2]) == FLAT
    assert tuple(baked[2, 64]) == FLAT
