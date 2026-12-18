"""Bake plans: stock-shader slots, the slots group's contract and sizes (FR-33, NFR-22)."""

from dataclasses import replace

import numpy as np
import pytest

from stb_plus.bake import (
    STOCK_SLOTS,
    Slot,
    capped_side,
    contract_problems,
    fill_uncovered,
    group_contract,
    group_name,
    image_difference,
    max_side,
    stock_slots,
    uv_islands,
)
from stb_plus.build import STOCK_SHADERS
from stb_plus.compat import PROFILES_DIR, load_profile

ROAD = "ksPerPixelMultiMap_NMDetail"
TERRAIN = "ksMultilayer_fresnel_nm"


def test_every_bake_plan_is_for_a_stock_shader():
    assert set(STOCK_SLOTS) <= set(STOCK_SHADERS)
    assert [slot.name for slot in stock_slots(ROAD)] == ["txDiffuse", "txNormal", "txMaps"]
    assert [slot.name for slot in stock_slots(TERRAIN)] == ["txDiffuse", "txMask"]
    with pytest.raises(ValueError, match="ksWindscreen"):
        stock_slots("ksWindscreen")


def test_a_slot_with_an_alpha_bakes_four_channels():
    assert Slot("txMask", (1.0, 0.0, 0.0), alpha=0.0).channels == 4
    assert Slot("txNormal", (0.5, 0.5, 1.0)).channels == 3


def test_the_contract_lists_a_colour_per_slot_and_a_value_per_alpha():
    contract = group_contract(ROAD)
    assert group_name(ROAD) == "stb_slots_ksPerPixelMultiMap_NMDetail"
    assert [item.name for item in contract] == [
        "txDiffuse",
        "txDiffuseAlpha",
        "txNormal",
        "txMaps",
    ]
    assert contract[1].kind == "VALUE"
    assert contract[2].default == (0.5, 0.5, 1.0, 1.0)
    assert all((item.low, item.high) == (0.0, 1.0) for item in contract)


def test_contract_problems_name_each_difference():
    contract = group_contract(ROAD)
    assert contract_problems(ROAD, contract) == []
    assert contract_problems(ROAD, contract[1:]) == ["input txDiffuse is missing"]
    extra = (*contract, replace(contract[0], name="txSnow"))
    assert contract_problems(ROAD, extra) == ["input txSnow is not in the contract"]
    wide = (replace(contract[0], high=2.0), *contract[1:])
    assert "contract says" in contract_problems(ROAD, wide)[0]
    assert contract_problems(ROAD, contract[::-1]) == ["inputs are out of order"]


def test_sides_are_capped_to_a_power_of_two_inside_the_limit():
    assert capped_side(4096) == 4096
    assert capped_side(8192) == 4096
    assert capped_side(3000, 2048) == 2048
    assert capped_side(1000, 2048) == 512
    assert capped_side(1) == 4
    # The loader profile's largest side caps a preset's limit too.
    assert max_side() == load_profile(PROFILES_DIR / "ac1.json").max_texture_side.value == 4096
    assert capped_side(8192, 8192) == 4096


def test_image_difference_counts_texels_over_the_tolerance():
    base = np.full((10, 10, 3), 100, dtype=np.uint8)
    near = base.copy()
    near[0, 0] = (104, 100, 97)
    close = image_difference(near, base)
    assert (close.worst, close.bad_share, close.passed) == (4, 0.0, True)
    far = base.copy()
    far[:2] = 140
    off = image_difference(far, base)
    assert off.worst == 40
    assert off.bad_share == pytest.approx(0.2)
    assert not off.passed
    assert off.mean == pytest.approx(8.0)
    with pytest.raises(ValueError, match="shape"):
        image_difference(base, base[:5])


def test_texels_a_bake_did_not_reach_are_filled_from_the_nearest_baked_ones():
    # Left half red and covered, one green texel covered far right; the rest unreached.
    image = np.zeros((8, 8, 3), dtype=np.uint8)
    covered = np.zeros((8, 8), dtype=bool)
    image[:, :4], covered[:, :4] = (200, 0, 0), True
    image[0, 7], covered[0, 7] = (0, 100, 0), True
    filled = fill_uncovered(image, covered)
    assert np.array_equal(filled[covered], image[covered])
    assert tuple(filled[0, 6]) == (0, 100, 0)
    assert filled[7, 4, 0] > 150
    assert filled[~covered].any(axis=1).all()
    # Nothing to fill, or nothing to fill from: the image itself.
    assert fill_uncovered(image, np.ones((8, 8), dtype=bool)) is image
    assert fill_uncovered(image, np.zeros((8, 8), dtype=bool)) is image
    with pytest.raises(ValueError, match="square power-of-two"):
        fill_uncovered(np.zeros((6, 6, 3), dtype=np.uint8), np.ones((6, 6), dtype=bool))


def test_a_difference_can_be_read_inside_a_mask_only():
    # NFR-23: a bake is compared inside its UV islands; the fill outside is not the graph's.
    base = np.zeros((4, 4, 3), dtype=np.uint8)
    other = base.copy()
    other[:, 2:] = 90
    where = np.zeros((4, 4), dtype=bool)
    where[:, :2] = True
    inside = image_difference(other, base, where=where)
    assert (inside.worst, inside.mean, inside.bad_share) == (0, 0.0, 0.0)
    assert image_difference(other, base).bad_share == 0.5
    with pytest.raises(ValueError, match="no texel"):
        image_difference(other, base, where=np.zeros((4, 4), dtype=bool))


def test_uv_islands_cover_the_triangles_texel_centres_and_shrink_by_the_inset():
    # A triangle over the lower-left half (v = 0 is row 0) of an 8-texel image.
    half = np.array([[[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]]])
    island = uv_islands(half, 8)
    assert island[[0, 0, 6], [0, 6, 0]].all()
    assert not island[[7, 4], [7, 4]].any()
    assert island.sum() == 36  # centres on the diagonal count
    # Both halves: the whole image; an inset of one takes its outer ring off.
    square = np.concatenate([half, [[[1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]]])
    assert uv_islands(square, 8).all()
    inset = uv_islands(square, 8, inset=1)
    assert inset.sum() == 36
    assert inset[1:7, 1:7].all()
    # Clockwise corners count as well as anticlockwise.
    assert (uv_islands(half[:, ::-1], 8) == island).all()
