"""Racing line frames laid on the finished road."""

import numpy as np
import pytest

from stb_plus.build import road_grid
from stb_plus.build.line_frames import (
    SOURCE_CENTRELINE,
    SOURCE_LINE,
    frames_on_road,
    line_directions,
    racing_line_frames,
    road_surface,
)

COUNT = 11


def grid(closed=False, slope=0.0):
    """A straight road along +X rising `slope` per metre, two metres per sample."""
    samples = [
        {
            "s": i * 2.0,
            "p": [i * 2.0, 1.0 + slope * i * 2.0, 0.0],
            "forward": [1.0, 0.0, 0.0],
            "halfWidthLeft": 5.0,
            "halfWidthRight": 5.0,
        }
        for i in range(COUNT)
    ]
    return road_grid({"meta": {"closed": closed}, "centreline": {"samples": samples}})


def test_directions_use_neighbours_and_repeat_over_coincident_points():
    points = np.array([[0.0, 0, 0], [1, 0, 0], [1, 0, 0], [2, 0, 0]])
    units = line_directions(points, closed=False)
    assert np.allclose(units, [[1, 0, 0]] * 4)


def test_closed_line_directions_wrap():
    square = np.array([[0.0, 0, 0], [1, 0, 0], [1, 0, 1], [0, 0, 1]])
    units = line_directions(square, closed=True)
    # The first corner's neighbours are the last and second points.
    assert np.allclose(units[0], np.array([1, 0, -1]) / np.sqrt(2))
    assert np.allclose(np.linalg.norm(units, axis=1), 1.0)


def test_a_line_on_a_level_road_gets_up_and_forward_frames():
    line = np.array([[x, 5.0, 1.0] for x in np.linspace(1, 19, 10)])
    frames = racing_line_frames(line, False, grid())
    assert frames.source == SOURCE_LINE
    assert frames.missed == 0
    assert np.allclose(frames.position[:, 1], 1.0)
    assert np.allclose(frames.up, [0, 1, 0])
    assert np.allclose(frames.forward, [1, 0, 0])
    assert frames.s[0] == 0.0
    assert np.all(np.diff(frames.s) > 0)


def test_forward_follows_the_slope_of_the_road():
    slope = 0.1
    line = np.array([[x, 0.0, 0.0] for x in np.linspace(1, 19, 10)])
    frames = racing_line_frames(line, False, grid(slope=slope))
    # Level line direction projected into the sloped plane tilts upward.
    assert np.all(frames.forward[:, 1] > 0)
    assert np.allclose(np.sum(frames.forward * frames.up, axis=1), 0.0, atol=1e-9)
    assert np.allclose(np.linalg.norm(frames.forward, axis=1), 1.0)


def test_samples_off_the_road_keep_their_place_with_a_level_frame():
    line = np.array([[1.0, 3.0, 40.0], [2.0, 3.0, 40.0], [3.0, 3.0, 40.0]])
    frames = racing_line_frames(line, False, grid())
    assert frames.missed == 3
    assert np.allclose(frames.position, line)
    assert np.allclose(frames.up, [0, 1, 0])
    assert not frames.on_road.any()


@pytest.mark.parametrize("line", [None, np.zeros((1, 3))])
def test_no_usable_line_falls_back_to_the_centreline(line):
    frames = racing_line_frames(line, False, grid())
    assert frames.source == SOURCE_CENTRELINE
    assert len(frames.s) == COUNT
    assert frames.missed == 0


def test_surface_and_frames_work_on_a_closed_grid():
    closed = grid(closed=True)
    surface = road_surface(closed)
    line = np.array([[4.0, 0.0, 0.0], [6.0, 0.0, 0.0]])
    frames = frames_on_road(line, True, surface, SOURCE_LINE)
    assert frames.closed
    assert frames.missed == 0


def test_leading_coincident_points_take_the_first_real_direction():
    points = np.array([[0.0, 0, 0], [0, 0, 0], [0, 0, 0], [1, 0, 0], [2, 0, 0]])
    units = line_directions(points, closed=False)
    assert np.allclose(units[:, 0], 1.0)


def test_a_line_that_never_moves_has_zero_directions():
    assert not line_directions(np.zeros((3, 3)), closed=False).any()
