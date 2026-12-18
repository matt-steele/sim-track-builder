"""Wear track (Road surface slice; FR-9): the racing line and its loads on each road row."""

import numpy as np
import pytest

from stb_plus.build import road_grid
from stb_plus.build.wear_curvature import GRIP_G
from stb_plus.build.wear_loads import LoadField, smooth
from stb_plus.build.wear_track import (
    GRAVITY,
    LapHint,
    _central,
    drives,
    estimated_track,
    line_across,
    line_loads,
    nearest_points,
    row_middles,
    wear_track,
)
from stb_plus.core import AiLine
from wear_builders import HALF_WIDTH, RADIUS, circle_grid, circle_line


def test_without_a_line_or_loads_the_wear_follows_the_roads_curvature():
    # FR-35: racingLine, else the AI line, else the road's curvature.
    track = wear_track(circle_grid(), None)
    assert track.lap_m == pytest.approx(2 * np.pi * RADIUS, rel=1e-3)
    assert track.s[-1] == pytest.approx(track.lap_m)
    assert np.allclose(track.line, track.width / 2, atol=1e-6)
    assert np.median(track.cornering_g) == pytest.approx(GRIP_G, rel=0.03)
    assert np.all(track.turn == 1.0)
    assert track.speed.min() > 0.0
    # The bare estimate (no line at all) is still the middle with no load.
    bare = estimated_track(circle_grid(), None)
    assert not bare.cornering_g.any()
    assert not bare.speed.any()


def test_drives_needs_three_points_and_a_speed():
    assert drives(circle_line(speed=20.0))
    assert not drives(None)
    assert not drives(circle_line(speed=0.0))
    line = circle_line(speed=20.0)
    assert not drives(AiLine(line.positions[:2], line.distances[:2], line.detail[:2]))


def test_measured_loads_with_positions_place_the_line_without_an_ai_line():
    # The racing line's own points place the rubber when the package has no AI line.
    grid = circle_grid()
    outward = circle_line(speed=20.0, offset=3.0)
    count = len(outward.positions)
    field = LoadField(
        outward.distances, np.full(count, 0.5), np.zeros(count), np.full(count, 20.0),
        outward.positions,
    )  # fmt: skip
    track = wear_track(grid, None, field)
    middle = HALF_WIDTH
    # The circle turns left, so outward is towards the right edge (smaller x).
    assert np.median(track.line) == pytest.approx(middle - 3.0, abs=0.1)
    assert np.allclose(track.cornering_g, 0.5)
    assert np.allclose(line_across(grid, row_middles(grid)), track.width / 2)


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
    assert smooth(values, 1, closed=False) is values
    assert smooth(values, 3, closed=False).tolist() == pytest.approx([0, 1, 1, 1, 0])
    assert smooth(values, 3, closed=True).sum() == pytest.approx(3.0)
    assert _central(np.array([0.0, 1, 3]), closed=False).tolist() == [1, 3, 2]
    assert _central(np.array([0.0, 1, 3]), closed=True).tolist() == [-2, 3, -1]


def test_a_line_without_speeds_is_ignored():
    track = wear_track(circle_grid(), circle_line(speed=0.0, offset=3.0))
    assert np.allclose(track.line, track.width / 2)


def test_an_open_straight_line_has_no_load_at_either_end():
    # Reviewer finding on #45: a zero last step made the end of an open road fully loaded.
    count = 200
    positions = np.stack([np.zeros(count), np.ones(count), np.arange(count) * 2.0], axis=1)
    detail = np.zeros((count, 18))
    detail[:, 0] = 40.0
    line = AiLine(positions, positions[:, 2].copy(), detail)
    cornering, braking, accel, speed, _ = line_loads(line, closed=False)
    assert np.abs(cornering).max() < 1e-9
    assert braking.max() < 1e-9
    assert accel.max() < 1e-9
    assert speed[0] == speed[-1] == pytest.approx(40.0)


