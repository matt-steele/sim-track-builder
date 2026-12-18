"""The road material's node group contracts (T-119, NFR-22), checked without Blender."""

from dataclasses import replace

from stb_plus.bake import GroupInput
from stb_plus.surface.groups import (
    ROAD_FIELDS,
    ROAD_GROUP_PREFIX,
    TO_LINEAR,
    GroupContract,
    group_contracts,
    group_problems,
)
from stb_plus.surface.recipe import RECIPE, LayerRecipe


def test_every_group_is_declared_and_the_masks_give_every_field():
    contracts = group_contracts()
    names = {
        ROAD_GROUP_PREFIX + n for n in ("masks", "asphalt", "paint", "maps", "height", "normal")
    }
    assert set(contracts) == names | {TO_LINEAR}
    masks = contracts[ROAD_GROUP_PREFIX + "masks"]
    assert [name for name, _ in masks.outputs] == [f.capitalize() for f in ROAD_FIELDS]
    assert masks.inputs[0].kind == "VECTOR"


def test_the_recipe_sets_the_defaults_and_fields_default_to_no_wear():
    contracts = group_contracts()
    asphalt = {item.name: item for item in contracts[ROAD_GROUP_PREFIX + "asphalt"].inputs}
    assert asphalt["Rubber darkening"].default == (RECIPE.darkening["rubber"],)
    assert asphalt["Tone"].default == (1.0,)
    assert (asphalt["Tone"].low, asphalt["Tone"].high) == (0.6, 1.4)
    assert asphalt["Dust colour"].default == (*RECIPE.dust_rgb, 1.0)
    paint = contracts[ROAD_GROUP_PREFIX + "paint"]
    assert paint.outputs == (("Colour", "RGBA"), ("Alpha", "VALUE"))
    maps = {item.name: item for item in contracts[ROAD_GROUP_PREFIX + "maps"].inputs}
    assert maps["Dust gloss"].default == (RECIPE.maps_gain["dust"][1],)
    height = {item.name: item for item in contracts[ROAD_GROUP_PREFIX + "height"].inputs}
    assert height["Relief height"].default == (RECIPE.height_m["relief"],)
    normal = {item.name: item for item in contracts[ROAD_GROUP_PREFIX + "normal"].inputs}
    assert normal["Gain"].default == (RECIPE.normal_gain,)
    # Another recipe changes the defaults, so a look can carry its own.
    darker = LayerRecipe(darkening={"rubber": 0.9})
    other = group_contracts(darker)[ROAD_GROUP_PREFIX + "asphalt"].inputs
    assert {item.name: item for item in other}["Rubber darkening"].default == (0.9,)


def test_group_problems_name_what_differs():
    wanted = group_contracts()[ROAD_GROUP_PREFIX + "height"]
    assert group_problems(wanted, wanted) == []
    changed = replace(wanted.inputs[0], default=(0.5,))
    found = GroupContract((changed, *wanted.inputs[1:]), wanted.outputs)
    assert group_problems(wanted, found) == [
        f"input {changed.name} is {changed}, the contract says {wanted.inputs[0]}"
    ]
    missing = GroupContract(wanted.inputs[1:], (("Depth", "VALUE"),))
    problems = group_problems(wanted, missing)
    assert problems[0].startswith("inputs are")
    assert problems[1].startswith("outputs are")
    extra = GroupContract((*wanted.inputs, GroupInput("X", "VALUE", 0, 1, (0.0,))), wanted.outputs)
    assert len(group_problems(wanted, extra)) == 1
