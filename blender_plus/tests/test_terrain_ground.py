"""The ground's layer mask and macro colour as world-space fields (T-80, T-81; FR-9)."""

import numpy as np
import pytest

from stb_plus.terrain import GroundField, LandCoverMap, MacroFrame, ground_relief
from stb_plus.terrain.field import GridField
from stb_plus.terrain.ground import MACRO_MEAN, NEAR_SHARE, base_weights, patches
from stb_plus.terrain.landform import Landform
from stb_plus.terrain.weathering import landform_look

HULL = np.array([[-50.0, -50.0], [50.0, -50.0], [50.0, 50.0], [-50.0, 50.0]])
"""The editor's ground: a 100 m square round the origin, plan (east, north)."""
FRAME = MacroFrame(-512.0, -512.0, 1024.0)


def flat_relief():
    """A flat relief over FRAME."""
    xs = np.arange(-512.0, 512.0, 8.0)
    x, z = np.meshgrid(xs, xs)
    return ground_relief(FRAME, np.c_[x.ravel(), np.zeros(x.size), z.ravel()], 128)


def test_base_weights_put_the_near_layer_on_the_ground_and_land_cover_beyond():
    cover = LandCoverMap(unknown_layer="grass")
    weights = base_weights(GroundField(HULL, cover, flat_relief()), FRAME, 128)
    assert weights.shape == (128, 128, 4)
    assert np.allclose(weights.sum(axis=2), 1.0)
    assert weights[64, 64, 0] == pytest.approx(NEAR_SHARE)
    assert weights[64, 64, 1] == pytest.approx(1.0 - NEAR_SHARE)  # no data: the region's grass
    assert weights[2, 2, 1] == pytest.approx(1.0)


def test_land_cover_edges_are_blended():
    classes = np.full((21, 21), 60, dtype=np.uint8)
    classes[:, 10:] = 30  # bare to the west, grassland to the east
    cover = LandCoverMap(GridField((-1000.0, -1000.0), 100.0, classes.astype(np.float64)))
    weights = base_weights(GroundField(HULL, cover, flat_relief()), FRAME, 128)
    row = weights[5]
    assert row[0, 3] == pytest.approx(1.0)
    assert row[-1, 1] == pytest.approx(1.0)
    assert ((row[:, 1] > 0.05) & (row[:, 1] < 0.95)).any()


def test_patches_cover_part_of_the_ground_for_each_layer():
    xs = np.arange(0.0, 2000.0, 4.0)
    strength = patches(xs, xs, 0)
    assert strength.shape == (500, 500, 4)
    covered = (strength > 0.5).mean(axis=(0, 1))
    assert ((covered > 0.03) & (covered < 0.35)).all()
    assert not np.array_equal(strength[..., 0], strength[..., 1])


def test_mask_sums_to_full_weight_and_matches_across_frames():
    ground = GroundField(HULL, LandCoverMap(), flat_relief())
    mask = ground.mask(FRAME, 128)
    assert mask.dtype == np.uint8
    assert np.abs(mask.astype(int).sum(axis=2) - 255).max() <= 2
    # The same texel centres seen from a frame half the size agree: one field.
    half = MacroFrame(-512.0, -512.0, 512.0)
    assert np.abs(ground.mask(half, 64).astype(int) - mask[:64, :64].astype(int)).max() <= 1


def test_macro_varies_round_its_mean_and_darkens_hollows():
    ground = GroundField(HULL, LandCoverMap(), flat_relief())
    macro = ground.macro(FRAME, 128).astype(np.float64)
    assert macro.shape == (128, 128, 3)
    assert macro.mean() / 255.0 == pytest.approx(MACRO_MEAN, abs=0.03)
    assert macro[..., 1].std() > 3.0
    xs = np.arange(-512.0, 512.0, 4.0)
    x, z = np.meshgrid(xs, xs)
    y = np.where(np.hypot(x, z) < 20.0, -6.0, 0.0)
    pit = ground_relief(FRAME, np.c_[x.ravel(), y.ravel(), z.ravel()], 128)
    dark = GroundField(HULL, LandCoverMap(), pit).macro(FRAME, 128).astype(np.float64)
    assert dark[64, 64].mean() < macro[64, 64].mean() - 10.0
    warm = GroundField(HULL, LandCoverMap(), flat_relief(), (1.1, 1.0, 0.9)).macro(FRAME, 128)
    assert warm[..., 0].astype(float).mean() > macro[..., 0].mean() + 10.0


def test_landforms_tint_the_macro_and_shift_the_mask():
    side = 128
    washes = np.zeros((side, side))
    washes[:, 60:68] = 1.0
    zero = np.zeros((side, side))
    found = Landform(FRAME, zero, zero, zero, washes)
    style = landform_look({"washTone": [1.2, 1.2, 1.2], "washLayer": "scrub"})
    plain = GroundField(HULL, LandCoverMap(), flat_relief())
    shaped = GroundField(HULL, LandCoverMap(), flat_relief(), landform=found, style=style)
    gain = shaped.macro(FRAME, side).astype(float) / np.maximum(plain.macro(FRAME, side), 1)
    assert gain[10, 64].mean() > 1.1
    assert gain[10, 10].mean() == pytest.approx(1.0, abs=0.01)
    scrub = 2
    assert shaped.mask(FRAME, side)[10, 64, scrub] > plain.mask(FRAME, side)[10, 64, scrub]
