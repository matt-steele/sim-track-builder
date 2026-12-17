"""Terrain rings: hull, grown loops and the zipper between them (FR-18)."""

import numpy as np
import pytest

from stb_plus.terrain.rings import (
    Ring,
    border_ring,
    convex_hull,
    grown_ring,
    perimeter,
    zipper,
)

SQUARE = np.array([[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]])


def signed_area(points):
    e, n = points[:, 0], points[:, 1]
    return 0.5 * float(np.sum(e * np.roll(n, -1) - np.roll(e, -1) * n))


def test_hull_is_anticlockwise_without_inner_or_collinear_points():
    points = np.vstack([SQUARE, [[5.0, 5.0], [5.0, 0.0], [10.0, 5.0]]])
    hull = convex_hull(points)
    assert len(hull) == 4
    assert signed_area(hull) == pytest.approx(100.0)


def test_hull_refuses_too_few_or_collinear_points():
    with pytest.raises(ValueError, match="three"):
        convex_hull(SQUARE[:2])
    with pytest.raises(ValueError, match="collinear"):
        convex_hull(np.array([[0.0, 0.0], [1.0, 1.0], [2.0, 2.0]]))


def test_perimeter_ends_with_the_full_length():
    assert list(perimeter(SQUARE)) == [0.0, 10.0, 20.0, 30.0, 40.0]


def test_border_ring_starts_at_the_smallest_u_and_keeps_order():
    loop = np.array([[10.0, 5.0], [10.0, 10.0], [0.0, 10.0], [0.0, 0.0], [5.0, 0.0], [10.0, 0.0]])
    hull = convex_hull(loop)
    ring = border_ring(loop, hull)
    assert ring.distance_m == 0.0
    assert np.all(np.diff(ring.u) >= 0.0)
    assert ring.u[0] == pytest.approx(0.0)
    assert {tuple(p) for p in ring.plan} == {tuple(p) for p in loop}


def test_grown_ring_lies_at_its_distance_with_round_corners():
    ring = grown_ring(SQUARE, 5.0, 1.0)
    inside = np.clip(ring.plan, 0.0, 10.0)
    assert np.allclose(np.linalg.norm(ring.plan - inside, axis=1), 5.0)
    assert np.all(np.diff(ring.u) > 0.0)
    assert signed_area(ring.plan) == pytest.approx(100.0 + 4 * 50.0 + np.pi * 25.0, rel=0.01)


def test_coarse_spacing_keeps_one_step_per_corner():
    ring = grown_ring(SQUARE, 1.0, 50.0)
    assert len(ring.u) == 8  # each corner arc's two ends, no edge points


def test_zipper_covers_the_band_once_and_faces_up():
    inner = border_ring(SQUARE, SQUARE)
    outer = grown_ring(SQUARE, 3.0, 2.0)
    pairs = zipper(inner, outer, 40.0)
    assert len(pairs) == len(inner.u) + len(outer.u)
    points = [inner.plan, outer.plan]
    corners = np.array([[points[r][v] for r, v in tri] for tri in pairs])
    a, b, c = corners[:, 0], corners[:, 1], corners[:, 2]
    doubled = (b[:, 0] - a[:, 0]) * (c[:, 1] - a[:, 1]) - (b[:, 1] - a[:, 1]) * (c[:, 0] - a[:, 0])
    assert np.all(doubled > 0.0)
    band = signed_area(outer.plan) - 100.0
    assert float(doubled.sum()) / 2.0 == pytest.approx(band)


def test_zipper_of_rings_with_one_vertex_each_side_closes():
    inner = Ring(np.array([[0.0, 0.0]]), np.array([0.0]), 0.0)
    outer = Ring(np.array([[1.0, 1.0]]), np.array([0.5]), 1.0)
    assert len(zipper(inner, outer, 1.0)) == 2
