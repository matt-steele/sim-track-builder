"""Wear track (Road surface slice; FR-9): the racing line and its loads on each road row."""

import numpy as np
import pytest

from stb_plus.build.wear_track import (
    GRAVITY,
    _central,
    line_loads,
    nearest_points,
    smoothed,
    wear_track,
)
from wear_builders import HALF_WIDTH, RADIUS, circle_grid, circle_line


def test_without_a_line_the_wear_runs_down_the_middle_with_no_load():
    track = wear_track(circle_grid(), None)
    assert track.lap_m == pytest.approx(2 * np.pi * RADIUS, rel=1e-3)
    assert track.s[-1] == pytest.approx(track.lap_m)
    assert np.allclose(track.line, track.width / 2)
    assert not track.cornering_g.any()
    assert not track.speed.any()


def test_a_line_at_constant_speed_round_a_circle_pulls_v2_over_r():
    speed = 25.0
    track = wear_track(circle_grid(), circle_line(speed=speed, offset=2.0))
    expected = speed**2 / (RADIUS + 2.0) / GRAVITY
    assert np.median(track.cornering_g) == pytest.approx(expected, rel=0.02)
    assert track.braking_g.max() == pytest.approx(0.0, abs=1e-9)
    assert np.all(track.turn == 1.0)
    # 2 m outward of the middle is 2 m nearer the right edge (the outside of a left turn).
    assert np.median(track.line) == pytest.approx(HALF_WIDTH - 2.0, abs=0.05)


def test_a_right_turn_has_a_negative_turn_sign():
    track = wear_track(circle_grid(left_turn=False), circle_line(left_turn=False))
    assert np.all(track.turn == -1.0)


def test_slowing_down_brakes_and_speeding_up_accelerates():
    count = 360
    speeds = 30.0 + 10.0 * np.sin(np.linspace(0.0, 2 * np.pi, count, endpoint=False))
    cornering, braking, accel, speed, _ = line_loads(circle_line(speeds=speeds), closed=True)
    assert braking.max() > 0.05
    assert accel.max() > 0.05
    assert speed.max() <= 40.0
    assert np.all((braking == 0) | (accel == 0))
    assert cornering.min() > 0


def test_nearest_points_and_helpers():
    line = np.array([[0.0, 0, 0], [10.0, 5, 0], [20.0, 0, 0]])
    points = np.array([[9.0, 0, 1], [19.0, 0, 0], [-3.0, 0, 0]])
    assert nearest_points(points, line).tolist() == [1, 2, 0]
    values = np.array([0.0, 0, 3, 0, 0])
    assert smoothed(values, 1, closed=False) is values
    assert smoothed(values, 3, closed=False).tolist() == pytest.approx([0, 1, 1, 1, 0])
    assert smoothed(values, 3, closed=True).sum() == pytest.approx(3.0)
    assert _central(np.array([0.0, 1, 3]), closed=False).tolist() == [1, 3, 2]
    assert _central(np.array([0.0, 1, 3]), closed=True).tolist() == [-2, 3, -1]


def test_a_line_without_speeds_is_ignored():
    track = wear_track(circle_grid(), circle_line(speed=0.0, offset=3.0))
    assert np.allclose(track.line, track.width / 2)
