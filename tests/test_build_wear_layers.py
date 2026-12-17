"""Wear layers (Road surface slice; FR-9): rubber, marbles, dust, paving lanes and tone."""

import numpy as np
import pytest

from stb_plus.build import wear_layers as layers
from test_build_wear_paint import block


def loads(b, **given):
    """Per-row loads for block `b`: zero g, 40 m/s and a left turn unless `given`."""
    values = {"cornering": 0.0, "braking": 0.0, "accel": 0.0, "speed": 40.0, "turn": 1.0} | given
    values.setdefault("brake_zone", values["braking"])
    return {name: np.full_like(b.s, value) for name, value in values.items()}


def _strip(b, **given):
    """Mean rubber across the road (one value per column), streaks averaged out."""
    return layers.rubber(b, loads(b, **given)).mean(axis=0)


def _runs(profile, level):
    """Number of separate stretches of `profile` above `level`."""
    above = profile > level
    return int(np.sum(above[1:] & ~above[:-1]) + above[0])


def test_cruising_wheels_merge_into_one_broad_band_on_the_line():
    b = block()
    profile = _strip(b, speed=20.0)
    assert _runs(profile, 0.6 * profile.max()) == 1
    assert np.average(b.x[0], weights=profile) == pytest.approx(4.0, abs=0.2)
    assert profile.max() <= layers.RUBBER_BASE * 1.3
    assert profile[b.x[0] > 9.0].max() < 0.05


def test_a_straight_with_no_turn_still_has_a_wheel_each_side():
    b = block()
    straight = _strip(b, speed=20.0, turn=0.0)
    bent = _strip(b, speed=20.0, turn=1.0)
    assert straight.max() <= layers.RUBBER_BASE * 1.3
    assert straight.max() == pytest.approx(bent.max(), rel=0.15)


def test_a_hard_corner_lays_one_narrow_strip_under_the_outside_wheels():
    b = block()
    left = _strip(b, cornering=1.4, turn=1.0)
    right = _strip(b, cornering=1.4, turn=-1.0)
    x = b.x[0]
    assert _runs(left, 0.5 * left.max()) == 1
    assert x[left.argmax()] == pytest.approx(4.0 - layers.HALF_TRACK_M, abs=0.3)  # outside: right
    assert x[right.argmax()] == pytest.approx(4.0 + layers.HALF_TRACK_M, abs=0.3)
    assert left[x > 4.0].max() < 0.1 * left.max()  # the inside wheel is unloaded
    cruise = _strip(b, speed=20.0)
    assert (left > 0.5 * left.max()).sum() < (cruise > 0.5 * cruise.max()).sum() / 2


def test_the_strip_narrows_as_the_line_gets_more_critical():
    b = block()
    widths = []
    for g in (0.5, 0.9, 1.4):
        profile = _strip(b, cornering=g)
        widths.append((profile > 0.5 * profile.max()).sum())
    assert widths[0] > widths[1] > widths[2]


def test_braking_is_a_gradient_along_the_road_not_two_tracks():
    b = block()
    zone = np.linspace(0.0, 1.2, len(b.s))[:, None] * np.ones_like(b.x)
    out = layers.rubber(b, loads(b, braking=1.2) | {"brake_zone": zone})
    across = out.mean(axis=0)
    assert _runs(across, 0.6 * across.max()) == 1
    along = out[:, np.abs(b.x[0] - 4.0) < 0.3].mean(axis=1)
    assert along[-100:].mean() > along[:100].mean() + 0.3


def test_exit_throttle_adds_rubber_on_the_line():
    b = block()
    assert _strip(b, accel=0.8).max() > _strip(b).max() + 0.2


def test_marbles_lie_outside_the_line_in_hard_corners():
    b = block()
    assert layers.marbles(b, loads(b)).max() == 0.0
    left = layers.marbles(b, loads(b, cornering=1.5, turn=1.0))
    assert left.max() == 1.0
    assert left[:, b.x[0] > 4.0 - layers.MARBLES_GAP_M].max() == 0.0  # outside is right
    right = layers.marbles(b, loads(b, cornering=1.5, turn=-1.0))
    assert right[:, b.x[0] < 4.0 + layers.MARBLES_GAP_M].max() == 0.0


def test_dust_gathers_at_the_edges():
    d = layers.dust(block())
    assert d[:, 0].mean() > 0.5
    assert d[:, 100].max() < 0.01


def test_lanes_join_between_paving_lanes_and_tone_each_run():
    b = block(width=12.0)
    joints, tone = layers.lanes(b, (10.0,))
    across = joints.max(axis=0)
    hit = b.x[0][across > 0.5]
    assert len(hit)
    assert np.all(np.abs(hit - np.rint(hit / 4.0) * 4.0) < 0.1)
    assert joints[:, b.x[0] < 1.0].max() == 0.0
    assert np.abs(tone - 1.0).max() <= layers.LANE_TONE
    assert len(np.unique(tone.round(9))) > 1


def test_tone_is_quiet_variation_round_one():
    t = layers.tone(block(), 1000.0)
    assert 0.85 < t.min() <= t.max() < 1.15


def test_the_streaks_take_a_full_band_down_by_their_whole_depth():
    b = block()
    band = layers.rubber(b, loads(b, cornering=1.4, braking=1.0, accel=0.8))
    core = band[:, np.abs(b.x[0] - 4.0) < 1.5]
    assert core.max() > 0.9
    assert core.max() - np.percentile(core, 5) > layers.STREAK_DEPTH * 0.5 * core.max()


def test_streaks_pull_the_middle_of_a_saturated_band_below_full():
    b = block()
    band = layers.rubber(b, loads(b, cornering=1.4, braking=1.0, accel=0.8))
    column = band[:, band.mean(axis=0).argmax()]
    assert np.median(column) < 0.93 * column.max()
    assert column.min() > (1.0 - layers.STREAK_DEPTH) * 0.5 * column.max()
