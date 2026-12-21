"""What each kind of wall is made of: its swept and placed parts, as data for the node groups.

One table, `KINDS`, keyed by the schema's wall kinds. A swept part names a section of
`SECTIONS` for the `STB Barrier Swept` group to sweep along the wall; a placed part names
a shape of `SHAPES` (a post or a tyre stack) and the size and spacing the `STB Barrier
Placed` group stands it at. Nothing here makes a mesh: the groups do (T-120).

Sections are lists of (outward, down) points in metres, read from the road-facing face
outward and from the wall's top downward; a down of `FOOT` means "the foot of the
physics wall", so a section always reaches the ground the physics wall stands in.
Nothing is ever in front of the face (outward < 0): the face is where the car hits.

Materials are the edges style pack's (`edge_look`), which the export adds to the kn5
itself: armco rails and every post are galvanised steel, a catch fence panel is chain
link. The groups write UVs in texture repeats of each material's tile.
"""

from __future__ import annotations

from dataclasses import dataclass

import numpy as np

FOOT = 1000.0
"""A section's down value meaning "at the physics wall's foot" (deeper than any wall)."""
_W_BEAM = [[0.0, 0.0], [0.05, 0.08], [0.0, 0.155], [0.05, 0.23], [0.0, 0.31]]
ARMCO_BEAM_HEIGHT_M = 0.31
"""Height of one W-beam section."""
ARMCO_BEAMS = 3
"""W-beam sections stacked edge to edge from the top: a racing barrier, about 3 ft high."""
ARMCO_THICKNESS_M = 0.004
"""Thickness of the armco rail's steel."""


def _stacked_beams(count: int) -> np.ndarray:
    """`count` W-beams butted edge to edge from the top, as one closed section.

    The front runs from the lowest beam's foot up to the top, the back from the top down,
    so the stack reads as one rail with a joint line where each beam meets the next.
    """
    front: list[list[float]] = []
    for k in reversed(range(count)):
        offset = k * ARMCO_BEAM_HEIGHT_M
        beam = [[o, d + offset] for o, d in _W_BEAM[::-1]]
        # A beam's top is the next beam's foot: keep that point once.
        front.extend(beam if not front else beam[1:])
    back = [[o + ARMCO_THICKNESS_M, d] for o, d in front[::-1]]
    return np.array([*front, *back], dtype=np.float64)


FENCE_GAP_M = 0.01
"""Gap between the fence's front panel and its back panel, so they never coincide."""
SECTIONS: dict[str, np.ndarray] = {
    "concrete": np.array(
        [[0.0, FOOT], [0.0, 0.05], [0.05, 0.0], [0.30, 0.0], [0.35, 0.05], [0.40, FOOT]]
    ),
    "armco": _stacked_beams(ARMCO_BEAMS),
    "fence": np.array([[0.0, FOOT], [0.0, 0.0]]),
    "fence_back": np.array([[FENCE_GAP_M, FOOT], [FENCE_GAP_M, 0.0]]),
}
"""Sections by name, in the order of the swept group's `Section` input.

Concrete: upright face, chamfered top, a back that leans out to a 0.4 m foot. Armco:
three W-beam rails stacked from the top of the wall, front from the foot up, then the back down.
Fence: one upright panel from the foot to the top, seen from the road; its back panel
sits `FENCE_GAP_M` behind, seen from behind (coincident panels render black).
"""
SHAPES = ("box", "tyre")
"""Placed shapes, in the order of the placed group's `Shape` input."""
TYRE_SIDES = 8
"""Sides of each tyre stack's prism."""
TYRE_RADIUS_M = 0.3
"""Radius of a tyre stack."""
CONCRETE = "polish_concrete"
"""Material of concrete walls."""
STEEL = "polish_steel"
"""Material of armco rails and every post."""
TYRES = "polish_tyres"
"""Material of tyre stacks."""
FENCE = "polish_fence"
"""Material of catch fence panels (chain link, alpha tested)."""
ARMCO_POST_SPACING_M = 3.0
"""Distance between armco posts (10 ft)."""
ARMCO_POST = (0.1, 0.06, 0.21)
"""Armco post: length along, and its near and far side outward of the face."""
FENCE_POST_SPACING_M = 3.0
"""Distance between catch fence posts."""
FENCE_POST = (0.08, 0.01, 0.09)
"""Catch fence post: length along, and its near and far side outward of the face."""
TYRE_STACK = (2.0 * TYRE_RADIUS_M, 0.0, 2.0 * TYRE_RADIUS_M)
"""Tyre stack: a tyre's width along, touching the face, one width deep."""
TYRE_SPACING_M = 2.0 * TYRE_RADIUS_M + 0.02
"""Distance between tyre stacks: a tyre's width plus a small gap."""


@dataclass(frozen=True)
class SweptPart:
    """A section of `SECTIONS` swept along the stations; `back` faces away from the road."""

    part: str
    material: str
    section: str
    back: bool = False

    @property
    def depth_m(self) -> float:
        """How far behind the face the part reaches."""
        return float(SECTIONS[self.section][:, 0].max())


@dataclass(frozen=True)
class PlacedPart:
    """A shape of `SHAPES` stood every `spacing_m`; `size` is (along, near, far) in metres."""

    part: str
    material: str
    spacing_m: float
    shape: str
    size: tuple[float, float, float]

    @property
    def depth_m(self) -> float:
        """How far behind the face the part reaches."""
        return self.size[2]


KINDS: dict[str, tuple[SweptPart | PlacedPart, ...]] = {
    "concrete": (SweptPart("", CONCRETE, "concrete"),),
    "armco": (
        SweptPart("rail", STEEL, "armco"),
        PlacedPart("posts", STEEL, ARMCO_POST_SPACING_M, "box", ARMCO_POST),
    ),
    "tyreWall": (PlacedPart("", TYRES, TYRE_SPACING_M, "tyre", TYRE_STACK),),
    "catchFence": (
        SweptPart("fence", FENCE, "fence"),
        SweptPart("fence_back", FENCE, "fence_back", back=True),
        PlacedPart("posts", STEEL, FENCE_POST_SPACING_M, "box", FENCE_POST),
    ),
}
"""Parts of each wall kind the schema allows."""