def test_an_open_line_reads_accelerations_with_real_distances_at_its_ends():
    count = 100
    positions = np.stack([np.zeros(count), np.ones(count), np.arange(count) * 2.0], axis=1)
    detail = np.zeros((count, 18))
    detail[:, 0] = np.sqrt(400.0 + 2.0 * 5.0 * positions[:, 2])  # constant 5 m/s^2
    line = AiLine(positions, positions[:, 2].copy(), detail)
    _, braking, accel, _, _ = line_loads(line, closed=False)
    assert braking.max() < 1e-9
    assert np.allclose(accel, 5.0 / GRAVITY, rtol=0.05)


def test_nearest_point_separates_a_road_under_a_bridge_by_height():
    line = np.array([[0.0, 8.0, 0.0], [0.0, 0.0, 0.0]])  # the deck, then the road below
    points = np.array([[0.0, 0.5, 0.0], [0.0, 7.0, 0.0]])
    assert nearest_points(points, line).tolist() == [1, 0]


def test_nearest_point_uses_the_place_on_the_lap_to_split_hairpin_legs():
    # Two legs of a hairpin 6 m apart; point 2 of 4 lies on the far leg of the same lap.
    line = np.array([[0.0, 0, 0], [50.0, 0, 0], [50.0, 0, 6.0], [0.0, 0, 6.0]])
    points = np.array([[10.0, 0, 2.0], [10.0, 0, 4.0]])
    flat = nearest_points(points, line)
    assert flat.tolist() == [0, 3]  # on the ground alone each takes whichever leg is nearer
    near_start = LapHint(np.array([20.0, 20.0]), 400.0, closed=True)
    assert nearest_points(points, line, near_start).tolist() == [0, 0]
    near_end = LapHint(np.array([330.0, 330.0]), 400.0, closed=True)
    assert nearest_points(points, line, near_end).tolist() == [3, 3]


def test_nearest_point_wraps_the_lap_on_a_closed_track_but_not_an_open_one():
    line = np.array([[0.0, 0, 0], [0.0, 0, 0.5]])
    points = np.array([[0.0, 0, 0.2]])
    just_before_start = LapHint(np.array([396.0]), 400.0, closed=True)
    assert nearest_points(points, line, just_before_start).tolist() == [0]
    run = LapHint(np.array([396.0]), 400.0, closed=False)
    assert nearest_points(points, line, run).tolist() == [1]


def test_an_even_window_does_not_shift_the_average():
    values = np.zeros(21)
    values[10] = 4.0
    for window in (4, 5):
        out = smooth(values, window, closed=False)
        assert (out * np.arange(21)).sum() / out.sum() == pytest.approx(10.0)
        assert out[9] == pytest.approx(out[11])
        assert out.sum() == pytest.approx(4.0)


def test_an_open_hairpin_keeps_each_leg_on_its_own_part_of_the_line():
    # Legs 8 m apart; the line's legs cross the midline, so each road leg is nearer the
    # other leg's line in space. Only the place on the run tells them apart.
    out = np.arange(0.0, 100.0, 2.0)
    samples = [(x, 0.0, 0.0, 1.0) for x in out] + [(x, 8.0, 0.0, -1.0) for x in out[::-1]]
    document = {
        "meta": {"closed": False},
        "centreline": {
            "samples": [
                {
                    "s": float(i * 2.0),
                    "p": [x, 1.0, z],
                    "forward": [direction, 0.0, 0.0],
                    "halfWidthLeft": 2.0,
                    "halfWidthRight": 2.0,
                }
                for i, (x, z, _, direction) in enumerate(samples)
            ]
        },
    }
    steps = np.arange(0.0, 100.0, 1.0)
    positions = np.array([[x, 1.0, 4.2] for x in steps] + [[x, 1.0, 3.8] for x in steps[::-1]])
    detail = np.zeros((len(positions), 18))
    detail[:, 0] = np.r_[np.full(len(steps), 40.0), np.full(len(steps), 10.0)]
    line = AiLine(positions, np.arange(len(positions), dtype=float), detail)
    track = wear_track(road_grid(document), line)
    quarter = len(track.speed) // 4
    assert track.lap_m == 0.0
    assert track.speed[:quarter].min() > 35.0
    assert track.speed[-quarter:].max() < 15.0
