"""Edge stations and the fold-safe sweep (T-28; FR-7, FR-21, NFR-17)."""

import numpy as np
import pytest

from stb_plus.build.edge_frames import (
    SNAP_M,
    at_stations,
    frames,
    outward,
    stations,
    track_of,
)
from stb_plus.build.edge_sweep import cap, limit_reach, sweep
from stb_plus.build.road import road_grid


def circle_document(radius=50.0, count=64, closed=True):
    """A level circle driven anticlockwise seen from above (+Y), samples evenly spaced.

    Left of travel points to the centre, so a left kerb or wall is on the inside.
    """
    lap = 2 * np.pi * radius
    samples = []
    for i in range(count):
        a = 2 * np.pi * i / count
        # kn5 frame: x east, z south; turning left means the centre is on the left.
        p = [radius * np.cos(a), 0.0, -radius * np.sin(a)]
        forward = [-np.sin(a), 0.0, -np.cos(a)]
        side = [-np.cos(a), 0.0, np.sin(a)]
        samples.append(
            {
                "s": lap * i / count,
                "p": p,
                "forward": forward,
                "side": side,
                "halfWidthLeft": 5.0,
                "halfWidthRight": 4.0,
            }
        )
    meta = {"closed": closed, "lapLengthM": lap if closed else lap * (count - 1) / count}
    return {"meta": meta, "centreline": {"samples": samples}}


def straight_document(count=6, spacing=2.0, closed=False):
    samples = [
        {
            "s": i * spacing,
            "p": [i * spacing, 1.0, 0.0],
            "forward": [1.0, 0.0, 0.0],
            "halfWidthLeft": 6.0,
            "halfWidthRight": 4.0,
        }
        for i in range(count)
    ]
    return {"meta": {"closed": closed}, "centreline": {"samples": samples}}


def test_track_of_reads_samples_widths_and_lap():
    track = track_of(circle_document(count=8))
    assert track.count == 8
    assert track.closed
    assert track.lap_m == pytest.approx(2 * np.pi * 50)
    assert track.half_widths["left"].tolist() == [5.0] * 8
    assert np.allclose(np.linalg.norm(track.left, axis=1), 1.0)


def test_track_of_open_track_defaults_lap_to_last_sample():
    track = track_of(straight_document())
    assert not track.closed
    assert track.lap_m == 10.0


def test_stations_take_whole_rows_inside_and_interpolate_ends():
    track = track_of(straight_document())
    where = stations(track, (1.0, 7.0))
    assert where.row.tolist() == [0, 1, 2, 3, 3]
    assert where.fraction.tolist() == pytest.approx([0.5, 0.0, 0.0, 0.0, 0.5])
    assert where.s.tolist() == pytest.approx([1.0, 2.0, 4.0, 6.0, 7.0])
    assert len(where) == 5


def test_stations_snap_ends_onto_near_rows():
    track = track_of(straight_document())
    where = stations(track, (2.0 + SNAP_M / 2, 6.0 - SNAP_M / 2))
    assert where.row.tolist() == [1, 2, 3]
    assert where.fraction.tolist() == [0.0, 0.0, 0.0]
    # A snapped end takes its row's own distance, exactly.
    assert where.s.tolist() == [2.0, 4.0, 6.0]


def test_stations_shorter_than_one_spacing_still_give_both_ends():
    where = stations(track_of(straight_document()), (2.5, 3.0))
    assert where.row.tolist() == [1, 1]
    assert where.fraction.tolist() == pytest.approx([0.25, 0.5])


def test_stations_on_an_open_track_clip_to_its_ends():
    where = stations(track_of(straight_document()), (-5.0, 50.0))
    assert where.s.tolist() == [0.0, 2.0, 4.0, 6.0, 8.0, 10.0]
    # Both ends land on rows exactly, the last one included.
    assert where.row.tolist() == [0, 1, 2, 3, 4, 5]
    assert where.fraction.tolist() == [0.0] * 6


def test_stations_off_the_end_of_an_open_track_are_empty():
    assert len(stations(track_of(straight_document()), (20.0, 30.0))) == 0


def test_stations_wrap_across_the_start_line_and_keep_increasing():
    track = track_of(circle_document(count=8))
    step = track.lap_m / 8
    where = stations(track, (6.5 * step, 1.5 * step))
    assert where.row.tolist() == [6, 7, 0, 1, 1]
    assert where.fraction.tolist() == pytest.approx([0.5, 0.0, 0.0, 0.0, 0.5])
    assert np.all(np.diff(where.s) > 0)
    assert where.s[-1] == pytest.approx(track.lap_m + 1.5 * step)


def test_zero_length_on_a_closed_lap_means_nothing_not_the_whole_lap():
    track = track_of(circle_document(count=8))
    assert len(stations(track, (10.0, 10.0))) == 0
    assert len(stations(track, (0.0, track.lap_m))) == 0


def test_at_stations_returns_a_rows_own_value_bit_for_bit():
    values = np.array([[0.1, 0.2, 0.3], [1.7, 2.9, 3.3], [7.0, 8.0, 9.0]])
    track = track_of(straight_document(count=3))
    where = stations(track, (1.0, 4.0))
    got = at_stations(values, where)
    # The middle station is row 1 itself; the end is the last row, reached exactly.
    assert got[1].tolist() == values[1].tolist()
    assert got[2].tolist() == values[2].tolist()
    assert got[0].tolist() == pytest.approx(((values[0] + values[1]) / 2).tolist())


