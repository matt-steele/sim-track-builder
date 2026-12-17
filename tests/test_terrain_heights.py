"""Terrain heights: the document's near the border, real data far out (FR-18)."""

import numpy as np
import pytest

from stb_plus.terrain import GridField, HeightModel, smoothstep, terrain_heights
from stb_plus.terrain.heights import (
    Seam,
    Spots,
    blurred,
    circular_mean,
    edge_run,
    near_heights,
    outside_trusted,
    streak_margins,
)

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


def streaked_grid():
    """A 41 x 41 grid of bumps whose last 8 rows repeat the row inside them (T-97)."""
    rng = np.random.default_rng(3)
    values = rng.uniform(0.0, 10.0, (41, 41))
    values[33:] = values[32]
    return GridField((-200.0, -200.0), 10.0, values)


def test_edge_run_counts_leading_small_steps():
    assert edge_run(np.array([0.0, 0.1, 4.0, 5.0, 4.0])) == 2
    assert edge_run(np.array([4.0, 5.0])) == 0
    assert edge_run(np.zeros(3)) == 0
    assert edge_run(np.array([])) == 0


def test_streak_margins_find_stretched_edge_rows():
    south, north, west, east = streak_margins(streaked_grid().values)
    assert (south, north, west, east) == (0, 8, 0, 0)


def test_outside_trusted_measures_from_the_unstreaked_box():
    grid = streaked_grid()
    # Rows 0..32 are trusted: north up to -200 + 320 = 120 m (kn5 z = -120).
    distance = outside_trusted(grid, np.array([0.0, 0.0, 400.0]), np.array([0.0, -160.0, 0.0]))
    assert distance[0] == 0.0
    assert distance[1] == pytest.approx(40.0)
    assert distance[2] == pytest.approx(200.0)


def test_blurred_keeps_a_plane_and_smooths_bumps():
    assert np.allclose(blurred(plane(3.0), 150.0).values, 3.0)
    grid = streaked_grid()
    assert blurred(grid, 30.0).values.std() < grid.values.std()


def test_near_heights_blur_only_the_streaked_margin():
    grid = streaked_grid()
    x, z = np.array([0.0, 0.0]), np.array([0.0, -190.0])
    raw = grid.bilinear(x, z)
    near = near_heights(grid, x, z, np.zeros(2))
    assert near[0] == raw[0]
    assert near[1] != raw[1]
    assert np.array_equal(near_heights(grid, x, z, np.ones(2)), raw)
    assert np.array_equal(near_heights(None, x, z, np.zeros(2)), np.zeros(2))
    assert np.array_equal(near_heights(plane(2.0), x, z, np.zeros(2)), np.full(2, 2.0))
