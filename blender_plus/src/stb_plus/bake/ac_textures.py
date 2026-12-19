"""AC1 texture downsampling: the step between the full-fidelity scene and the kn5 (STBG-4).

The Blender scene keeps every baked texture at its source resolution. The loader's
largest side (`maxTextureSide` of the AC1 profile) and the preset's `bakeSidePx` are
limits of the kn5 only, so they are applied here, when the kn5's textures are written.
A `.stbg` export reads the scene's own images and never passes through this module.
"""

from __future__ import annotations

import numpy as np

from stb_plus.bake.slots import MIN_SIDE, capped_side
from stb_plus.core import renormalise, shrink

SCENE_MAX_SIDE = 8192
"""The largest side a bake in the scene may have, texels (a memory guard, not the loader's cap)."""

NORMAL_SLOT = "txNormal"
"""The slot that holds a tangent-space normal map."""


def shrunk_slots(baked: dict[str, np.ndarray], side: int) -> dict[str, np.ndarray]:
    """Every slot of `baked` (square uint8 images) box-averaged to `side`, normals unit.

    Slots already at `side` are returned as they are. Raises ValueError unless
    `side` divides a slot's side.
    """
    shrunk = {}
    for name, pixels in baked.items():
        if pixels.shape[0] == side:
            shrunk[name] = pixels
            continue
        small = shrink(pixels, side)
        if name == NORMAL_SLOT:
            small[:, :, :3] = renormalise(small)
        shrunk[name] = small
    return shrunk


def scene_side(side: int, ceiling: int = SCENE_MAX_SIDE) -> int:
    """The largest power of two no larger than `side` and `ceiling`, at least `MIN_SIDE`.

    This is how the scene sizes a bake: the loader's cap is not applied.
    """
    wanted = max(MIN_SIDE, min(side, ceiling))
    return 1 << (wanted.bit_length() - 1)


def ac_side(side: int, limit: int | None = None) -> int:
    """The side a texture of `side` texels is written at in an AC1 kn5.

    Within the loader's largest side and the preset's `limit` (None: only the loader's).
    """
    return min(side, capped_side(side, limit))


def ac_slots(baked: dict[str, np.ndarray], limit: int | None = None) -> dict[str, np.ndarray]:
    """Every slot of `baked` (square uint8 images, one side) reduced to the kn5's side.

    The reduction is the box average of `shrunk_slots`, normals renormalised. Slots
    already within the limits come back as they are. Raises ValueError for no slots.
    """
    if not baked:
        raise ValueError("no slots to reduce")
    side = ac_side(next(iter(baked.values())).shape[0], limit)
    return shrunk_slots(baked, side)


def ac_map(pixels: np.ndarray, limit: int | None = None) -> np.ndarray:
    """One normal map (square uint8, RGB) reduced to the kn5's side, vectors unit length."""
    return ac_slots({"txNormal": pixels}, limit)["txNormal"]