def test_kerb_edge_taken_at_stations_equals_the_road_edge_vertices():
    document = straight_document()
    grid = road_grid(document, columns=5)
    where = stations(track_of(document), (1.0, 9.0))
    edge = at_stations(grid.positions[:, 0], where)
    assert np.array_equal(edge[1:-1], grid.positions[1:5, 0])


def test_frames_are_unit_level_and_forward_is_left_cross_up():
    track = track_of(circle_document(count=16))
    where = stations(track, (0.0, 100.0))
    points, left, forward = frames(track, where)
    assert points.shape == (len(where), 3)
    assert np.allclose(np.linalg.norm(left, axis=1), 1.0)
    assert np.allclose(left[:, 1], 0.0)
    # Forward agrees with the direction of travel between stations.
    travel = np.diff(points, axis=0)
    assert np.all(np.sum(travel * forward[:-1], axis=1) > 0)


def test_outward_flips_for_the_right_and_refuses_other_sides():
    left = np.array([[0.0, 0.0, 1.0]])
    assert outward(left, "left").tolist() == [[0.0, 0.0, 1.0]]
    assert outward(left, "right").tolist() == [[-0.0, -0.0, -1.0]]
    with pytest.raises(ValueError, match="unknown side"):
        outward(left, "middle")


def test_sweep_places_columns_outward_and_up():
    base = np.array([[0.0, 1.0, 0.0], [2.0, 1.0, 0.0]])
    out = np.array([[0.0, 0.0, 1.0], [0.0, 0.0, 1.0]])
    offsets = np.array([[[0.0, 0.0], [1.0, 0.5]], [[0.0, 0.0], [2.0, 0.0]]])
    points = sweep(base, out, offsets)
    assert points.shape == (2, 2, 3)
    assert points[0, 1].tolist() == [0.0, 1.5, 1.0]
    assert points[1, 1].tolist() == [2.0, 1.0, 2.0]


def test_limit_reach_leaves_a_gentle_bend_alone():
    track = track_of(circle_document(radius=50.0, count=64))
    where = stations(track, (0.0, 60.0))
    points, left, _ = frames(track, where)
    offsets = np.tile([[0.0, 0.0], [1.2, 0.0]], (len(where), 1, 1))
    assert limit_reach(points + left * 5.0, left, offsets) == 0
    assert offsets[:, 1, 0].tolist() == [1.2] * len(where)


def test_limit_reach_ignores_the_outside_of_a_bend_and_parallel_sections():
    track = track_of(circle_document(radius=6.0, count=24))
    where = stations(track, (0.0, 20.0))
    points, left, _ = frames(track, where)
    offsets = np.tile([[0.0, 0.0], [30.0, 0.0]], (len(where), 1, 1))
    assert limit_reach(points - left * 4.0, -left, offsets) == 0
    straight = np.array([[0.0, 0.0, 1.0], [0.0, 0.0, 1.0]])
    base = np.array([[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]])
    assert limit_reach(base, straight, np.tile([[0.0, 0.0], [9.0, 0.0]], (2, 1, 1))) == 0


def test_limit_reach_narrows_a_section_wider_than_a_tight_bend():
    # Extreme input: a 6 m radius with the kerb starting 5 m left of the centreline and
    # 3 m wide, so its far edge would pass the bend's centre.
    track = track_of(circle_document(radius=6.0, count=24))
    where = stations(track, (0.0, 20.0))
    points, left, forward = frames(track, where)
    offsets = np.tile([[0.0, 0.0], [1.5, 0.0], [3.0, 0.0]], (len(where), 1, 1))
    base = points + left * 5.0
    narrowed = limit_reach(base, left, offsets)
    assert narrowed > 0
    swept = sweep(base, left, offsets)
    # The near column never moves, the far one stops short of the centre (1 m away),
    # and no column steps back along the road.
    assert np.array_equal(swept[:, 0], base)
    assert np.all(offsets[:, 2, 0] <= 0.9 * 1.0 + 1e-9)
    for column in range(3):
        steps = np.diff(swept[:, column], axis=0)
        assert np.all(np.sum(steps * forward[1:], axis=1) >= -1e-9)


def test_cap_faces_the_given_way_and_skips_a_flat_section():
    section = np.array([[[0.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 1.0], [0.0, 1.0, 0.0]]])
    front = cap(section, 0, np.array([1.0, 0.0, 0.0]))
    back = cap(section, 0, np.array([-1.0, 0.0, 0.0]))
    assert front.shape == (2, 3)
    corners = section.reshape(-1, 3)[front]
    normal = np.cross(corners[:, 1] - corners[:, 0], corners[:, 2] - corners[:, 0]).sum(axis=0)
    assert normal[0] > 0
    assert back.tolist() == front[:, ::-1].tolist()
    flat = np.zeros((2, 3, 3))
    assert cap(flat, 1, np.array([1.0, 0.0, 0.0])).shape == (0, 3)
