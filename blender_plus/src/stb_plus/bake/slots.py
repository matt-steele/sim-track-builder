"""The texture slots of the stock AC1 shaders that a node material is baked into.

A node material that is to reach the game ends in one "slots" node group, named for
its stock shader (`group_name`). The group's inputs are the shader's baked slots: a
colour input per texture and a value input for a texture's alpha. Whatever graph
feeds an input is baked to that slot's image; an unlinked input bakes its default.
Tiled slots (the detail textures) are not baked: they stay the pack's own textures.

The inputs are the group's contract (NFR-22): name, type, range and default, the
same list here and in the group Blender builds, checked by `contract_problems`.
"""

from __future__ import annotations

from dataclasses import dataclass
from functools import lru_cache

from stb_plus.compat import PROFILES_DIR, load_profile

GROUP_PREFIX = "stb_slots_"
"""What every slots node group's name starts with, before its shader's name."""
ALPHA_SUFFIX = "Alpha"
"""What a slot's alpha input is called, after the slot's name."""
FLAT_NORMAL = (0.5, 0.5, 1.0)
"""A tangent-space normal map's colour where the surface is not tilted."""
GROUP_OUTPUTS = ("Shader",)
"""Every slots group's outputs: the shader that previews its slots in the viewport."""
WHITE = (1.0, 1.0, 1.0)
BLACK = (0.0, 0.0, 0.0)
BAKE_PROFILE = "ac1"
"""The loader profile whose `maxTextureSide` caps every bake."""
MIN_SIDE = 4
"""Smallest baked side, texels: one DXT block."""


@dataclass(frozen=True)
class Slot:
    """One baked texture slot of a stock shader.

    Attributes:
        name: the shader's sampler (`txDiffuse`).
        default: the colour an unlinked input bakes, linear 0..1.
        colour: True for colour (stored sRGB), False for data (normals, masks).
        alpha: the alpha an unlinked alpha input bakes, or None for a slot with no
            alpha channel.

    """

    name: str
    default: tuple[float, float, float]
    colour: bool = False
    alpha: float | None = None

    @property
    def channels(self) -> int:
        """How many channels the baked image has: 4 with an alpha, else 3."""
        return 3 if self.alpha is None else 4


@dataclass(frozen=True)
class GroupInput:
    """One input of a slots node group: the contract's name, type, range and default.

    `kind` is "RGBA" for a colour input, "VALUE" for a number.
    """

    name: str
    kind: str
    low: float
    high: float
    default: tuple[float, ...]


STOCK_SLOTS: dict[str, tuple[Slot, ...]] = {
    "ksPerPixelMultiMap_NMDetail": (
        # The alpha fades the tiled detail out (painted lines draw their own colour).
        Slot("txDiffuse", WHITE, colour=True, alpha=0.0),
        Slot("txNormal", FLAT_NORMAL),
        Slot("txMaps", BLACK),
    ),
    "ksMultilayer_fresnel_nm": (
        Slot("txDiffuse", WHITE, colour=True),
        # Red, green and blue weigh the first three layers, the alpha the fourth.
        Slot("txMask", (1.0, 0.0, 0.0), alpha=0.0),
    ),
    "ksPerPixelNM": (
        Slot("txDiffuse", WHITE, colour=True, alpha=1.0),
        Slot("txNormal", FLAT_NORMAL),
    ),
}
"""Baked slots by stock shader: the road's, the terrain's, and the plain normal-mapped
shader that high-resolution geometry is baked down to."""


def stock_slots(shader: str) -> tuple[Slot, ...]:
    """The baked slots of `shader`. Raises ValueError for a shader with no bake plan."""
    if shader not in STOCK_SLOTS:
        known = ", ".join(sorted(STOCK_SLOTS))
        raise ValueError(f"no bake slots for shader {shader!r} (known: {known})")
    return STOCK_SLOTS[shader]


def group_name(shader: str) -> str:
    """Name of the slots node group of `shader`."""
    return GROUP_PREFIX + shader


def group_contract(shader: str) -> tuple[GroupInput, ...]:
    """The inputs the slots node group of `shader` must have, in order."""
    inputs = []
    for slot in stock_slots(shader):
        inputs.append(GroupInput(slot.name, "RGBA", 0.0, 1.0, (*slot.default, 1.0)))
        if slot.alpha is not None:
            inputs.append(GroupInput(slot.name + ALPHA_SUFFIX, "VALUE", 0.0, 1.0, (slot.alpha,)))
    return tuple(inputs)


def group_outputs(shader: str) -> tuple[str, ...]:
    """The outputs the slots node group of `shader` must have, in order: one shader.

    Raises ValueError for a shader with no bake plan.
    """
    stock_slots(shader)
    return GROUP_OUTPUTS


def output_problems(shader: str, found: tuple[str, ...]) -> list[str]:
    """What differs between the outputs `found` on a group and `shader`'s contract."""
    wanted = group_outputs(shader)
    return (
        [] if found == wanted else [f"outputs are {list(found)}, the contract says {list(wanted)}"]
    )


def contract_problems(shader: str, found: tuple[GroupInput, ...]) -> list[str]:
    """What differs between the inputs `found` on a group and `shader`'s contract.

    One sentence per missing, extra, reordered or differing input; empty when they agree.
    """
    wanted = group_contract(shader)
    by_name = {item.name: item for item in found}
    problems = [f"input {item.name} is missing" for item in wanted if item.name not in by_name]
    names = {item.name for item in wanted}
    problems += [
        f"input {item.name} is not in the contract" for item in found if item.name not in names
    ]
    for item in wanted:
        have = by_name.get(item.name)
        if have is not None and have != item:
            problems.append(f"input {item.name} is {have}, the contract says {item}")
    if not problems and [i.name for i in found] != [i.name for i in wanted]:
        problems.append("inputs are out of order")
    return problems


@lru_cache(maxsize=1)
def max_side() -> int:
    """The largest texture side the bake's loader profile allows, texels."""
    profile = load_profile(PROFILES_DIR / f"{BAKE_PROFILE}.json")
    return profile.max_texture_side.value


def capped_side(side: int, limit: int | None = None) -> int:
    """The largest power of two no larger than `side`, `limit` and the loader's largest side.

    At least `MIN_SIDE`. A preset's texture size is the `limit`, so one scene bakes
    smaller for Low.
    """
    ceiling = max_side() if limit is None else min(limit, max_side())
    wanted = max(MIN_SIDE, min(side, ceiling))
    return 1 << (wanted.bit_length() - 1)
