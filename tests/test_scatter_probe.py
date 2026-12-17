"""Batched probing of built meshes (T-39; FR-8): same answers as the core's SurfaceIndex."""

import numpy as np
import pytest

from scatter_site import bank, grid_triangles
from stb_plus.core import SurfaceIndex
from stb_plus.scatter import GroundProbe, nearest


def test_probe_agrees_with_surface_index_point_for_point():
    triangles = grid_triangles((-20, 20), (-20, 20), 3.0, lambda x, z: 0.1 * x + 0.05 * z * z)
    probe = GroundProbe(triangles)
    index = SurfaceIndex(triangles)
    rng = np.random.default_rng(1)
    points = rng.uniform(-25, 25, size=(400, 2))
    found = probe.probe(points[:, 0], points[:, 1])
    for (x, z), height, up in zip(points, found.height, found.up, strict=True):
        hit = index.hit(x, z)
        if hit is None:
            assert np.isnan(height)
        else:
            assert height == pytest.approx(hit.position[1], abs=1e-9)
            assert up == pytest.approx(hit.normal[1], abs=1e-9)
    assert found.hit.sum() > 200


def test_the_highest_surface_wins_and_its_slope_is_reported():
    lower = grid_triangles((0, 10), (0, 10), 10.0)
    upper = grid_triangles((0, 10), (0, 10), 10.0, lambda x, z: 5.0 + x)  # 45 degrees
    found = GroundProbe(np.concatenate([lower, upper])).probe(np.array([4.0]), np.array([3.0]))
    assert found.height[0] == pytest.approx(9.0)
    assert found.up[0] == pytest.approx(np.cos(np.radians(45.0)))


def test_vertical_triangles_and_empty_probes_hit_nothing():
    wall = np.array([[[0, 0, 0], [5, 0, 0], [5, 3, 0]]], dtype=float)
    probe = GroundProbe(wall)
    assert len(probe.triangles) == 0
    assert not probe.probe(np.array([2.0]), np.array([0.0])).hit.any()
    empty = GroundProbe(np.zeros((0, 3, 3)))
    assert empty.probe(np.array([1.0, 2.0]), np.array([1.0, 2.0])).hit.tolist() == [False, False]


def test_a_triangle_spanning_many_cells_is_found_in_each():
    big = grid_triangles((-50, 50), (-50, 50), 100.0, bank)
    found = GroundProbe(big, cell_m=4.0).probe(
        np.array([-49.0, 0.0, 49.0]), np.array([-1.0, 0.0, 3.0])
    )
    assert found.hit.all()


def test_nearest_finds_distance_and_index_in_blocks():
    points = np.array([[0.0, 0.0], [10.0, 0.0]])
    queries = np.c_[np.linspace(-1, 11, 1000), np.zeros(1000)]
    distance, index = nearest(queries, points)
    assert distance[0] == pytest.approx(1.0)
    assert index[0] == 0
    assert index[-1] == 1
    assert distance.max() == pytest.approx(5.0, abs=0.01)
    none, missing = nearest(queries[:3], np.zeros((0, 2)))
    assert np.isinf(none).all()
    assert (missing == -1).all()
