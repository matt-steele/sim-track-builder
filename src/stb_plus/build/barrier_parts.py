"""What each kind of wall is made of: its swept and placed parts, and their materials.

One table, `KINDS`, keyed by the schema's wall kinds. Materials are the edges style
pack's (`edge_look`), which the export adds to the kn5 itself, so a part can draw with
whatever it is made of: armco rails and every post are galvanised steel, a catch fence
panel is chain link. UVs are in metres; `edge_look` scales them to each texture.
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

CONCRETE = "polish_concrete"
"""Material of concrete walls."""
STEEL = "polish_steel"
"""Material of armco rails and every post."""
TYRES = "polish_tyres"
"""Material of tyre stacks."""
FENCE = "polish_fence"
"""Material of catch fence panels (chain link, alpha tested)."""
ARMCO_POST_SPACING_M = 2.0
"""Distance between armco posts."""
ARMCO_POST = (0.1, (0.06, 0.21))
"""Armco post: length along, and its near and far side outward of the face."""
FENCE_POST_SPACING_M = 3.0
"""Distance between catch fence posts."""
FENCE_POST = (0.08, (0.01, 0.09))
"""Catch fence post: length along, and its near and far side outward of the face."""
TYRE_SPACING_M = 2.0 * TYRE_RADIUS_M + 0.02
"""Distance between tyre stacks: a tyre's width plus a small gap."""


@dataclass(frozen=True)
class SweptPart:
    """A section swept along the stations; `back` draws its other side (a panel seen from both)."""

    part: str
    material: str
    section: np.ndarray
    back: bool = False


@dataclass(frozen=True)
class PlacedPart:
    """A solid repeated every `spacing_m` along the wall, made by `make`."""

    part: str
    material: str
    spacing_m: float
    make: Callable[[Placement], Solid]


def _post(size: tuple[float, tuple[float, float]], where: Placement) -> Solid:
    """A post of `size` (along, (near, far)) standing at `where`."""
    return box(where, size[0], size[1])


KINDS: dict[str, tuple[SweptPart | PlacedPart, ...]] = {
    "concrete": (SweptPart("", CONCRETE, CONCRETE_SECTION),),
    "armco": (
        SweptPart("rail", STEEL, ARMCO_SECTION),
        PlacedPart("posts", STEEL, ARMCO_POST_SPACING_M, partial(_post, ARMCO_POST)),
    ),
    "tyreWall": (PlacedPart("", TYRES, TYRE_SPACING_M, tyre_stack),),
    "catchFence": (
        SweptPart("fence", FENCE, FENCE_SECTION),
        SweptPart("fence_back", FENCE, FENCE_BACK_SECTION, back=True),
        PlacedPart("posts", STEEL, FENCE_POST_SPACING_M, partial(_post, FENCE_POST)),
    ),
}
"""Parts of each wall kind the schema allows."""
