"""What landforms do to the ground's colour and layers, per region (T-98; FR-9)."""

import numpy as np
import pytest

from stb_plus.terrain import MacroFrame
from stb_plus.terrain.cover import LAYERS
from stb_plus.terrain.landform import Landform
from stb_plus.terrain.weathering import (
    NO_TONE,
    LandformLook,
    Strengths,
    landform_look,
    strengths,
    tone_mix,
    warped_patches,
    weathered_tone,
    weathered_weights,
)

FRAME = MacroFrame(0.0, 0.0, 512.0)
ARID = {
    "washTone": [1.1, 1.05, 1.0],
    "rockTone": [0.8, 0.7, 0.6],
    "patchCover": 0.3,
    "washLayer": "grass",
    "rockLayer": "bare",
}


def test_landform_look_reads_a_manifest_block_and_defaults_to_no_effect():
    look = landform_look(ARID)
    assert look.wash_tone == (1.1, 1.05, 1.0)
    assert look.crest_tone == NO_TONE
    assert look.patch_cover == 0.3
    assert landform_look(None) == LandformLook()
    assert landform_look({}) == LandformLook()


@pytest.mark.parametrize(
    "bad",
    [{"washTone": [1.0, 1.0]}, {"patchCover": 1.5}, {"washLayer": "editor"}, {"rockLayer": "x"}],
)
def test_landform_look_refuses_a_broken_block(bad):
    with pytest.raises(ValueError, match="landform"):
        landform_look(bad)


def test_warped_patches_cover_about_the_share_asked():
    spots = warped_patches(FRAME, 128, 0.3, 0)
    assert spots.shape == (128, 128)
    assert spots.min() >= 0.0
    assert spots.max() <= 1.0
    assert 0.15 < (spots > 0.5).mean() < 0.45
    assert not warped_patches(FRAME, 32, 0.0, 0).any()


def test_tone_mix_eases_each_tone_in_by_its_strength():
    half = np.full((2, 2), 0.5)
    out = tone_mix([(half, (0.5, 1.0, 1.0)), (np.ones((2, 2)), (1.0, 2.0, 1.0))])
    assert out[0, 0].tolist() == [0.75, 2.0, 1.0]


def test_strengths_put_washes_in_beds_and_rock_on_steep_faces():
    side = 64
    washes = np.zeros((side, side))
    washes[:, 30:34] = 1.0
    slope = np.zeros((side, side))
    slope[:, :8] = 2.0
    convexity = np.zeros((side, side))
    convexity[:, 50:] = 1.0
    zero = np.zeros((side, side))
    found = strengths(Landform(FRAME, slope, zero, convexity, washes), FRAME, side)
    assert not strengths(
        Landform(FRAME, slope, zero, convexity, washes), FRAME, side, None
    ).rill.any()
    assert found.wash[10, 31] > 0.9
    assert found.bank[10, 29] > 0.5
    assert found.bank[10, 31] == 0.0
    assert found.bank[10, 10] == 0.0
    assert found.rock[10, 2] == 1.0
    assert found.rock[10, 40] == 0.0
    assert found.crest[10, 60] == 1.0
    assert found.hollow[10, 60] == 0.0


def test_weathered_tone_and_weights_follow_the_strengths():
    look = landform_look(ARID)
    zero, one = np.zeros((2, 2)), np.ones((2, 2))
    found = Strengths(one, zero, zero, zero, zero, zero)
    tone = weathered_tone(look, found, one)
    assert tone[0, 0].tolist() == pytest.approx([1.1, 1.05, 1.0])  # patches give way to washes
    weights = weathered_weights(
        look, Strengths(one, zero, one, zero, zero, zero), np.zeros((2, 2, 4))
    )
    assert weights[0, 0, LAYERS.index("grass")] > 0.0
    assert weights[0, 0, LAYERS.index("bare")] > 0.0
    assert weights[0, 0, 0] == 0.0
