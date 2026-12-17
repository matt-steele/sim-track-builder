"""Wear features (Road surface slice; FR-9): patches, cracks, seams and tyre marks on a lap."""

import numpy as np
import pytest

from stb_plus.build.wear_features import (
    BRAKE_MARK_G,
    EXIT_DRIFT_M,
    braking_marks,
    draws,
    exit_marks,
    lerp,
    spaced,
    wear_features,
    zones,
)
from stb_plus.build.wear_track import WearTrack


def _track(*, braking=None, accel=None, turn=1.0):
    length, rows = 2000.0, 2001
    s = np.linspace(0.0, length, rows)
    zeros = np.zeros(rows)
    return WearTrack(
        s,
        np.full(rows, 12.0),
        np.full(rows, 6.0),
        zeros,
        zeros if braking is None else braking,
        zeros if accel is None else accel,
        np.full(rows, 40.0),
        np.full(rows, turn),
        length,
    )


def test_features_are_fixed_sorted_and_inside_the_road():
    track = _track()
    first, second = wear_features(track), wear_features(track)
    assert first == second
    assert len(first.patches) > 5
    assert len(first.cracks) > 40
    assert len(first.seams) > 5
    for patch in first.patches:
        assert 0.0 <= patch.x0 < patch.x1 <= 12.0
        assert patch.s0 < patch.s1 <= 2000.0
    assert [c.s for c in first.cracks] == sorted(c.s for c in first.cracks)
    assert any(c.sealed for c in first.cracks)
    assert not all(c.sealed for c in first.cracks)
    assert first.marks == ()  # no loads, no marks


def test_braking_zones_get_lock_up_marks_inside_them():
    braking = np.zeros(2001)
    braking[1000:1100] = BRAKE_MARK_G + 0.2  # 1000 m to 1100 m
    marks = braking_marks(_track(braking=braking))
    assert 3 <= len(marks) <= 6
    for mark in marks:
        assert 1000.0 <= mark.s0 < mark.s1 <= 1100.0
        assert mark.offset0 == mark.offset1
        assert 0.35 <= mark.strength <= 0.8


def test_exit_marks_come_in_pairs_drifting_to_the_outside():
    accel = np.zeros(2001)
    accel[500:700] = 0.45
    marks = exit_marks(_track(accel=accel, turn=1.0))
    assert len(marks) == 2
    for mark in marks:
        assert mark.s0 == 500.0
        assert mark.offset1 - mark.offset0 == pytest.approx(-EXIT_DRIFT_M)  # left: outside is right
    assert len(wear_features(_track(accel=accel)).marks) == 2


def test_helpers():
    assert zones(np.arange(6.0), np.array([0, 1, 1, 0, 1, 1], dtype=bool)) == [
        (1.0, 3.0),
        (4.0, 5.0),
    ]
    assert lerp((2.0, 4.0), 0.25) == 2.5
    assert draws(3, 7).shape == (6,)
    places = spaced(0.0, 100000.0, 50.0, 1)
    gaps = np.diff([0.0] + [s for s, _ in places])
    assert gaps.min() >= 1.0
    assert 45.0 < gaps.mean() < 55.0  # exponential gaps round the mean
