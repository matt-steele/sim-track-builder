"""What plants do to the ground's colour: forest floor, meadows and mown verges (T-110)."""

import numpy as np
import pytest

from stb_plus.terrain import GroundField, LandCoverMap, MacroFrame, ground_relief
from stb_plus.terrain.field import GridField
from stb_plus.terrain.flora import (
    FloraLook,
    canopy,
    class_share,
    flora_look,
    forest_tone,
    meadow_tone,
)
from stb_plus.terrain.material import terrain_look

FRAME = MacroFrame(-512.0, -512.0, 1024.0)
HULL = np.array([[-50.0, -50.0], [50.0, -50.0], [50.0, 50.0], [-50.0, 50.0]])
LOOK = flora_look({
    "canopyShade": 0.7, "deepShade": 0.5, "litter": 0.2, "floorTone": [1.1, 0.9, 0.7],
    "mossTone": [0.8, 1.3, 0.8], "mossCover": 0.4, "lushTone": [0.9, 1.1, 0.9],
    "strawTone": [1.1, 1.0, 0.8], "vergeTone": [1.0, 1.1, 0.9], "forestWeight": 1.0,
})  # fmt: skip


def cover(west: int, east: int) -> LandCoverMap:
    """A cover map with class `west` for x < 0 and `east` beyond, 100 m cells."""
    classes = np.full((21, 21), west, dtype=np.float64)
    classes[:, 10:] = east
    return LandCoverMap(GridField((-1000.0, -1000.0), 100.0, classes))


def test_flora_look_reads_a_block_and_defaults_to_no_effect():
    assert LOOK.floor_tone == (1.1, 0.9, 0.7)
    assert LOOK.forest_weight == 1.0
    assert flora_look(None) == FloraLook()


@pytest.mark.parametrize(
    "block", [{"floorTone": [1.0, 1.0]}, {"canopyShade": 1.5}, {"mossCover": -0.1}]
)
def test_flora_look_refuses_bad_blocks(block):
    with pytest.raises(ValueError, match="flora"):
        flora_look(block)


def test_class_share_follows_the_classes_and_is_zero_without_data():
    share = class_share(cover(10, 30), (10,), (FRAME, 128), 5.0)
    assert share[64, 5] == pytest.approx(1.0)
    assert share[64, 120] == pytest.approx(0.0)
    assert 0.0 < share[64, 64] < 1.0  # the edge is blended
    assert not class_share(LandCoverMap(), (10,), (FRAME, 128), 5.0).any()


def test_canopy_is_deeper_inside_a_stand_than_at_its_edge():
    edge, deep = canopy(cover(10, 30), (FRAME, 128))
    assert edge[64, 5] == pytest.approx(1.0)
    assert deep[64, 5] > deep[64, 60]
    assert not deep[64, 120]


def test_forest_floor_is_darker_and_browner_under_trees_than_in_a_meadow():
    tone = forest_tone(LOOK, cover(10, 30), (FRAME, 128), 0)
    under, open_ground = tone[64, 5], tone[64, 120]
    assert under[0] / under[2] > open_ground[0] / open_ground[2] or under.mean() < 1.0
    assert under.mean() < 0.8
    assert open_ground.mean() > 0.8
    assert np.allclose(open_ground, 1.0, atol=0.3)  # litter noise is the only change


def test_meadows_vary_between_lush_and_straw_and_forests_have_none():
    tone = meadow_tone(LOOK, cover(10, 30), (FRAME, 128), 0)
    assert np.allclose(tone[:, :20], 1.0)  # forest: untouched
    meadow = tone[:, 80:]
    assert meadow[..., 1].max() > 1.05
    assert meadow[..., 2].min() < 0.9


def test_ground_field_macro_and_mask_use_the_flora():
    xs = np.arange(-512.0, 512.0, 8.0)
    x, z = np.meshgrid(xs, xs)
    relief = ground_relief(FRAME, np.c_[x.ravel(), np.zeros(x.size), z.ravel()], 128)
    plain = GroundField(HULL, cover(10, 30), relief)
    lived = GroundField(HULL, cover(10, 30), relief, flora=LOOK)
    assert lived.macro(FRAME, 128)[64, 5].mean() < plain.macro(FRAME, 128)[64, 5].mean()
    assert lived.mask(FRAME, 128)[64, 60, 2] > plain.mask(FRAME, 128)[64, 60, 2]
    tone = lived.verge_tone(FRAME, 128)
    assert tone[64, 64, 1] == pytest.approx(1.1, abs=0.01)
    assert tone[2, 2, 1] == pytest.approx(1.0)


def test_the_temperate_pack_ships_a_darker_mossy_forest_floor():
    flora = terrain_look("temperate").flora
    assert flora.deep_shade < flora.canopy_shade < 1.0
    assert flora.moss_tone[1] > 1.0 > flora.moss_tone[0]
    assert terrain_look("arid").flora == FloraLook()
