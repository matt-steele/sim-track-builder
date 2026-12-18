"""Filling the texels a bake did not reach, so mips never blend in the clear colour.

A bake writes the texels inside the UV islands plus a small margin. The mip chain
averages far wider than that margin, so whatever is left outside the islands bleeds
onto the surface's edges at a distance. `fill_uncovered` gives every texel outside
the islands the average of the baked texels nearest it (a pull-push pyramid), which
is what the islands' own edges already look like.
"""

from __future__ import annotations

import numpy as np

HALF = 2
"""Each pyramid level halves the side."""


def fill_uncovered(image: np.ndarray, covered: np.ndarray) -> np.ndarray:
    """`image` with each texel outside `covered` set from the nearest covered texels.

    `image` is uint8 (side, side, channels) and `covered` bool (side, side), the side
    a power of two. Covered texels come back unchanged; an image with no covered
    texel, or none uncovered, comes back as it is. Raises ValueError for another shape.
    """
    side = image.shape[0]
    if image.shape[:2] != (side, side) or covered.shape != (side, side) or side & (side - 1):
        raise ValueError(f"fill needs a square power-of-two image and mask, got {image.shape}")
    if covered.all() or not covered.any():
        return image
    # Step 1: pull: sums of covered colour and their counts, halved down to one texel.
    weight = covered.astype(np.float32)
    levels = [(image.astype(np.float32) * weight[:, :, None], weight)]
    while levels[-1][1].shape[0] > 1:
        colour, weight = levels[-1]
        half = weight.shape[0] // HALF
        levels.append(
            (
                colour.reshape(half, HALF, half, HALF, -1).sum(axis=(1, 3)),
                weight.reshape(half, HALF, half, HALF).sum(axis=(1, 3)),
            )
        )
    # Step 2: push: from the top down, a level's empty texels take the level above's.
    filled = levels[-1][0] / levels[-1][1][:, :, None]
    for colour, weight in reversed(levels[:-1]):
        above = filled.repeat(HALF, axis=0).repeat(HALF, axis=1)
        mean = colour / np.maximum(weight, 1.0)[:, :, None]
        filled = np.where(weight[:, :, None] > 0.0, mean, above)
    return np.asarray(np.rint(filled), dtype=np.uint8)
