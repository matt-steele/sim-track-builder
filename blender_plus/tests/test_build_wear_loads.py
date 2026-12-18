"""Load field (Road wear slice): the pluggable g-load input and the braking blur."""

import json
from pathlib import Path

import numpy as np
import pytest

from stb_plus.build.wear_loads import (
    BRAKE_REF_SPEED,
    BRAKE_SPREAD_M,
    Drive,
    LoadField,
    as_drive,
    brake_zone,
    racing_loads,
    with_loads,
)
from stb_plus.build.wear_track import estimated_track, wear_track
from wear_builders import RADIUS, circle_grid, circle_line

FIXTURES = Path(__file__).resolve().parents[1] / "contract" / "fixtures"


def test_a_field_needs_matching_arrays_of_two_or_more_points():
    ok = np.zeros(3)
    assert len(LoadField(np.arange(3.0), ok, ok, ok).s) == 3
    with pytest.raises(ValueError, match="two or more"):
        LoadField(np.arange(3.0), ok, ok, np.zeros(2))
    with pytest.raises(ValueError, match="two or more"):
        LoadField(np.zeros(1), np.zeros(1), np.zeros(1), np.zeros(1))


def test_as_drive_wraps_a_bare_line_and_keeps_a_drive():
    line = circle_line()
    assert as_drive(line) == Drive(line, None)
    assert as_drive(None).line is None
    drive = Drive(line, None)
    assert as_drive(drive) is drive


def test_a_measured_field_replaces_the_estimated_loads():
    grid = circle_grid()
    estimated = wear_track(grid, circle_line(speed=25.0))
    lap = estimated.lap_m
    s = np.linspace(0.0, lap, 50, endpoint=False)
    field = LoadField(s, np.full(50, -1.1), np.full(50, -0.8), np.full(50, 33.0))
    track = wear_track(grid, circle_line(speed=25.0), field)
    assert track.cornering_g == pytest.approx(1.1)
    assert (track.turn == -1.0).all()
    assert track.braking_g == pytest.approx(0.8)
    assert not track.accel_g.any()
    assert track.speed == pytest.approx(33.0)
    assert track.braking_zone().max() == pytest.approx(0.8 * 33.0 / BRAKE_REF_SPEED, rel=0.05)
    assert estimated.cornering_g.max() == pytest.approx(25.0**2 / RADIUS / 9.81, rel=0.1)
    assert with_loads(estimated, field).line is estimated.line


def test_the_estimate_makes_a_braking_zone_and_a_track_without_one_uses_raw_braking():
    track = wear_track(circle_grid(), circle_line(speed=25.0))
    assert track.brake_zone is not None
    bare = estimated_track(circle_grid(), None)
    assert bare.brake_zone is None
    assert bare.braking_zone() is bare.braking_g


def test_the_blur_spreads_a_braking_point_over_the_spread_of_braking_points():
    s = np.arange(0.0, 400.0, 2.0)
    braking = np.where((s > 190.0) & (s < 210.0), 1.2, 0.0)
    zone = brake_zone(s, braking, 0.0)
    assert zone.argmax() * 2.0 == pytest.approx(200.0, abs=4.0)
    assert zone.max() < 1.2
    assert zone[s < 200.0 - 4 * BRAKE_SPREAD_M].max() < 0.01
    assert zone.sum() == pytest.approx(braking.sum(), rel=0.02)


def test_the_blur_wraps_round_a_lap():
    s = np.arange(0.0, 400.0, 2.0)
    braking = np.where(s < 10.0, 1.0, 0.0)
    zone = brake_zone(s, braking, 400.0)
    assert zone[-5:].min() > 0.05  # brake zone leaks back over the start line
    assert zone[-5:].min() == pytest.approx(zone[5:8].min(), abs=0.4)


def test_a_document_without_a_racing_line_has_no_measured_loads():
    assert racing_loads({}) is None
    assert racing_loads({"racingLine": {"count": 1}}) is None


