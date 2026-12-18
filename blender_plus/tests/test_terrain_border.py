"""The editor's ground border: the loop the terrain meets (FR-18)."""

import numpy as np
import pytest

from stb_plus.terrain import BorderError, ground_border
from stb_plus.terrain.border import _walk_outer
from terrain_builders import sheet


def plan_area(loop):
    e, n = loop[:, 0], -loop[:, 2]
    return 0.5 * float(np.sum(e * np.roll(n, -1) - np.roll(e, -1) * n))


def test_two_sheets_weld_into_one_square_loop():
    left = sheet((0.0, 10.0, 0.0, 20.0), 2)
    right = sheet((10.0, 20.0, 0.0, 20.0), 2)
    loop = ground_border([left, right])
    # 4 sides of 20 m, vertices every 5 or 10 m: 12 boundary vertices.
    assert len(loop) == 12
    assert plan_area(loop) == pytest.approx(400.0)  # positive: anticlockwise


def test_border_keeps_the_exact_coordinates():
    positions, triangles = sheet((0.1, 9.7, -3.3, 5.9), 3, height=2.125)
    loop = ground_border([(positions, triangles)])
    as_rows = {tuple(p) for p in positions}
    assert all(tuple(p) in as_rows for p in loop)


def test_a_hole_is_not_the_outer_loop():
    positions, triangles = sheet((0.0, 30.0, 0.0, 30.0), 3)
    # Drop the middle quad: an inner hole the walk must not follow.
    kept = np.delete(triangles, [8, 9], axis=0)
    loop = ground_border([(positions, kept)])
    assert len(loop) == 12
    assert plan_area(loop) == pytest.approx(900.0)


def test_pinched_corner_stays_on_the_outside():
    a = sheet((0.0, 10.0, 0.0, 10.0), 1)
    b = sheet((10.0, 20.0, 10.0, 20.0), 1)  # touches a at one vertex only
    loop = ground_border([a, b])
    assert len(loop) == 8  # the shared corner is walked twice, once per square
    assert plan_area(loop) == pytest.approx(200.0)


def test_degenerate_triangles_are_ignored():
    positions, triangles = sheet((0.0, 10.0, 0.0, 10.0), 1)
    extra = np.array([[0, 0, 1]])
    assert len(ground_border([(positions, np.vstack([triangles, extra]))])) == 4


def test_no_pieces_or_triangles_are_refused():
    with pytest.raises(BorderError, match="no ground"):
        ground_border([])
    with pytest.raises(BorderError, match="no triangles"):
        ground_border([(np.zeros((3, 3)), np.zeros((0, 3), dtype=int))])


def test_all_degenerate_has_no_boundary():
    with pytest.raises(BorderError, match="no boundary"):
        ground_border([(np.zeros((3, 3)), np.array([[0, 1, 2]]))])


def test_walks_that_cannot_close_are_refused():
    plan_points = np.array([[-1.0, 0, 0], [1.0, 0, 0], [0.0, 0, -1.0]])
    with pytest.raises(BorderError, match="not a loop"):
        _walk_outer(plan_points, {0: [1], 1: [0]})
    with pytest.raises(BorderError, match="does not close"):
        _walk_outer(plan_points, {0: [1], 1: [2], 2: [1]})
