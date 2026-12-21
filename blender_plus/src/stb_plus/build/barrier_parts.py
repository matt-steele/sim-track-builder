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

A metal barrier (`armco`) may carry 1 to `MAX_LAYERS` energy diffusion layers on its road
side (`parts_for`): from the face outward each layer is a grey crash block, uninterrupted
along the wall, then red standoff blocks with gaps between them, `LAYER_DEPTH_M` in all;
the rails and posts stand behind the last layer. The outermost crash block may carry a
generic advertising surface. The sizes match the editor's (`wall/layers.rs`).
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


MAX_LAYERS = 3
"""Most energy diffusion layers on a metal barrier (the schema's `layers` maximum)."""
STANDOFF_DEPTH_M = 0.3
"""How deep a red standoff block is, across the wall."""
CRASH_DEPTH_M = 0.6
"""How deep a grey crash block is, across the wall."""
LAYER_DEPTH_M = STANDOFF_DEPTH_M + CRASH_DEPTH_M
"""How deep one layer is: its crash block and its standoffs."""
STANDOFF_LENGTH_M = 0.5
"""Length of a standoff block along the wall."""
STANDOFF_SPACING_M = 1.2
"""Distance between standoff blocks along the wall: the gap between is spacing minus length."""
FENCE_GAP_M = 0.01
"""Gap between the fence's front panel and its back panel, so they never coincide."""
SECTIONS: dict[str, np.ndarray] = {
    "concrete": np.array(
        [[0.0, FOOT], [0.0, 0.05], [0.05, 0.0], [0.30, 0.0], [0.35, 0.05], [0.40, FOOT]]
    ),
    "armco": _stacked_beams(ARMCO_BEAMS),
    "fence": np.array([[0.0, FOOT], [0.0, 0.0]]),
    "fence_back": np.array([[FENCE_GAP_M, FOOT], [FENCE_GAP_M, 0.0]]),
    "sheet": np.array([[0.0, FOOT], [0.0, 0.0]]),
}
"""Sections by name, in the order of the swept group's `Section` input.

Concrete: upright face, chamfered top, a back that leans out to a 0.4 m foot. Armco:
three W-beam rails stacked from the top of the wall, front from the foot up, then the back down.
Fence: one upright panel from the foot to the top, seen from the road; its back panel
sits `FENCE_GAP_M` behind, seen from behind (coincident panels render black). Sheet: the
tyre wall's plain upright facing, from the foot to the top.
"""


def _crash_section(layer: int) -> np.ndarray:
    """The crash block of `layer` (0 nearest the road): face, top and back, open at the foot."""
    near = layer * LAYER_DEPTH_M
    return np.array(
        [[near, FOOT], [near, 0.0], [near + CRASH_DEPTH_M, 0.0], [near + CRASH_DEPTH_M, FOOT]]
    )


def _layered_armco(layers: int) -> np.ndarray:
    """The armco rail behind `layers` diffusion layers: the plain section moved back."""
    moved = SECTIONS["armco"].copy()
    moved[:, 0] += layers * LAYER_DEPTH_M
    return moved


for _layer in range(MAX_LAYERS):
    SECTIONS[f"crash_{_layer}"] = _crash_section(_layer)
    SECTIONS[f"armco_{_layer + 1}"] = _layered_armco(_layer + 1)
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
URETHANE = "polish_urethane"
"""Material of the tyre wall's bolted urethane facing sheet."""
CRASH = "polish_crash"
"""Material of the grey crash blocks of a diffusion layer."""
CRASH_AD = "polish_crash_ad"
"""Material of the outermost crash block when it carries the generic advertising surface."""
STANDOFF = "polish_standoff"
"""Material of the red standoff blocks of a diffusion layer."""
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
TYRE_ROWS = 4
"""Rows of tyre stacks across a tyre wall, every other one shifted half a stack along."""
TYRE_SPACING_M = 2.0 * TYRE_RADIUS_M + 0.02
"""Distance between tyre stacks along a row: a tyre's width plus a small gap."""
TYRE_ROW_PITCH_M = 0.46
"""Distance between rows: less than a tyre's width, as shifted stacks nest between."""
TYRE_FACING_GAP_M = 0.02
"""Gap between the urethane facing and the first row, so the two never coincide."""
TYRE_PHASES = (0.5, 1.0)
"""A row's first stack, in spacings from the wall's start: even rows and odd rows."""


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
    """A shape of `SHAPES` stood every `spacing_m`, the first `phase` spacings in.

    `size` is (along, near, far) in metres.
    """

    part: str
    material: str
    spacing_m: float
    shape: str
    size: tuple[float, float, float]
    phase: float = 0.5

    @property
    def depth_m(self) -> float:
        """How far behind the face the part reaches."""
        return self.size[2]


