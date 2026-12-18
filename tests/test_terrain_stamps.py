"""Ground stamps: contact shade, debris rings and colour bleed round objects."""

from dataclasses import replace

import numpy as np
import pytest

from stb_plus.core import Texture
from stb_plus.terrain import LAYERS, stamped_paint
from stb_plus.terrain.look import EditorPaint, TerrainPaint
from stb_plus.terrain.material import (
    EDITOR_MACRO_NAME,
    EDITOR_MASK_NAME,
    MACRO_NAME,
    MASK_NAME,
    TEXTURE_KIND,
    terrain_look,
)
from stb_plus.terrain.paint import MacroFrame
from stb_plus.terrain.stamps import (
    CELL_M,
    StampLook,
    coverage,
    frayed,
    peak,
    spread,
    stamp_fields,
    stamp_looks,
    stamped,
)

FRAME = MacroFrame(0.0, 0.0, 64.0)
ROCK = StampLook(0.5, 0.4, 2.0, "bare", 1.0, (0.8, 0.8, 0.8))
BLOCK = {"contactM": 0.5, "shade": 0.4, "ringM": 2.0, "layer": "bare", "ringWeight": 1.0}


def _disc(centre, radius):
    """Plan points filling a disc on the fine grid."""
    steps = np.arange(-radius, radius, CELL_M / 2)
    x, z = np.meshgrid(steps, steps)
    keep = x**2 + z**2 <= radius**2
    return np.stack([x[keep] + centre[0], z[keep] + centre[1]], axis=1)


def _plain(side=64):
    """An even mask (all on the first layer) and a mid-grey macro."""
    mask = np.zeros((side, side, 4), dtype=np.uint8)
    mask[..., 0] = 255
    return mask, np.full((side, side, 3), 200, dtype=np.uint8)


def test_stamp_looks_read_each_kind_and_default_the_tint():
    looks = stamp_looks({"rock": BLOCK, "tree": {**BLOCK, "tint": [0.5, 0.6, 0.7]}})
    assert looks["rock"] == StampLook(0.5, 0.4, 2.0, "bare", 1.0)
    assert looks["tree"].tint == (0.5, 0.6, 0.7)
    assert stamp_looks(None) == {}


@pytest.mark.parametrize(
    ("change", "message"),
    [
        ({"layer": "lava"}, "layer"),
        ({"ringM": 0.0}, "positive"),
        ({"shade": 1.5}, "shade"),
        ({"ringWeight": -1.0}, "negative"),
        ({"tint": [1.0]}, "three"),
    ],
)
def test_stamp_looks_refuse_bad_blocks(change, message):
    with pytest.raises(ValueError, match=message):
        stamp_looks({"rock": {**BLOCK, **change}})


def test_every_region_pack_stamps_on_its_own_layers():
    for region in ("arid", "temperate"):
        looks = terrain_look(region).stamps
        assert {"rock", "tree", "built"} <= set(looks)
        assert all(look.layer in LAYERS for look in looks.values())


def test_coverage_is_the_share_of_each_texel_covered():
    # A 1 m texel fully covered by fine cells, and one cell in another texel.
    full = np.stack(np.meshgrid(np.arange(4) * CELL_M + 0.1, np.arange(4) * CELL_M + 0.1), -1)
    points = np.vstack([full.reshape(-1, 2), [[10.1, 20.1]], [[-5.0, 3.0]]])
    cover = coverage(points, FRAME, 64)
    assert cover[0, 0] == pytest.approx(1.0)
    assert cover[20, 10] == pytest.approx(1 / 16)
    assert cover.sum() == pytest.approx(1 + 1 / 16)
    assert not coverage(np.zeros((0, 2)), FRAME, 64).any()


def test_coverage_saturates_when_cells_are_bigger_than_texels():
    cover = coverage(np.array([[0.5, 0.5]]), MacroFrame(0.0, 0.0, 1.0), 16)
    assert cover.max() == pytest.approx(1.0)


def test_spread_keeps_the_total_and_leaves_tiny_spreads_alone():
    image = np.zeros((32, 32), dtype=np.float32)
    image[16, 16] = 1.0
    assert np.array_equal(spread(image, 0.1), image)
    blurred = spread(image, 2.0)
    assert blurred.sum() == pytest.approx(1.0, abs=1e-5)
    assert blurred[16, 16] < 0.1
    assert blurred[16, 18] > blurred[16, 22]


