"""Conforming the road grid to the physics surface."""

import numpy as np
import pytest

from stb_plus.build import conform
from stb_plus.build.conform import (
    EDGE_REACH_M,
    LEVEL_REACH_M,
    ConformReport,
    centre_gaps,
    first_hits,
    heights_under,
    level_positions,
    within_tolerance,
)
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


def two_decks(low=0.0, high=8.6, half=10.0):
    """A road at `low` with a bridge deck at `high` over the same ground (T-69)."""
    under, over = plane(low, half), plane(high, half)
    return SurfaceIndex(np.concatenate([under.triangles, over.triangles]))


def test_the_road_under_a_bridge_stays_under_it_and_the_deck_stays_on_top():
    # Regression for T-69: the lower road was lifted onto the deck 8.6 m above.
    lower, low_report = conform(grid([-2, 0, 2], [0, 2], y=0.3), two_decks())
    upper, high_report = conform(grid([-2, 0, 2], [0, 2], y=8.4), two_decks())
    assert np.allclose(lower.positions[:, :, 1], 0.0)
    assert np.allclose(upper.positions[:, :, 1], 8.6)
    assert low_report.passed
    assert high_report.passed
    assert low_report.design_max_m == pytest.approx(0.3)


def test_an_edge_pulled_in_under_a_bridge_finds_the_lower_road():
    # The deck is wider than the lower road: the edges past it must not jump up to it.
    lower, deck = plane(0.0), plane(8.6, half=30.0)
    surface = SurfaceIndex(np.concatenate([lower.triangles, deck.triangles]))
    xs = [-10.0 - EDGE_REACH_M / 2, 0, 10.0 + EDGE_REACH_M / 2]
    road, report = conform(grid(xs, [0, 2], y=0.1), surface)
    assert report.pulled_in == 4
    assert np.allclose(road.positions[:, :, 1], 0.0)


def test_level_positions_ignore_a_surface_beyond_the_level_reach():
    surface = plane(height=5.0)
    points = np.array(
        [[0.0, 5.0 - LEVEL_REACH_M / 2, 0.0], [0.0, 5.0 - LEVEL_REACH_M * 2, 0.0], [50.0, 5.0, 0.0]]
    )
    found = level_positions(surface, points)
    assert found[0, 1] == pytest.approx(5.0)
    assert np.isnan(found[1:]).all()


def test_heights_under_gives_nan_where_nothing_is_below():
    heights = heights_under(plane(height=3.0), np.array([[0, 2.5, 0], [50, 2.5, 0]], float))
    assert heights[0] == pytest.approx(3.0)
    assert np.isnan(heights[1])


def test_centre_gaps_include_the_closing_quads_on_a_lap():
    surface = plane()
    assert len(centre_gaps(grid([-1, 1], [0, 1, 2]), surface)) == 2
    assert len(centre_gaps(grid([-1, 1], [0, 1, 2], closed=True), surface)) == 3


def test_first_hits_takes_the_first_allowed_candidate_with_surface_under_it():
    # T-72: candidates are tried in order; a disallowed hit is skipped.
    surface = plane(height=2.0, half=1.0)
    candidates = np.array(
        [
            [[5.0, 0, 0], [0.5, 0, 0], [0.2, 0, 0]],  # second hits
            [[0.1, 0, 0], [0.3, 0, 0], [9.0, 0, 0]],  # first hits but is not allowed
            [[5.0, 0, 0], [6.0, 0, 0], [7.0, 0, 0]],  # none hits
        ]
    )
    allowed = np.array([[True] * 3, [False, True, True], [True] * 3])
    step, position = first_hits(surface, candidates, allowed)
    assert step.tolist() == [1, 1, -1]
    assert position[0].tolist() == pytest.approx([0.5, 2.0, 0.0])
    assert np.isnan(position[2]).all()


def test_tolerance_tests_allow_for_float_rounding():
    assert within_tolerance(0.01000014664779414, 0.01)
    assert not within_tolerance(0.0102, 0.01)
    report = ConformReport(0.4, 0.05, 0.01000014664779414, 0, 0, 0.01)
    assert report.passed
    assert report.problems == []


def test_the_road_stays_on_its_own_surface_and_falls_back_only_where_it_has_none():
    # A lane 2 cm up overlaps the road's right edge, and the left edge runs past the road
    # onto a kerb: the overlap keeps the road; only the kerb edge takes the fallback.
    road = plane(0.0, half=5.0)
    lane = SurfaceIndex(np.array([[[3, 0.02, -5], [9, 0.02, -5], [9, 0.02, 5]]], float))
    kerb = SurfaceIndex(
        np.array(
            [
                [[-9, 0.0, -9], [-5, 0.0, -9], [-5, 0.0, 9]],
                [[-9, 0.0, -9], [-5, 0.0, 9], [-9, 0.0, 9]],
            ],
            float,
        )
    )
    fallback = SurfaceIndex(np.concatenate([lane.triangles, kerb.triangles]))
    xs = [-6.0, 0.0, 4.5]
    result, report = conform(grid(xs, [0, 2]), road, 0.01, fallback)
    assert report.misses == 0
    assert np.allclose(result.positions[:, :, 1], 0.0)
    assert report.passed
