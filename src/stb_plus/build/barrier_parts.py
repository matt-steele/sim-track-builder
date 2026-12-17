"""What each kind of wall is made of: its swept and placed parts, and their materials.

One table, `KINDS`, keyed by the schema's wall kinds. Materials are the editor's own
wall materials, reused as they are. Every part draws with its own kind's material, since
the editor writes a wall material only for the kinds a track uses. The editor's armco and
catch fence textures are drawn over transparent pixels, so the modelled rail and posts
sample an opaque band only.
"""

from __future__ import annotations

from collections.abc import Callable
from dataclasses import dataclass
from functools import partial

import numpy as np

from stb_plus.build.barrier_shapes import (
    ARMCO_SECTION,
    CONCRETE_SECTION,
    FENCE_BACK_SECTION,
    FENCE_SECTION,
    TYRE_RADIUS_M,
    Placement,
    Solid,
    box,
    tyre_stack,
)

ARMCO_BAND_V = 0.05
"""A v inside the opaque top band of the editor's armco texture (alpha 255 above 0.18)."""
ARMCO_POST_SPACING_M = 2.0
"""Distance between armco posts."""
ARMCO_POST = (0.1, (0.06, 0.21))
"""Armco post: length along, and its near and far side outward of the face."""
FENCE_BAND_V = 0.008
"""A v inside the opaque grey top rail of the editor's catch fence texture (4 of 256 rows)."""
FENCE_POST_SPACING_M = 3.0
"""Distance between catch fence posts."""
FENCE_POST = (0.08, (0.01, 0.09))
"""Catch fence post: length along, and its near and far side outward of the face."""
TYRE_SPACING_M = 2.0 * TYRE_RADIUS_M + 0.02
"""Distance between tyre stacks: a tyre's width plus a small gap."""


@dataclass(frozen=True)
class SweptPart:
    """A section swept along the stations.

    `band_v` pins every v to one value (None: v runs round the section); `back` draws
    the section's other side (for a panel seen from both sides).
    """

    part: str
    material: str
    section: np.ndarray
    band_v: float | None = None
    back: bool = False


@dataclass(frozen=True)
class PlacedPart:
    """A solid repeated every `spacing_m` along the wall, made by `make`.

    `band_v` pins every v to one value, as for swept parts.
    """

    part: str
    material: str
    spacing_m: float
    make: Callable[[Placement], Solid]
    band_v: float | None = None


def _post(size: tuple[float, tuple[float, float]], where: Placement) -> Solid:
    """A post of `size` (along, (near, far)) standing at `where`."""
    return box(where, size[0], size[1])


KINDS: dict[str, tuple[SweptPart | PlacedPart, ...]] = {
    "concrete": (SweptPart("", "wall_concrete", CONCRETE_SECTION),),
    "armco": (
        SweptPart("rail", "wall_armco", ARMCO_SECTION, band_v=ARMCO_BAND_V),
        PlacedPart(
            "posts", "wall_armco", ARMCO_POST_SPACING_M, partial(_post, ARMCO_POST), ARMCO_BAND_V
        ),
    ),
    "tyreWall": (PlacedPart("", "wall_tyrewall", TYRE_SPACING_M, tyre_stack),),
    "catchFence": (
        SweptPart("fence", "wall_catchfence", FENCE_SECTION),
        SweptPart("fence_back", "wall_catchfence", FENCE_BACK_SECTION, back=True),
        PlacedPart(
            "posts",
            "wall_catchfence",
            FENCE_POST_SPACING_M,
            partial(_post, FENCE_POST),
            FENCE_BAND_V,
        ),
    ),
}
"""Parts of each wall kind the schema allows."""