def test_stamp_fields_are_strongest_at_the_object_and_fade_out():
    contact, ring = stamp_fields(_disc((32.0, 32.0), 1.5), ROCK, FRAME, 64)
    assert contact[32, 32] == pytest.approx(1.0)
    assert contact[32, 40] < 0.01
    assert ring[32, 34] > contact[32, 34]
    assert ring.max() <= 1.0


def test_stamped_darkens_and_tints_round_objects_and_keeps_the_mask_whole():
    mask, macro = _plain()
    feet = {"rock": _disc((32.0, 32.0), 1.5)}
    new_mask, new_macro = stamped((mask, macro), FRAME, feet, {"rock": ROCK})
    bare = LAYERS.index("bare")
    assert new_mask[32, 32, bare] > 100
    assert new_mask[2, 2, bare] == 0
    assert np.all(np.abs(new_mask.astype(int).sum(axis=2) - 255) <= 2)
    assert new_macro[32, 32, 0] < 120
    assert new_macro[2, 2, 0] == 200


def test_stamped_skips_kinds_without_a_look_or_points():
    mask, macro = _plain()
    feet = {"grass": _disc((10.0, 10.0), 1.0), "rock": np.zeros((0, 2))}
    new_mask, new_macro = stamped((mask, macro), FRAME, feet, {"rock": ROCK})
    assert np.array_equal(new_mask, mask)
    assert np.array_equal(new_macro, macro)


def _paint(stamps, *, editor_frame=FRAME):
    """A small terrain paint with an editor's ground painted in the same frame."""
    mask, macro = _plain()
    names = (MASK_NAME, MACRO_NAME, "layer.dds")
    textures = [Texture(TEXTURE_KIND, name, b"old") for name in names]
    own = [Texture(TEXTURE_KIND, name, b"old") for name in (EDITOR_MASK_NAME, EDITOR_MACRO_NAME)]
    editor = EditorPaint(None, own, "ground.kn5", editor_frame, (mask, macro))
    return TerrainPaint(
        FRAME, np.zeros((0, 2)), mask, None, textures, None, editor, macro=macro, stamps=stamps
    )


def test_stamped_paint_stamps_both_frames_and_re_encodes_their_textures():
    paint = _paint({"rock": ROCK})
    out = stamped_paint(paint, {"rock": _disc((32.0, 32.0), 1.5)})
    assert out.macro[32, 32, 0] < paint.macro[32, 32, 0]
    assert [t.data == b"old" for t in out.textures] == [False, False, True]
    assert all(t.data != b"old" for t in out.editor.textures)
    assert np.array_equal(out.editor.painted[1], out.macro)


def test_stamped_paint_leaves_paint_without_stamps_or_raw_macro_alone():
    feet = {"rock": _disc((32.0, 32.0), 1.5)}
    assert stamped_paint(_paint({}), feet).textures[0].data == b"old"
    bare = replace(_paint({"rock": ROCK}), macro=None)
    assert stamped_paint(bare, feet) is bare
    lone = _paint({"rock": ROCK}, editor_frame=None)
    assert stamped_paint(lone, feet).editor.textures[0].data == b"old"


def test_peak_is_one_without_spread_and_falls_with_it():
    assert peak(0.1) == pytest.approx(1.0)
    assert peak(1.0) > peak(3.0) > 0.0


def test_frayed_rings_keep_their_core_lose_their_fringe_and_wobble():
    ring = np.array([1.0, 0.5, 0.1], dtype=np.float32)
    calm = frayed(ring, np.zeros(3))
    assert calm[0] == pytest.approx(1.0)
    assert calm[2] == 0.0
    assert frayed(ring, np.ones(3))[1] > calm[1] > frayed(ring, -np.ones(3))[1]


def test_stamps_near_one_edge_leave_the_far_edge_untouched():
    contact, ring = stamp_fields(_disc((1.0, 32.0), 0.5), ROCK, FRAME, 64)
    assert ring[32, 1] == pytest.approx(1.0)
    assert ring[32, 63] < 1e-4
    assert contact[32, 63] < 1e-4


def test_an_object_just_outside_a_frame_still_bleeds_in():
    # The same rock seen from two frames that meet at x = 64: both stamp the seam alike.
    rock = _disc((65.0, 32.0), 0.5)
    left = stamp_fields(rock, ROCK, FRAME, 64)[1]
    right = stamp_fields(rock, ROCK, MacroFrame(64.0, 0.0, 64.0), 64)[1]
    assert left[32, 63] > 0.0
    assert left[32, 63] == pytest.approx(right[32, 0], abs=0.05)
