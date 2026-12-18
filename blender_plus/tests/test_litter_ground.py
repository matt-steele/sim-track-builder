"""The scan's relief wraps round the tile, takes cracks, and meshes past its edges."""

from __future__ import annotations

import numpy as np
import pytest

from stb_plus.litter import Cracks, LitterRecipe, Relief, ground_mesh, sample_heights
from stb_plus.litter.ground import crack_depth, ground_relief, resampled


def test_a_scan_repeats_across_the_grid() -> None:
    scan = np.arange(16, dtype=float).reshape(4, 4)
    grid = resampled(scan, 8, 2)
    assert np.array_equal(grid[:4, :4], scan)
    assert np.array_equal(grid[4:, 4:], scan)


def test_cracks_cut_along_cell_edges_and_wrap() -> None:
    depth = crack_depth(64, Cracks(6, 0.02, 0.05), 2.0, 1)
    assert depth.max() == pytest.approx(0.02, abs=0.002)
    assert 0.02 < (depth > 0).mean() < 0.7
    # The step across the tile's edge is no bigger than any step inside it.
    inner = np.abs(np.diff(depth, axis=0)).max()
    assert np.abs(depth[0] - depth[-1]).max() <= inner + 1e-12
    assert not crack_depth(8, Cracks(), 2.0, 1).any()


def test_the_relief_is_centred_and_scaled() -> None:
    recipe = LitterRecipe("scan", 2.0, 32, 1, 0.1, cracks=Cracks(4, 0.01, 0.02))
    relief = ground_relief(np.random.default_rng(0).random((16, 16)), recipe)
    assert relief.heights.shape == (16, 16)
    assert np.ptp(relief.heights) <= 0.1 + 0.01 + 1e-9


def test_heights_wrap_round_the_tile() -> None:
    relief = Relief(np.random.default_rng(1).random((8, 8)), 2.0)
    points = np.array([[0.3, 0.7], [1.1, 1.9]])
    assert np.allclose(
        sample_heights(relief, points), sample_heights(relief, points + np.array([2.0, -2.0]))
    )
    centre = np.array([[0.125, 0.125]])
    assert sample_heights(relief, centre)[0] == pytest.approx(relief.heights[0, 0])


def test_the_mesh_reaches_past_the_tile_with_matching_uvs() -> None:
    relief = Relief(np.zeros((10, 10)), 2.0)
    corners, faces, uvs = ground_mesh(relief)
    assert corners[:, 0].min() < 0.0
    assert corners[:, 0].max() > 2.0
    assert np.allclose(uvs, corners[:, :2] / 2.0)
    a, b, c = corners[faces[:, 0]], corners[faces[:, 1]], corners[faces[:, 2]]
    assert (np.cross(b - a, c - a)[:, 2] > 0).all()
