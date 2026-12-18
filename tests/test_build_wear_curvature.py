"""The curvature fallback of the wear's loads (T-119, FR-35, FR-40)."""

import numpy as np
import pytest

from stb_plus.build import road_grid
from stb_plus.build.wear_curvature import (
    ACCEL_G,
    GRAVITY,
    GRIP_G,
    TOP_SPEED_MPS,
    curvature,
    curvature_line,
    held_heading,
    speed_profile,
)
from wear_builders import RADIUS, circle_document, circle_grid


def _straight_then_bend():
    straight = [np.array([x, 0.0, 0.0]) for x in np.arange(0.0, 400.0, 2.0)]
    theta = np.linspace(0.0, np.pi / 2, 40)
    bend = [np.array([400 + 30 * np.sin(t), 0.0, 30 * (1 - np.cos(t))]) for t in theta]
    return np.array(straight + bend)


def test_curvature_of_a_circle_is_one_over_its_radius():
    theta = np.linspace(0, 2 * np.pi, 360, endpoint=False)
    points = np.stack([RADIUS * np.cos(theta), np.zeros(360), RADIUS * np.sin(theta)], axis=1)
    steps = np.linalg.norm(np.roll(points, -1, axis=0) - points, axis=1)
    bend = curvature(points, steps, closed=True)
    assert bend == pytest.approx(np.full(360, 1.0 / RADIUS), rel=0.01)


def test_the_speed_is_capped_by_grip_and_brakes_before_the_bend():
    points = _straight_then_bend()
    steps = np.r_[np.linalg.norm(np.diff(points, axis=0), axis=1), 2.0]
    bend = curvature(points, steps, closed=False)
    speed = speed_profile(bend, steps, closed=False)
    corner = np.sqrt(GRIP_G * GRAVITY * 30.0)
    assert speed[-10] == pytest.approx(corner, rel=0.1)
    assert speed[50] == pytest.approx(TOP_SPEED_MPS)
    # Braking into the bend: the speed falls steadily over the straight's end.
    assert np.all(np.diff(speed[150:200]) <= 1e-9)
    # Accelerating away from a standing corner never beats the car's acceleration.
    slow = speed_profile(np.r_[1.0, np.zeros(9)], np.full(10, 10.0), closed=False)
    assert slow[1] ** 2 - slow[0] ** 2 == pytest.approx(2 * ACCEL_G * GRAVITY * 10.0)


def test_a_lap_carries_a_corner_at_the_start_back_to_the_end():
    bend = np.zeros(100)
    bend[0] = 0.05
    speed = speed_profile(bend, np.full(100, 5.0), closed=True)
    assert speed[-1] < TOP_SPEED_MPS
    assert speed[-1] > speed[0]


def test_curvature_line_runs_down_the_middle_with_a_grip_limited_speed():
    grid = circle_grid()
    line = curvature_line(grid)
    middles = grid.positions[:, grid.shape[1] // 2]
    assert np.array_equal(line.positions, middles)
    assert line.distances[0] == 0.0
    assert np.all(np.diff(line.distances) > 0)
    assert line.speed == pytest.approx(
        np.full(len(middles), np.sqrt(GRIP_G * GRAVITY * RADIUS)), rel=0.02
    )
    # An open road gets one too.
    document = circle_document()
    document["meta"]["closed"] = False
    assert len(curvature_line(road_grid(document)).speed) == road_grid(document).shape[0]


def test_a_repeated_row_keeps_the_heading_and_makes_no_corner():
    # Reviewer's repro on #147: a straight along z with one duplicated row.
    z = np.arange(0.0, 400.0, 2.0)
    points = np.stack([np.zeros_like(z), np.zeros_like(z), z], axis=1)
    points = np.insert(points, 100, points[100], axis=0)
    steps = np.r_[np.linalg.norm(np.diff(points, axis=0), axis=1), 2.0]
    steps = np.maximum(steps, 1e-9)
    bend = curvature(points, steps, closed=False)
    assert bend.max() < 1e-6
    assert speed_profile(bend, steps, closed=False).min() == pytest.approx(TOP_SPEED_MPS)


def test_held_heading_fills_repeated_steps_from_the_last_real_one():
    ahead = np.array([[0.0, 0.0], [1.0, 0.0], [0.0, 0.0], [0.0, 1.0], [0.0, 0.0]])
    open_road = held_heading(ahead, closed=False)
    assert open_road.tolist() == pytest.approx([0.0, 0.0, 0.0, np.pi / 2, np.pi / 2])
    lap = held_heading(ahead, closed=True)
    assert lap[0] == pytest.approx(np.pi / 2)  # before the first real step: the lap's last
    assert not held_heading(np.zeros((3, 2)), closed=True).any()
