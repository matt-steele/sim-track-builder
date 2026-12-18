"""Why and where the road missed the physics (T-78, FR-5, FR-22)."""

import json

import numpy as np
import pytest

from stb_plus.build import conform
from stb_plus.build.conform import (
    EDGE_REACH_M,
    LEVEL_REACH_M,
    ConformReport,
    edge_pairs,
    miss_gaps,
)
from stb_plus.build.conform_misses import (
    LEVEL_REACH,
    MAX_STRETCHES,
    NO_SURFACE,
    MissStretch,
    describe,
    miss_stretches,
    nearest_gaps,
    stretch_dict,
)
from stb_plus.build.road import RoadGrid
from stb_plus.core import SurfaceIndex


def plane(height=0.0, x=(-10.0, 10.0), z=(-10.0, 30.0)):
    """Two level triangles over the x-z box at `height`."""
    c = np.array(
        [[x[0], height, z[0]], [x[1], height, z[0]], [x[1], height, z[1]], [x[0], height, z[1]]]
    )
    return SurfaceIndex(np.array([c[[0, 1, 2]], c[[0, 2, 3]]]))


def grid(heights, xs=(-2.0, 0.0, 2.0)):
    """A straight road along +z, one row per entry of `heights` (2 m apart)."""
    zs = 2.0 * np.arange(len(heights))
    positions = np.array([[[x, h, z] for x in xs] for h, z in zip(heights, zs, strict=True)])
    return RoadGrid(positions, np.zeros((*positions.shape[:2], 2)), zs, closed=False)


def test_nearest_gaps_have_no_level_reach_and_nan_where_nothing_is_under():
    points = np.array([[0.0, 5.0, 0.0], [50.0, 0.0, 0.0]])
    gaps = nearest_gaps(plane(height=0.5), points)
    assert gaps[0] == pytest.approx(4.5)
    assert np.isnan(gaps[1])


def test_a_drifted_design_height_is_a_level_reach_miss_with_its_place():
    # T-78: rows 2 and 3 sit 3 m above the physics; the report says where and how far.
    heights = [0.1, 0.1, 3.0, 3.2, 0.1]
    _, report = conform(grid(heights), plane())
    assert (report.misses, report.level_misses) == (6, 6)
    assert report.level_gap_max_m == pytest.approx(3.2)
    (stretch,) = report.stretches
    assert stretch.reason == LEVEL_REACH
    assert (stretch.s_from_m, stretch.s_to_m, stretch.vertices) == (4.0, 6.0, 6)
    assert stretch.side == "across the road"
    assert stretch.gap_m == pytest.approx(3.2)
    assert stretch.at == pytest.approx((-2.0, 3.2, 6.0))
    assert "more than 2 m from any surface in height, worst 3.20 m" in report.problems[0]


def test_a_road_off_the_physics_in_plan_is_a_no_surface_miss_on_its_side():
    # The physics ends at x = 1: the left column (x = 2) has nothing under it.
    _, report = conform(grid([0.0] * 3), plane(x=(-10.0, 1.0)))
    assert (report.misses, report.level_misses) == (3, 0)
    (stretch,) = report.stretches
    assert (stretch.reason, stretch.side, stretch.gap_m) == (NO_SURFACE, "left edge", None)
    assert "no surface under them" in describe(stretch, LEVEL_REACH_M)


def test_a_passing_road_has_no_stretches_and_no_problems():
    _, report = conform(grid([0.1, 0.2]), plane())
    assert report.stretches == ()
    assert report.problems == []
    assert report.summary()["passed"]


def test_stretches_split_by_cause_and_gaps_in_rows():
    missed = np.array([[1, 0, 0], [1, 0, 0], [0, 0, 0], [0, 0, 1], [0, 0, 1]], bool)
    gaps = np.full(missed.shape, np.nan)
    gaps[3:, 2] = 2.5
    positions = grid([0.0] * 5).positions
    stretches = miss_stretches(positions, np.arange(5.0), missed, gaps)
    assert [(s.reason, s.s_from_m, s.s_to_m, s.side) for s in stretches] == [
        (NO_SURFACE, 0.0, 1.0, "right edge"),
        (LEVEL_REACH, 3.0, 4.0, "left edge"),
    ]


def test_stretches_are_capped_but_the_report_says_so():
    rows = 2 * MAX_STRETCHES + 2
    missed = np.zeros((rows, 3), bool)
    missed[::2, 0] = True  # every other row: a stretch each
    stretches = miss_stretches(
        grid([0.0] * rows).positions, np.arange(float(rows)), missed, np.full((rows, 3), np.nan)
    )
    assert len(stretches) == MAX_STRETCHES
    report = ConformReport(0, 0, 0, int(missed.sum()), 0, 0.01, stretches=stretches)
    assert (
        report.problems[-1] == f"{missed.sum()} missed vertices in all; only the first are listed"
    )


def test_a_gap_over_tolerance_has_a_problem_line():
    report = ConformReport(0.0, 0.0, 0.03, 0, 0, 0.01)
    assert report.problems == [
        "road sits 0.030 m off the physics at a quad centre, over the 0.01 m tolerance"
    ]


def test_summary_and_stretch_dict_are_json_ready():
    stretch = MissStretch(LEVEL_REACH, 1.0, 2.0, 3, "left edge", 2.5, (1.0, 2.0, 3.0))
    report = ConformReport(0.1, 0.05, 0.0, 3, 0, 0.01, 3, 2.5, (stretch,))
    summary = json.loads(json.dumps(report.summary()))
    assert summary["levelMisses"] == 3
    assert summary["stretches"] == [stretch_dict(stretch)]
    assert stretch_dict(stretch)["at"] == [1.0, 2.0, 3.0]
    assert summary["passed"] is False


def test_an_edge_whose_search_found_road_out_of_reach_missed_by_height():
    # T-78: a drifted row on a road a little wider than the physics; its edges have
    # nothing under them, but road 10 cm in, so they count as level-reach misses too.
    xs = (-10.0 - EDGE_REACH_M / 2, 0.0, 10.0 + EDGE_REACH_M / 2)
    _, report = conform(grid([0.1, 3.0, 0.1], xs), plane())
    assert (report.misses, report.level_misses) == (3, 3)
    assert miss_gaps(grid([3.0], xs), plane(), np.ones(3, bool)) == pytest.approx([3.0] * 3)


def test_edge_pairs_name_each_chosen_edge_and_its_neighbour():
    chosen = np.array([True, True, False, False, False, True])
    assert edge_pairs((2, 3), chosen) == [(0, 1), (5, 4)]


def test_misses_only_at_both_edges_say_so():
    missed = np.array([[1, 0, 1]], bool)
    (stretch,) = miss_stretches(grid([0.0]).positions, np.zeros(1), missed, np.full((1, 3), np.nan))
    assert stretch.side == "both edges"
