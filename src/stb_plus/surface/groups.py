"""The road material's node groups and their contracts (NFR-22): the layered material in Blender.

The Blender road material (`blender/road_layers.py`) is built from these groups, each
small and named by what it does, wired as `recipe.compose` composes in numpy:

- `stb_road_masks`: the wear masks (`masks`) sampled at a UV, as twelve fields;
- `stb_road_asphalt`: the asphalt's colour multiplier from tone, wear, sealant and dust;
- `stb_road_paint`: the paint's colour, darkened by rubber and dusted;
- `stb_road_maps`: specular, gloss and reflection for `txMaps`;
- `stb_road_height`: the surface's height in metres from every layer that moves it;
- `stb_road_normal`: a tangent-space normal from the heights one texel either side;
- `stb_srgb_to_linear`: the exact sRGB curve, so a colour the graph composes in the
  texture's own units bakes back to the same bytes.

Each group's inputs carry the recipe's values as defaults (`LayerRecipe`), so a person
who changes, say, the rubber's darkening on the group in Blender changes the bake.
`group_contracts` lists every group's inputs (name, kind, range, default) and outputs;
`group_problems` compares a built group with its contract.
"""

from __future__ import annotations

from dataclasses import dataclass

from stb_plus.bake import GroupInput
from stb_plus.surface.masks import MASK_IMAGES, NEUTRAL_FIELDS, field_range
from stb_plus.surface.recipe import RECIPE, LayerRecipe

ROAD_GROUP_PREFIX = "stb_road_"
"""What every road layer group's name starts with."""
TO_LINEAR = "stb_srgb_to_linear"
"""Name of the sRGB curve group."""
ROAD_FIELDS = tuple(name for names in MASK_IMAGES.values() for name in names)
"""The twelve wear fields, in mask order."""
HEIGHT_RANGE = (-0.02, 0.02)
"""Range of a layer's height input, metres."""
GAIN_RANGE = (-1.0, 1.0)
"""Range of a layer's specular or gloss gain."""
COLOUR = (0.0, 1.0)
"""Range recorded for a colour input (Blender keeps no range on colours)."""


@dataclass(frozen=True)
class GroupContract:
    """A node group's inputs (in order) and outputs as (name, kind) pairs, kinds as `GroupInput`."""

    inputs: tuple[GroupInput, ...]
    outputs: tuple[tuple[str, str], ...]


def _field(name: str) -> GroupInput:
    """A wear field input over the field's range, defaulting to no wear."""
    neutral = NEUTRAL_FIELDS.get(name, 0.0)
    return GroupInput(name.capitalize(), "VALUE", *field_range(name), (neutral,))


def _value(name: str, value: float, limits: tuple[float, float] = (0.0, 1.0)) -> GroupInput:
    """A number input of the recipe."""
    return GroupInput(name, "VALUE", limits[0], limits[1], (round(value, 6),))


def _colour(name: str, rgb: tuple[float, float, float]) -> GroupInput:
    """A colour input of the recipe."""
    return GroupInput(name, "RGBA", *COLOUR, (*(round(v, 6) for v in rgb), 1.0))


def _fields(*names: str) -> tuple[GroupInput, ...]:
    """The field inputs `names`, in order."""
    return tuple(_field(name) for name in names)


def asphalt_contract(recipe: LayerRecipe) -> GroupContract:
    """The asphalt group: tone, the darkening layers, sealant and dust, and the recipe's values."""
    darkening = tuple(recipe.darkening)
    inputs = _fields("tone", *darkening, "sealant", "dust")
    inputs += tuple(_value(f"{n.capitalize()} darkening", recipe.darkening[n]) for n in darkening)
    inputs += (
        _value("Sealant tone", recipe.sealant_tone),
        _colour("Dust colour", recipe.dust_rgb),
        _value("Dust strength", recipe.dust_strength),
    )
    return GroupContract(inputs, (("Colour", "RGBA"),))


