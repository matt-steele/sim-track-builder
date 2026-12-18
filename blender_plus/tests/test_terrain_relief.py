"""The ground's relief raster and the ambient occlusion baked from it (T-81; FR-9)."""

import numpy as np
import pytest

from stb_plus.terrain import MacroFrame, ground_relief
from stb_plus.terrain.relief import (
    MAX_SUBDIVISIONS,
    ambient_light,
    box_mean,
    push_pull,
    sample_grid,
    splat,
    surface_samples,
    upsample,
)

FRAME = MacroFrame(0.0, 0.0, 64.0)


def test_splat_sums_points_per_texel_and_drops_outsiders():
    points = np.array([[1.0, 2.0, 1.0], [1.5, 4.0, 1.5], [40.0, 1.0, 9.0], [99.0, 5.0, 1.0]])
    total, count = splat(FRAME, 8, points)
    assert total[0, 0] == 6.0
    assert count[0, 0] == 2.0
    assert total[1, 5] == 1.0
    assert count.sum() == 3.0


def test_push_pull_keeps_own_texels_and_fills_holes_smoothly():
    total = np.zeros((8, 8))
    count = np.zeros((8, 8))
    total[0, 0], count[0, 0] = 10.0, 1.0
    total[7, 7], count[7, 7] = 30.0, 1.0
    filled = push_pull(total, count)
    assert filled[0, 0] == 10.0
    assert filled[7, 7] == 30.0
    assert 10.0 < filled[3, 4] < 30.0
    with pytest.raises(ValueError, match="no ground points"):
        push_pull(np.zeros((4, 4)), np.zeros((4, 4)))


def test_upsample_interpolates_between_texel_centres():
    out = upsample(np.array([[0.0, 4.0], [8.0, 12.0]]))
    assert out.shape == (4, 4)
    assert out[0].tolist() == [0.0, 1.0, 3.0, 4.0]
    assert out[:, 0].tolist() == [0.0, 2.0, 6.0, 8.0]
    stacked = upsample(np.zeros((2, 2, 3)))
    assert stacked.shape == (4, 4, 3)


def test_box_mean_averages_a_square_with_edges_repeated():
    row = np.arange(5.0)[None, :].repeat(3, axis=0)
    assert box_mean(row, 1)[0].tolist() == pytest.approx([1 / 3, 1.0, 2.0, 3.0, 11 / 3])
    assert np.array_equal(box_mean(row, 0), row)


def test_ambient_light_darkens_a_hollow_and_leaves_flat_ground_lit():
    flat = np.zeros((32, 32))
    assert np.array_equal(ambient_light(flat, 1.0, (4.0,)), np.ones((32, 32)))
    hollow = flat.copy()
    hollow[14:18, 14:18] = -3.0
    light = ambient_light(hollow, 1.0, (4.0, 8.0))
    assert light[16, 16] < 0.9
    assert light[0, 0] == 1.0
    assert light.min() >= 0.0


def test_ground_relief_bakes_light_and_samples_it_anywhere():
    xs = np.arange(0.0, 64.0, 1.0)
    x, z = np.meshgrid(xs, xs)
    y = np.where(np.hypot(x - 32.0, z - 32.0) < 6.0, -4.0, 0.0)
    relief = ground_relief(FRAME, np.c_[x.ravel(), y.ravel(), z.ravel()], 64)
    assert relief.heights.shape == (64, 64)
    assert relief.light_at(np.array([32.0]), np.array([32.0]))[0] < 0.9
    corner = relief.light_at(np.array([[-50.0, 1.0]]), np.array([[-50.0, 1.0]]))
    assert corner.shape == (1, 2)
    assert corner[0, 0] == pytest.approx(relief.light[0, 0])
    with pytest.raises(ValueError, match="power of two"):
        ground_relief(FRAME, np.zeros((1, 3)), 48)


def test_surface_samples_fill_triangles_to_the_spacing():
    positions = np.array([[0.0, 0.0, 0.0], [10.0, 1.0, 0.0], [0.0, 2.0, 10.0]])
    points = surface_samples(positions, np.array([[0, 1, 2]]), 1.0)
    assert np.array_equal(points[:3], positions)
    assert len(points) > 60  # about half of an 11 x 11 grid
    assert points[:, 0].min() >= 0.0
    assert (points[:, 0] + points[:, 2]).max() <= 10.0 + 1e-9
    # Heights are the plane's: y = 0.1 x + 0.2 z.
    assert np.allclose(points[:, 1], 0.1 * points[:, 0] + 0.2 * points[:, 2])


def test_surface_samples_cap_huge_triangles_and_refuse_a_bad_spacing():
    positions = np.array([[0.0, 0.0, 0.0], [1e5, 0.0, 0.0], [0.0, 0.0, 1e5]])
    points = surface_samples(positions, np.array([[0, 1, 2]]), 1.0)
    assert len(points) <= (MAX_SUBDIVISIONS + 1) ** 2
    assert np.array_equal(surface_samples(positions, np.zeros((0, 3), dtype=int), 1.0), positions)
    with pytest.raises(ValueError, match="positive"):
        surface_samples(positions, np.array([[0, 1, 2]]), 0.0)


def test_sample_grid_reads_bilinear_and_clamps_outside():
    grid = np.tile(np.arange(4.0), (4, 1))
    frame = MacroFrame(0.0, 0.0, 4.0)
    values = sample_grid(grid, frame, np.array([0.5, 2.0, 99.0]), np.array([1.0, 1.0, 1.0]))
    assert values.tolist() == [0.0, 1.5, 3.0]
