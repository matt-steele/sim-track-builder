"""Nearest point in plan (T-72): the cell search gives exactly the brute-force answer."""

import numpy as np
import pytest

from stb_plus.scatter import nearest
from stb_plus.scatter.nearest_points import BRUTE_POINTS, PointCells, brute


def reference(queries, points):
    """Every query against every point; the lowest index wins a tie."""
    gaps = queries[:, None, :] - points[None, :, :]
    squared = np.einsum("ijk,ijk->ij", gaps, gaps)
    index = squared.argmin(axis=1)
    return np.sqrt(squared[np.arange(len(queries)), index]), index


@pytest.mark.parametrize("seed", range(6))
def test_nearest_matches_brute_force_bit_for_bit(seed, monkeypatch):
    # Far queries, near ones, points on a grid (many exact ties) and duplicates.
    rng = np.random.default_rng(seed)
    points = rng.uniform(-300, 300, (int(rng.integers(BRUTE_POINTS + 1, 2000)), 2))
    queries = rng.uniform(-900, 900, (700, 2))
    if seed % 2:
        points, queries = np.round(points / 8) * 8, np.round(queries / 8) * 8
    monkeypatch.setattr("stb_plus.scatter.nearest_points.QUERY_BLOCK", 61)
    distance, index = nearest(queries, points)
    expected_distance, expected_index = reference(queries, points)
    assert index.tolist() == expected_index.tolist()
    assert distance.tolist() == expected_distance.tolist()


def test_points_along_a_line_like_a_road_edge():
    s = np.linspace(0, 2000, 3000)
    points = np.c_[s, 50 * np.sin(s / 200)]
    queries = np.random.default_rng(9).uniform([-100, -400], [2100, 400], (2000, 2))
    distance, index = PointCells(points, 16.0).nearest(queries)
    expected_distance, expected_index = reference(queries, points)
    assert index.tolist() == expected_index.tolist()
    assert distance.tolist() == expected_distance.tolist()


def test_few_points_are_compared_with_every_query():
    points = np.array([[0.0, 0.0], [3.0, 4.0]])
    distance, index = brute(np.array([[3.0, 0.0], [3.0, 4.0]]), points)
    assert index.tolist() == [0, 1]
    assert distance.tolist() == [3.0, 0.0]
    assert nearest(np.zeros((0, 2)), points)[1].shape == (0,)
