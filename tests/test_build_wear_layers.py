"""Wear layers (Road surface slice; FR-9): rubber, marbles, dust, paving lanes and tone."""

import numpy as np

from stb_plus.build import wear_layers as layers
from test_build_wear_paint import block


def loads(b, **given):
    """Per-row loads for block `b`: zero g, 40 m/s and a left turn unless `given`."""
    values = {"cornering": 0.0, "braking": 0.0, "accel": 0.0, "speed": 40.0, "turn": 1.0} | given
    return {name: np.full_like(b.s, value) for name, value in values.items()}


def test_rubber_peaks_on_the_wheel_tracks_and_grows_with_load():
    b = block()
    cruise = layers.rubber(b, loads(b))
    hard = layers.rubber(b, loads(b, braking=1.2))
    row = cruise[0]
    peak = b.x[0][row.argmax()]
    assert abs(abs(peak - 4.0) - layers.WHEEL_OFFSET_M) < 0.1
    assert row.max() <= layers.RUBBER_BASE + 1e-9
    assert hard.max() > 0.8
    assert row[b.x[0] > 9.0].max() < 0.05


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
