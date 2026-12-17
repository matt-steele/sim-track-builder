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
from stb_plus.build.wear_track import wear_track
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
    bare = wear_track(circle_grid(), None)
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
        "spacingM": 2.0,
        "lateralG": [0.0, 1.1, -1.1],
        "longitudinalG": [0.5, -0.9, 0.0],
        "speedMs": [40.0, 30.0, 20.0],
    }
    field = racing_loads({"racingLine": line})
    assert field.s.tolist() == [0.0, 2.0, 4.0]
    assert field.lateral_g.tolist() == [0.0, 1.1, -1.1]
    assert field.longitudinal_g.tolist() == [0.5, -0.9, 0.0]
    assert field.speed.tolist() == [40.0, 30.0, 20.0]


def test_the_fixtures_carry_loads_that_match_the_editors_limits():
    for name in ("cholla_ridge", "larkspur_downs"):
        path = FIXTURES / name / f"{name}.stb-intermediate.json"
        field = racing_loads(json.loads(path.read_text()))
        assert field is not None
        assert np.abs(field.lateral_g).max() == pytest.approx(1.1)
        assert field.longitudinal_g.min() == pytest.approx(-0.917)
        assert "aerialPhoto" not in path.read_text()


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
