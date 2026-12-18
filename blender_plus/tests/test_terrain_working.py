"""The working grid: the ground as a raster, eroded outside the border only."""

from __future__ import annotations

import numpy as np
import pytest

from stb_plus.terrain import (
    ErosionOptions,
    TerrainOptions,
    TerrainSources,
    build_terrain,
    terrain_shape,
    working_grid,
)
from stb_plus.terrain.working import (
    FADE_IN_M,
    FADE_OUT_M,
    MARGIN_M,
    UNTIL_M,
    erosion_mask,
    work_frame,
)
from terrain_builders import sheet

QUICK = ErosionOptions(steps=30, thermal_steps=3)
HULL = np.array([[-100.0, -100.0], [100.0, -100.0], [100.0, 100.0], [-100.0, 100.0]])
HILLS = terrain_shape({"relief": {"heightM": 25.0, "featureM": 200.0, "roughness": 0.5, "seed": 2}})


def test_the_frame_holds_the_hull_and_the_reach_with_fine_enough_cells() -> None:
    frame, side = work_frame(HULL)
    reach = UNTIL_M + FADE_OUT_M + MARGIN_M
    assert frame.size_m == pytest.approx(200.0 + 2 * reach)
    assert (frame.x0, frame.z0) == pytest.approx((-100.0 - reach, -100.0 - reach))
    assert side == 256
    assert frame.size_m / side <= 8.0
    # A long hull is centred in its square; a huge one stops at the largest side.
    long_frame, _ = work_frame(HULL * np.array([10.0, 1.0]))
    assert long_frame.z0 == pytest.approx(-long_frame.size_m / 2.0)
    assert work_frame(HULL * 100.0)[1] == 1024
    assert work_frame(HULL * 0.01)[1] == 256


def test_the_mask_is_zero_inside_the_border_and_far_out_and_one_between() -> None:
    frame, side = work_frame(HULL)
    mask = erosion_mask(frame, side, HULL)
    x, z = frame.texel_centres(side)
    out = np.hypot(np.maximum(np.abs(x) - 100.0, 0.0), np.maximum(np.abs(z) - 100.0, 0.0))
    assert mask[out == 0.0].max() == 0.0
    assert mask[(out > FADE_IN_M) & (out < UNTIL_M - 40.0)].min() == 1.0
    assert mask[out > UNTIL_M + FADE_OUT_M].max() == 0.0
    assert max(mask[0].max(), mask[-1].max(), mask[:, 0].max(), mask[:, -1].max()) == 0.0
    assert 0.0 < mask[(out > 5.0) & (out < 20.0)].max() < 0.5


def test_the_working_grid_erodes_the_terrain_and_reports_it() -> None:
    ground = sheet((-100.0, 100.0, -100.0, 100.0), 10, 5.0)
    plain = build_terrain(
        [ground], TerrainSources(shape=HILLS), TerrainOptions(reach_m=900.0, erosion=None)
    )
    work = working_grid([(plain.positions, plain.triangles), ground], plain.hull, QUICK)
    assert work.base.shape == work.eroded.shape == work.flow.shape == work.mask.shape
    assert work.cell_m == pytest.approx(work.frame.size_m / work.base.shape[0])
    change = work.eroded - work.base
    assert change[work.mask == 0.0].tolist() == [0.0] * int((work.mask == 0.0).sum())
    assert change.min() < -0.1
    # The change read back at points: none on the editor's ground, some outside it.
    assert work.change_at(np.array([0.0, 50.0]), np.array([0.0, -50.0])).tolist() == [0.0, 0.0]
    low = np.unravel_index(np.argmin(change), change.shape)
    x, z = work.frame.texel_centres(change.shape[0])
    assert work.change_at(x[low], z[low]) == pytest.approx(change.min())
    summary = work.summary()
    assert summary["side"] == 256
    assert summary["deepestCutM"] > 0.1
    assert 0.0 < summary["erodedShare"] < 1.0
    assert summary["highestFillM"] >= 0.0
    assert work.cliff.shape == work.scree.shape == work.base.shape
    hectares = work.cell_m**2 / 1e4
    assert summary["cliffHa"] == round(float((work.cliff > 0.5).sum()) * hectares, 2)
    assert summary["screeHa"] == round(float((work.scree > 0.5).sum()) * hectares, 2)


