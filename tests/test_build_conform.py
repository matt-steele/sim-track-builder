"""Conforming the road grid to the physics surface."""

import numpy as np
import pytest

from stb_plus.build import conform
from stb_plus.build.conform import EDGE_REACH_M, centre_gaps, heights_under
from stb_plus.build.road import RoadGrid
from stb_plus.core import SurfaceIndex


def plane(height=0.0, half=10.0, slope=0.0):
    """Two triangles covering [-half, half]^2 in x-z, rising `slope` per metre of x."""
    corners = np.array(
        [[-half, 0, -half], [half, 0, -half], [half, 0, half], [-half, 0, half]], float
    )
    corners[:, 1] = height + slope * corners[:, 0]
    return SurfaceIndex(np.array([corners[[0, 1, 2]], corners[[0, 2, 3]]]))


def grid(xs, zs, y=0.5, closed=False):
    positions = np.array([[[x, y, z] for x in xs] for z in zs], float)
    return RoadGrid(positions, np.zeros((*positions.shape[:2], 2)), np.array(zs, float), closed)


def test_vertices_move_onto_the_surface_and_the_report_passes():
    road, report = conform(grid([-2, 0, 2], [0, 2, 4]), plane(height=0.2, slope=0.01))
    assert road.positions[0, 0, 1] == pytest.approx(0.18)
    assert report.design_max_m == pytest.approx(0.32)
    assert report.after_max_m == pytest.approx(0.0, abs=1e-9)
    assert (report.misses, report.pulled_in, report.passed) == (0, 0, True)


def test_edge_vertices_just_outside_are_pulled_in():
    xs = [-10.0 - EDGE_REACH_M / 2, 0, 10.0 + EDGE_REACH_M / 2]
    road, report = conform(grid(xs, [0, 2]), plane())
    assert report.pulled_in == 4
    assert report.misses == 0
    assert abs(road.positions[0, 0, 0]) <= 10.0


def test_vertices_beyond_reach_are_misses_and_fail():
    _, report = conform(grid([-12, 0, 12], [0, 2]), plane())
    assert report.misses == 4
    assert not report.passed


def test_a_gap_over_tolerance_fails():
    # A crease the grid cannot follow: a ridge between two grid rows.
    ridge = np.array(
        [
            [[-5, 0, 0], [5, 0, 0], [5, 1, 1]],
            [[-5, 0, 0], [5, 1, 1], [-5, 1, 1]],
            [[-5, 1, 1], [5, 1, 1], [5, 0, 2]],
            [[-5, 1, 1], [5, 0, 2], [-5, 0, 2]],
        ],
        float,
    )
    _, report = conform(grid([-1, 1], [0, 2]), SurfaceIndex(ridge))
    assert report.after_max_m == pytest.approx(1.0)
    assert not report.passed


def test_heights_under_gives_nan_where_nothing_is_below():
    heights = heights_under(plane(height=3.0), np.array([[0, 0, 0], [50, 0, 0]], float))
    assert heights[0] == pytest.approx(3.0)
    assert np.isnan(heights[1])


def test_centre_gaps_include_the_closing_quads_on_a_lap():
    surface = plane()
    assert len(centre_gaps(grid([-1, 1], [0, 1, 2]), surface)) == 2
    assert len(centre_gaps(grid([-1, 1], [0, 1, 2], closed=True), surface)) == 3
