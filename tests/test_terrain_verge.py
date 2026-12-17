"""Worn verges: the ground wears bare beside the service roads (T-84; FR-25, TRACKSIDE.md s3)."""

import numpy as np
import pytest

from stb_plus.terrain import (
    LAYERS,
    GroundField,
    LandCoverMap,
    MacroFrame,
    Verges,
    ground_relief,
    verge_strength,
)
from stb_plus.terrain.verge import VERGE_JITTER_M, VERGE_WIDTH_M, edge_distance, near_texels

FRAME = MacroFrame(0.0, 0.0, 128.0)
"""128 m square at 0.5 m texels (side 256)."""
SIDE = 256
HULL = np.array([[0.0, 0.0], [128.0, 0.0], [128.0, 128.0], [0.0, 128.0]])
ROAD = Verges(np.stack([np.full(65, 64.0), np.linspace(0.0, 128.0, 65)], axis=1), np.full(65, 2.0))
"""A road along x = 64, 4 m wide, points every 2 m."""


def _flat_relief():
    """A flat relief over FRAME."""
    xs = np.arange(0.0, 128.0, 4.0)
    x, z = np.meshgrid(xs, xs)
    return ground_relief(FRAME, np.c_[x.ravel(), np.zeros(x.size), z.ravel()], SIDE)


def test_verge_strength_is_full_at_the_road_edge_and_none_past_the_shoulder():
    strength = verge_strength(ROAD, FRAME, SIDE, 0)
    xs, _ = FRAME.texel_axes(SIDE)
    column = strength[:, :].mean(axis=0)
    distance = np.abs(xs - 64.0)
    assert column[distance < 2.0].min() == pytest.approx(1.0)
    assert column[distance > 2.0 + VERGE_WIDTH_M + VERGE_JITTER_M].max() == 0.0
    # Its outer line wavers: rows differ part way out.
    middle = np.argmin(np.abs(distance - (2.0 + VERGE_WIDTH_M / 2.0)))
    assert np.ptp(strength[:, middle]) > 0.2
    assert ((strength >= 0.0) & (strength <= 1.0)).all()
    # No road, or a road far off the frame: nothing worn.
    assert not verge_strength(Verges(np.zeros((0, 2)), np.zeros(0)), FRAME, SIDE, 0).any()
    far = Verges(ROAD.points + 1000.0, ROAD.half_widths_m)
    assert not verge_strength(far, FRAME, SIDE, 0).any()


def test_near_texels_cover_the_reach_round_each_point():
    rows, cols = near_texels(np.array([[10.0, 20.0]]), FRAME, SIDE, 2.0)
    xs, zs = FRAME.texel_axes(SIDE)
    distance = np.hypot(xs[cols] - 10.0, zs[rows] - 20.0)
    assert distance.max() < 4.5
    every = np.hypot(*np.meshgrid(xs - 10.0, zs - 20.0))
    assert (every <= 2.0).sum() <= len(rows)


def test_the_ground_shows_its_bare_layer_and_darkens_along_the_road():
    plain = GroundField(HULL, LandCoverMap(), _flat_relief())
    worn = GroundField(HULL, LandCoverMap(), _flat_relief(), verges=ROAD)
    bare = LAYERS.index("bare")
    xs, _ = FRAME.texel_axes(SIDE)
    shoulder = np.abs(np.abs(xs - 64.0) - 2.5) < 0.3
    far = np.abs(xs - 64.0) > 10.0
    before, after = plain.mask(FRAME, SIDE), worn.mask(FRAME, SIDE)
    assert after[:, shoulder, bare].mean() > before[:, shoulder, bare].mean() + 80
    assert np.array_equal(after[:, far], before[:, far])
    assert (
        worn.macro(FRAME, SIDE)[:, shoulder].mean() < plain.macro(FRAME, SIDE)[:, shoulder].mean()
    )
    assert not plain.worn(FRAME, SIDE).any()


def test_edge_distance_takes_each_roads_own_half_width():
    wide = Verges(np.array([[0.0, 0.0], [10.0, 0.0]]), np.array([2.0, 0.5]))
    texels = np.array([[0.0, 3.0], [10.0, 3.0], [5.0, 0.0]])
    assert edge_distance(texels, wide) == pytest.approx([1.0, 2.5, 3.0])