def _tyre_rows() -> tuple[PlacedPart, ...]:
    """The tyre wall's rows of stacks, nearest the road first, alternate rows shifted."""
    rows = []
    for row in range(TYRE_ROWS):
        near = TYRE_FACING_GAP_M + row * TYRE_ROW_PITCH_M
        size = (2.0 * TYRE_RADIUS_M, near, near + 2.0 * TYRE_RADIUS_M)
        phase = TYRE_PHASES[row % len(TYRE_PHASES)]
        rows.append(PlacedPart(f"tyres_{row}", TYRES, TYRE_SPACING_M, "tyre", size, phase))
    return tuple(rows)


KINDS: dict[str, tuple[SweptPart | PlacedPart, ...]] = {
    "concrete": (SweptPart("", CONCRETE, "concrete"),),
    "armco": (
        SweptPart("rail", STEEL, "armco"),
        PlacedPart("posts", STEEL, ARMCO_POST_SPACING_M, "box", ARMCO_POST),
    ),
    "tyreWall": (SweptPart("facing", URETHANE, "sheet"), *_tyre_rows()),
    "catchFence": (
        SweptPart("fence", FENCE, "fence"),
        SweptPart("fence_back", FENCE, "fence_back", back=True),
        PlacedPart("posts", STEEL, FENCE_POST_SPACING_M, "box", FENCE_POST),
    ),
}
"""Parts of each wall kind the schema allows."""


def parts_for(kind: str, layers: int = 0, ad: bool = False) -> tuple[SweptPart | PlacedPart, ...]:
    """The parts of a `kind` wall with `layers` diffusion layers and, if `ad`, the ad surface.

    Only a metal barrier (`armco`) takes layers: each puts a crash block and standoffs on
    the road side and moves the rails and posts back. `KeyError` for an unknown kind,
    ValueError for layers on another kind or outside 0 to `MAX_LAYERS`.
    """
    # Step 1: a wall without layers is just its kind's parts.
    base = KINDS[kind]
    if not layers:
        return base
    if kind != "armco" or not 0 < layers <= MAX_LAYERS:
        raise ValueError(
            f"{kind} cannot have {layers} diffusion layers (a metal barrier, 0 to {MAX_LAYERS})"
        )
    # Step 2: each layer's crash block (swept) and standoffs (placed), nearest the road first.
    parts: list[SweptPart | PlacedPart] = []
    for layer in range(layers):
        front = layer * LAYER_DEPTH_M
        material = CRASH_AD if ad and layer == 0 else CRASH
        parts.append(SweptPart(f"crash_{layer}", material, f"crash_{layer}"))
        size = (STANDOFF_LENGTH_M, front + CRASH_DEPTH_M, front + LAYER_DEPTH_M)
        parts.append(PlacedPart(f"standoff_{layer}", STANDOFF, STANDOFF_SPACING_M, "box", size))
    # Step 3: the rails and posts behind the last layer.
    back = layers * LAYER_DEPTH_M
    near, far = ARMCO_POST[1] + back, ARMCO_POST[2] + back
    posts = PlacedPart("posts", STEEL, ARMCO_POST_SPACING_M, "box", (ARMCO_POST[0], near, far))
    return (*parts, SweptPart("rail", STEEL, f"armco_{layers}"), posts)