def test_the_working_grid_needs_ground_inside_it() -> None:
    far = sheet((9000.0, 9100.0, 9000.0, 9100.0), 2)
    with pytest.raises(ValueError, match="no ground points"):
        working_grid([far], HULL, QUICK)


def test_an_eroded_terrain_keeps_its_border_and_moves_only_outside_it() -> None:
    ground = sheet((-100.0, 100.0, -100.0, 100.0), 10, 5.0)
    options = TerrainOptions(reach_m=900.0, erosion=QUICK)
    plain = build_terrain(
        [ground], TerrainSources(shape=HILLS), TerrainOptions(reach_m=900.0, erosion=None)
    )
    eroded = build_terrain([ground], TerrainSources(shape=HILLS), options)
    assert plain.work is None
    assert plain.masks is None
    assert eroded.work is not None
    assert eroded.masks is not None
    assert eroded.masks.frame == eroded.work.frame
    assert np.array_equal(eroded.triangles, plain.triangles)
    moved = eroded.positions[:, 1] - plain.positions[:, 1]
    count = eroded.border_count
    assert np.array_equal(eroded.positions[:count], plain.positions[:count])
    assert np.array_equal(eroded.positions[:, [0, 2]], plain.positions[:, [0, 2]])
    assert np.abs(moved).max() > 0.1
    # The first ring barely moves (the seam), the far rings not at all.
    assert np.abs(moved[eroded.distance_m < 5.0]).max() < 0.05
    assert np.abs(moved[eroded.distance_m > UNTIL_M + FADE_OUT_M + 20.0]).max() == 0.0


def test_strength_zero_builds_the_terrain_without_a_working_grid() -> None:
    ground = sheet((-100.0, 100.0, -100.0, 100.0), 4)
    options = TerrainOptions(reach_m=100.0, erosion=ErosionOptions(strength=0.0))
    assert build_terrain([ground], TerrainSources(), options).work is None


def test_without_a_heightmap_the_shape_carries_the_land_on_and_is_named() -> None:
    ground = sheet((-100.0, 100.0, -100.0, 100.0), 10, 5.0)
    options = TerrainOptions(reach_m=900.0, relief_detail=False, erosion=None)
    flat = build_terrain([ground], TerrainSources(), options)
    shaped = build_terrain([ground], TerrainSources(shape=HILLS), options)
    assert flat.height_sources == ("border heights", "flat")
    assert shaped.height_sources == ("relief, points and curves",) * 2
    assert np.ptp(flat.positions[:, 1]) == pytest.approx(0.0)
    assert np.ptp(shaped.positions[:, 1]) > 10.0
    # The seam still holds: the ring next to the border starts at the border's height.
    near = shaped.distance_m < 3.0
    assert np.abs(shaped.positions[near, 1] - 5.0).max() < 1.0


def test_the_bay_of_a_concave_border_is_not_eroded() -> None:
    # Reviewer's note on PR 1: a pocket inside the border's hull is filled from border
    # vertices alone, so nothing in the bay of a U-shaped ground may move.
    arms = [
        sheet((-100.0, -40.0, -100.0, 100.0), 6, 5.0),
        sheet((40.0, 100.0, -100.0, 100.0), 6, 5.0),
        sheet((-40.0, 40.0, -100.0, -40.0), 6, 5.0),
    ]
    assert erosion_mask(*work_frame(HULL), HULL).max() == pytest.approx(1.0)
    bay = sheet((-40.0, 40.0, -40.0, 100.0), 6, 9.0)
    work = working_grid([*arms, bay], HULL, QUICK)
    x, z = work.frame.texel_centres(work.base.shape[0])
    inside = (np.abs(x) < 40.0) & (z > -40.0) & (z < 100.0)
    assert inside.any()
    assert np.abs(work.mask[inside]).max() == 0.0
    assert np.abs((work.eroded - work.base)[inside]).max() == 0.0
