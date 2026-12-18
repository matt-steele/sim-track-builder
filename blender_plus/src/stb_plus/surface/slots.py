"""The road's baked slots shrunk to a preset's side by area, so thin paint survives.

A slot bake samples its graph once per texel, at the texel's middle. Baked straight
at a cheaper preset's smaller side, a painted line narrower than a texel falls between
the samples and is lost (the marks check then fails). The road is baked at its wear
maps' side instead and each slot box-averaged down: a line keeps a share of every
texel it crosses, as a mip level would, and the normal map is renormalised after.
"""

from __future__ import annotations

import numpy as np

from stb_plus.core import renormalise, shrink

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