def paint_contract(recipe: LayerRecipe) -> GroupContract:
    """The paint group: the paint left and the layers that dirty it, and the recipe's values.

    Its alpha is the paint left times the paint's alpha.
    """
    inputs = (
        *_fields("rubber", "marks", "dust", "grime", "painted"),
        _colour("Paint colour", recipe.paint_rgb),
        _value("Paint alpha", recipe.paint_alpha),
        _value("Detail mean", recipe.detail_mean),
        _value("Grime amount", recipe.grime_amplitude),
        _value("Rubber on paint", recipe.rubber_on_paint),
        _colour("Dust on paint colour", recipe.dust_colour),
        _value("Dust on paint", recipe.dust_on_paint),
    )
    return GroupContract(inputs, (("Colour", "RGBA"), ("Alpha", "VALUE")))


def maps_contract(recipe: LayerRecipe) -> GroupContract:
    """The maps group: the layers that change the shine, and the recipe's base and gains."""
    names = tuple(recipe.maps_gain)
    inputs = _fields(*names)
    inputs += tuple(
        _value(n, v)
        for n, v in zip(("Specular", "Gloss", "Reflection"), recipe.maps_base, strict=True)
    )
    for name in names:
        spec, gloss = recipe.maps_gain[name]
        inputs += (
            _value(f"{name.capitalize()} specular", spec, GAIN_RANGE),
            _value(f"{name.capitalize()} gloss", gloss, GAIN_RANGE),
        )
    return GroupContract(inputs, (("Maps", "RGBA"),))


def height_contract(recipe: LayerRecipe) -> GroupContract:
    """The height group: the layers that move the surface, and each one's height in metres."""
    names = tuple(recipe.height_m)
    inputs = _fields(*names)
    inputs += tuple(
        _value(f"{n.capitalize()} height", recipe.height_m[n], HEIGHT_RANGE) for n in names
    )
    return GroupContract(inputs, (("Height", "VALUE"),))


def normal_contract(recipe: LayerRecipe) -> GroupContract:
    """The normal group: the heights one texel left, right, down and up, the texel and the gain."""
    sides = tuple(
        GroupInput(n, "VALUE", *HEIGHT_RANGE, (0.0,)) for n in ("Left", "Right", "Down", "Up")
    )
    texel = _value("Texel", 0.05, (0.0, 1.0))
    inputs = (*sides, texel, _value("Gain", recipe.normal_gain, (0.0, 100.0)))
    return GroupContract(inputs, (("Normal", "RGBA"),))


def group_contracts(recipe: LayerRecipe = RECIPE) -> dict[str, GroupContract]:
    """Every road layer group's contract by group name."""
    masks = GroupContract(
        (GroupInput("UV", "VECTOR", 0.0, 1.0, (0.0, 0.0, 0.0)),),
        tuple((name.capitalize(), "VALUE") for name in ROAD_FIELDS),
    )
    to_linear = GroupContract((_colour("Colour", (1.0, 1.0, 1.0)),), (("Linear", "RGBA"),))
    return {
        ROAD_GROUP_PREFIX + "masks": masks,
        ROAD_GROUP_PREFIX + "asphalt": asphalt_contract(recipe),
        ROAD_GROUP_PREFIX + "paint": paint_contract(recipe),
        ROAD_GROUP_PREFIX + "maps": maps_contract(recipe),
        ROAD_GROUP_PREFIX + "height": height_contract(recipe),
        ROAD_GROUP_PREFIX + "normal": normal_contract(recipe),
        TO_LINEAR: to_linear,
    }


def group_problems(wanted: GroupContract, found: GroupContract) -> list[str]:
    """One sentence per input or output that differs between `found` and `wanted`; empty if none."""
    problems = []
    if [item.name for item in found.inputs] != [item.name for item in wanted.inputs]:
        problems.append(
            f"inputs are {[i.name for i in found.inputs]}, the contract says "
            f"{[i.name for i in wanted.inputs]}"
        )
    else:
        problems += [
            f"input {have.name} is {have}, the contract says {want}"
            for have, want in zip(found.inputs, wanted.inputs, strict=True)
            if have != want
        ]
    if found.outputs != wanted.outputs:
        problems.append(f"outputs are {found.outputs}, the contract says {wanted.outputs}")
    return problems
