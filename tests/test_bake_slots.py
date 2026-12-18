"""Bake plans: stock-shader slots, the slots group's contract and sizes (FR-33, NFR-22)."""

from dataclasses import replace

import numpy as np
import pytest

from stb_plus.bake import (
    STOCK_SLOTS,
    Slot,
    capped_side,
    contract_problems,
    group_contract,
    group_name,
    image_difference,
    stock_slots,
)
from stb_plus.build import STOCK_SHADERS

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
