"""Distance to the road and lap distance, as the run-off's wear sees it (T-58)."""

import numpy as np
import pytest

from runoff_builders import straight_edges
from stb_plus.runoff import TrackEdges
from stb_plus.runoff.field import EDGE_STEP_M, REACH_M, bilinear, edge_field


def test_track_edges_resamples_both_edges_with_their_lap_distance():
    edges = straight_edges(length=100.0)
    gaps = np.linalg.norm(np.diff(edges.points[edges.points[:, 0] < 0], axis=0), axis=1)
    assert gaps.max() <= EDGE_STEP_M + 1e-9
    assert set(np.round(edges.points[:, 0], 6)) == {-5.0, 5.0}
    assert np.allclose(edges.s, edges.points[:, 1])


def test_edge_field_measures_the_distance_and_the_lap_distance():
    field = edge_field(straight_edges(), (8.0, 20.0, 10.0, 10.0))
    distance, s = field.sample(np.array([12.0, 9.0]), np.array([30.0, 25.5]))
    assert distance == pytest.approx([7.0, 4.0], abs=0.01)
    assert s == pytest.approx([30.0, 25.5], abs=0.3)


def test_edge_field_caps_the_distance_when_no_edge_is_near():
    far = edge_field(straight_edges(), (500.0, 500.0, 4.0, 4.0))
    assert (far.distance == REACH_M).all()
    assert (far.s == 0).all()
    empty = TrackEdges(np.zeros((0, 2)), np.zeros(0))
    assert (edge_field(empty, (0.0, 0.0, 2.0, 2.0)).distance == REACH_M).all()


def test_bilinear_interpolates_and_clamps():
    grid = np.array([[0.0, 1.0], [2.0, 3.0]])
    assert bilinear(grid, np.array([0.5, -1.0, 5.0]), np.array([0.5, 0.0, 1.0])) == pytest.approx(
        [1.5, 0.0, 3.0]
    )
    assert bilinear(np.array([[4.0]]), np.array([0.3]), np.array([0.7])) == pytest.approx([4.0])
