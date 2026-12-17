"""Height queries on triangles."""

import numpy as np
import pytest

from stb_plus.core.surface_index import SurfaceIndex, triangles_of

SLOPE = np.array(
    [[[0, 0, 0], [10, 1, 0], [10, 1, 10]], [[0, 0, 0], [10, 1, 10], [0, 0, 10]]], float
)


def test_hit_interpolates_height_and_returns_an_up_normal():
    hit = SurfaceIndex(SLOPE).hit(5.0, 5.0)
    assert hit is not None
    assert hit.position[1] == pytest.approx(0.5)
    assert hit.normal[1] > 0
    assert np.linalg.norm(hit.normal) == pytest.approx(1.0)


def test_downward_wound_triangles_still_give_an_up_normal():
    flipped = SLOPE[:, ::-1, :]
    hit = SurfaceIndex(flipped).hit(5.0, 5.0)
    assert hit is not None
    assert hit.normal[1] > 0


def test_miss_outside_and_on_vertical_triangles():
    assert SurfaceIndex(SLOPE).hit(20.0, 5.0) is None
    wall = np.array([[[0, 0, 0], [0, 5, 0], [0, 0, 5]]], float)
    assert SurfaceIndex(wall).hit(0.0, 1.0) is None


def test_overlap_returns_the_highest_surface():
    low = SLOPE.copy()
    high = SLOPE.copy()
    high[:, :, 1] += 5
    hit = SurfaceIndex(np.concatenate([low, high])).hit(2.0, 2.0)
    assert hit is not None
    assert hit.position[1] == pytest.approx(5.2)


def test_triangles_of_gathers_corners_by_index():
    positions = np.array([[0, 0, 0], [1, 0, 0], [1, 0, 1], [0, 0, 1]], float)
    triangles = triangles_of(positions, np.array([0, 1, 2, 0, 2, 3], np.uint16))
    assert triangles.shape == (2, 3, 3)
    assert triangles[1].tolist() == [[0, 0, 0], [1, 0, 1], [0, 0, 1]]