def test_the_documents_racing_line_becomes_a_field_by_lap_distance():
    line = {
        "count": 3,
        "spacingM": 40.0,
        "lateralG": [0.0, 1.1, -1.1],
        "longitudinalG": [0.5, -0.9, 0.0],
        "speedMs": [40.0, 30.0, 20.0],
        "positionsM": [0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 2.0, 1.0, 0.0],
        "closed": False,
    }
    field = racing_loads({"racingLine": line})
    assert field.s.tolist() == [0.0, 40.0, 80.0]
    # Rounded to float32 as the scene holds them; spacing over the window: no smoothing.
    assert field.lateral_g.tolist() == pytest.approx([0.0, 1.1, -1.1], abs=1e-7)
    assert field.lateral_g.dtype == np.float64
    assert field.longitudinal_g.tolist() == pytest.approx([0.5, -0.9, 0.0], abs=1e-7)
    assert field.speed.tolist() == [40.0, 30.0, 20.0]
    assert field.positions.shape == (3, 3)


def test_the_fixtures_carry_loads_that_match_the_editors_limits():
    for name in ("cholla_ridge", "larkspur_downs"):
        path = FIXTURES / name / f"{name}.stb-intermediate.json"
        field = racing_loads(json.loads(path.read_text()))
        assert field is not None
        assert np.abs(field.lateral_g).max() == pytest.approx(1.1)
        assert field.longitudinal_g.min() == pytest.approx(-0.917)


def test_braking_rubber_peaks_where_the_braking_starts_fastest():
    grid = circle_grid()
    track = wear_track(grid, circle_line(speed=25.0))
    lap = track.lap_m
    s = np.arange(0.0, lap, 2.0)
    speed = np.interp(s, [50.0, 150.0], [60.0, 20.0])
    braking = np.where((s > 50.0) & (s < 150.0), -0.9, 0.0)
    field = LoadField(s, np.zeros(len(s)), braking, speed)
    zone = with_loads(track, field).braking_zone()
    inside = (track.s > 60.0) & (track.s < 140.0)
    assert zone[inside][:5].mean() > 1.3 * zone[inside][-5:].mean()


def test_the_measured_loads_are_smoothed_like_the_estimate():
    count = 200
    lateral = np.zeros(count)
    lateral[100] = 3.0
    line = {
        "count": count,
        "spacingM": 2.0,
        "closed": True,
        "lateralG": lateral.tolist(),
        "longitudinalG": [0.0] * count,
        "speedMs": [30.0] * count,
        "positionsM": [0.0] * (3 * count),
    }
    field = racing_loads({"racingLine": line})
    assert field.lateral_g.max() < 0.3
    assert field.lateral_g.sum() == pytest.approx(3.0, rel=1e-6)


def test_rows_read_the_loads_of_the_nearest_line_point_not_the_same_distance():
    # A racing line 3 m inside the lap is shorter, so its own distance drifts from the
    # centreline's; point i's index must not decide which road row it belongs to.
    grid = circle_grid()
    inner = circle_line(speed=25.0, offset=-3.0)
    count = len(inner.positions)
    angle = np.arctan2(inner.positions[:, 2], inner.positions[:, 0])
    left = (angle > 0).astype(float) * 2.0 - 1.0  # +1 on one half of the lap, -1 on the other
    spacing = 2.0 * np.pi * (RADIUS - 3.0) / count
    field = LoadField(
        np.arange(count) * spacing,
        left,
        np.zeros(count),
        np.full(count, 25.0),
        inner.positions,
    )
    track = wear_track(grid, inner, field)
    rows = np.arange(grid.shape[0])
    middle = grid.positions[rows, grid.shape[1] // 2]
    expected = np.sign(np.arctan2(middle[:, 2], middle[:, 0]))
    expected = np.r_[expected, expected[0]]
    away = (
        np.abs(np.arctan2(np.r_[middle[:, 2], middle[:1, 2]], np.r_[middle[:, 0], middle[:1, 0]]))
        > 0.1
    )
    away &= (
        np.abs(
            np.abs(
                np.arctan2(np.r_[middle[:, 2], middle[:1, 2]], np.r_[middle[:, 0], middle[:1, 0]])
            )
            - np.pi
        )
        > 0.1
    )
    assert (track.turn[away] == expected[away]).all()
    # Read by distance instead, with the shorter line's s, the halves slip against the rows.
    drifted = wear_track(grid, inner, LoadField(field.s * 1.1, left, np.zeros(count), field.speed))
    assert (drifted.turn[away] != expected[away]).any()
