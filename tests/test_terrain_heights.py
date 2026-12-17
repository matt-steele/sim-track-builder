"""Terrain heights: the document's near the border, real data far out (FR-18)."""

import numpy as np
import pytest

from stb_plus.terrain import GridField, HeightModel, smoothstep, terrain_heights
from stb_plus.terrain.heights import Seam, Spots, circular_mean

BORDER = np.array([[0.0, 10.0, 0.0], [10.0, 10.0, 0.0], [10.0, 10.0, -10.0], [0.0, 10.0, -10.0]])
U = np.array([0.0, 10.0, 20.0, 30.0])


def seam(border=BORDER):
    return Seam(border, U, 40.0)


def spots(points, distance, u=None):
    u = np.zeros(len(points)) if u is None else np.asarray(u, dtype=float)
    return Spots(np.asarray(points, dtype=float), u, np.asarray(distance, dtype=float))


def plane(value):
    return GridField((-1000.0, -1000.0), 100.0, np.full((21, 21), value))


def test_smoothstep_is_flat_at_both_ends():
    assert list(smoothstep(np.array([-1.0, 0.0, 0.5, 1.0, 2.0]))) == [0.0, 0.0, 0.5, 1.0, 1.0]


def test_circular_mean_wraps_round_the_loop():
    values = np.array([3.0, 0.0, 0.0, 0.0, 0.0, 0.0])
    assert list(circular_mean(values, 3)) == pytest.approx([1.0, 1.0, 0.0, 0.0, 0.0, 1.0])
    assert list(circular_mean(values, 1)) == list(values)
    assert circular_mean(values[:5], 99) == pytest.approx(np.full(5, 0.6))


def test_without_sources_the_ground_stays_at_the_border_height():
    points = np.array([[50.0, 50.0], [500.0, -500.0]])
    y = terrain_heights(HeightModel(), seam(), spots(points, [40.0, 700.0]))
    assert y == pytest.approx([10.0, 10.0])


def test_document_heights_are_lifted_to_meet_the_border():
    model = HeightModel(near=plane(3.0))
    y = terrain_heights(model, seam(), spots([[50.0, 0.0]], [20.0]))
    assert y == pytest.approx([10.0])


def test_far_heights_take_over_after_hold_and_blend():
    near = GridField((-1000.0, -1000.0), 100.0, np.tile(np.linspace(0.0, 200.0, 21), (21, 1)))
    model = HeightModel(near=near, far=plane(690.0), hold_m=100.0, blend_m=300.0, settle_m=10.0)
    points = np.array([[-500.0, 0.0], [-500.0, 0.0], [-500.0, 0.0]])
    y = terrain_heights(model, seam(), spots(points, [50.0, 250.0, 450.0]))
    # Near at x = -500: 50 m on the ramp, lifted by the border's datum (10 - 100.5).
    near_y = 50.0 + (10.0 - np.median(near.bilinear(BORDER[:, 0], BORDER[:, 2])))
    assert y[0] == pytest.approx(near_y)
    assert y[1] == pytest.approx(0.5 * near_y + 0.5 * 10.0)
    assert y[2] == pytest.approx(10.0)  # the flat real ground, meeting the border


def test_border_leftovers_follow_the_perimeter_then_fade():
    border = BORDER.copy()
    border[:, 1] = [10.0, 10.0, 10.0, 18.0]  # the fourth vertex is 8 m higher
    model = HeightModel(settle_m=60.0)
    points = [[-1.0, -11.0]] * 4
    y = terrain_heights(
        model, seam(border), spots(points, [0.0, 0.0, 30.0, 60.0], [30, 25, 30, 30])
    )
    assert y[0] == pytest.approx(18.0)  # at the vertex's own place: its height exactly
    assert y[1] == pytest.approx(14.0)  # halfway along the edge towards it
    assert 10.0 < y[2] < 18.0
    assert y[3] == pytest.approx(10.0)  # settled: the median
