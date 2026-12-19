"""Kerb frames: what the kerb node group builds each shipped kerb from (T-120).

The kerb's mesh comes from the Geometry Nodes group `STB Kerb` (built to
`KERB_CONTRACT`) in the `.blend`; this module plans what it is given, without Blender.
A frame is one point per station on the conformed road's edge (taken at each station by
the same expression as the road, dev bible: build on the host's cross-sections, flush
at its borders, so no crack can open between road and kerb), the level outward
direction there, the kerb's width (narrowing to nothing over `KERB_TAPER_M` at each
end, and kept from folding on bends tighter than the kerb is wide) and the lap
distance. The group sweeps the design profile across, lays every column but the shared
one on the KERB physics, adds the skirt and writes the UVs; `kerbs` reads it back.
"""

from __future__ import annotations

from dataclasses import dataclass
from typing import Any

import numpy as np

from stb_plus.bake import GroupInput
from stb_plus.build.conform import EDGE_REACH_M, EDGE_STEP_M, LEVEL_REACH_M
from stb_plus.build.edge_frames import Track, at_stations, frames, outward, stations
from stb_plus.build.edge_sweep import limit_reach
from stb_plus.build.road import RoadGrid

KERB_MATERIAL = "polish_kerb"
"""The kerb material: the editor's kerb texture, worn (the pack's is only the fallback)."""
KERB_COLUMNS = 13
"""Vertices across the kerb's top, inner edge to outer edge."""
KERB_TAPER_M = 2.0
"""Length over which a kerb narrows to nothing at each end (the editor's, on Cholla r2)."""
KERB_SKIRT_M = 0.05
"""How far the skirt under the outer edge reaches below it."""
PROFILES = ("flat", "ramp", "rounded")
"""Kerb profiles the schema allows, in the order of the group's `Profile` input."""
CUSTOM_PROFILE = "custom"
"""The profile of a kerb edited by hand: its shape is in the physics meshes, not a preset."""
GROUP_CUSTOM_PROFILE = "flat"
"""The group preset a custom kerb is built with: it adds no rise of its own (the physics lay it)."""
SIDES = ("left", "right")
DEFAULT_HEIGHT_M = 0.05
"""The group's `Height` when nothing sets it (a typical kerb's rise)."""
DEFAULT_TILE_M = 1.0
"""The group's `Tile` when nothing sets it: UVs in metres."""
"""Road sides, in the order of the group's `Side` input."""
KERB_CONTRACT: tuple[GroupInput, ...] = (
    GroupInput("Geometry", "GEOMETRY", 0.0, 0.0, ()),
    GroupInput("Physics", "COLLECTION", 0.0, 0.0, ()),
    GroupInput("Columns", "INT", 2.0, 64.0, (float(KERB_COLUMNS),)),
    GroupInput("Profile", "INT", 0.0, 2.0, (2.0,)),
    GroupInput("Side", "INT", 0.0, 1.0, (0.0,)),
    GroupInput("Height", "VALUE", 0.0, 1.0, (DEFAULT_HEIGHT_M,)),
    GroupInput("Skirt", "VALUE", 0.0, 1.0, (KERB_SKIRT_M,)),
    GroupInput("Step", "VALUE", 0.001, 0.1, (EDGE_STEP_M,)),
    GroupInput("Reach", "VALUE", 0.0, 1.0, (EDGE_REACH_M,)),
    GroupInput("Level Reach", "VALUE", 0.1, 10.0, (LEVEL_REACH_M,)),
    GroupInput("Tile", "VALUE", 0.01, 100.0, (DEFAULT_TILE_M,)),
)
"""The kerb group's inputs in order.

`Geometry` is the frame (one point per station with the point attributes `stb_out`,
`stb_width` and `stb_s`: outward vector, width and lap distance) and
`Physics` the collection of KERB physics meshes it lays the kerb on. `Profile` and
`Side` index `PROFILES` and `SIDES`; heights and steps are metres; `Tile` is metres per
texture repeat, so the UVs come out as the kn5 draws them.
"""
KERB_OUTPUTS: dict[str, str] = {
    "Geometry": "GEOMETRY",
    "stb_uv": "FLOAT2",
    "stb_missed": "BOOLEAN",
    "stb_pulled": "BOOLEAN",
}
"""The kerb group's output contract: its one geometry output, then its point attributes.

The geometry is a grid of (stations, `Columns` + 1) vertices, station-major (vertex =
station * (columns + 1) + column): column 0 the road edge, the last the skirt.
`stb_uv` holds each vertex's UVs in texture repeats (u across, v along); `stb_missed`
marks vertices that found no physics, `stb_pulled` those found only by stepping in.
The face corners also carry the UVs as the mesh's UV map, for the `.blend` to draw.
"""


@dataclass(frozen=True)
class KerbFrame:
    """One kerb's frame (kn5 frame): stations, edge points, outward vectors and widths."""

    element: str
    side: str
    profile: str
    height_m: float
    s: np.ndarray
    inner: np.ndarray
    out: np.ndarray
    widths: np.ndarray
    narrowed: int


@dataclass(frozen=True)
class KerbPlan:
    """The frames of a document's kerbs, how many kerbs it has, and the fit's tolerance."""

    frames: tuple[KerbFrame, ...]
    kerbs: int
    tolerance_m: float


def taper(s: np.ndarray, width_m: float) -> np.ndarray:
    """The kerb's width at each distance: full in the middle, nothing at both ends."""
    from_ends = np.minimum(s - s[0], s[-1] - s)
    return np.asarray(width_m * np.clip(from_ends / KERB_TAPER_M, 0.0, 1.0))


def kerb_plan(
    kerbs: list[dict[str, Any]], track: Track, road: RoadGrid, tolerance_m: float
) -> KerbPlan:
    """The frame of every document kerb with a stretch to build on (empty ones are left out).

    Raises ValueError for a profile or side the schema does not allow.
    """
    found = [frame_of(kerb, track, road) for kerb in kerbs]
    return KerbPlan(tuple(f for f in found if f is not None), len(kerbs), tolerance_m)


def frame_of(kerb: dict[str, Any], track: Track, road: RoadGrid) -> KerbFrame | None:
    """One kerb's frame; None when its stretch is empty."""
    allowed = (*PROFILES, CUSTOM_PROFILE)
    if kerb["profile"] not in allowed:
        raise ValueError(f"unknown kerb profile {kerb['profile']!r}; expected one of {allowed}")
    # Step 1: stations on the road's rows, and the road edge at each, shared exactly.
    where = stations(track, (kerb["sRange"][0], kerb["sRange"][1]))
    if len(where) < 2:
        return None
    side = kerb["side"]
    edge_column = 0 if side == "right" else road.shape[1] - 1
    inner = at_stations(road.positions[:, edge_column], where)
    _, left, _ = frames(track, where)
    out = outward(left, side)
    # Step 2: the width, tapered at the ends and kept from folding on tight bends.
    widths = taper(where.s, float(kerb["widthM"]))
    offsets = np.zeros((len(widths), 1, 2))
    offsets[:, 0, 0] = widths
    narrowed = limit_reach(inner, out, offsets)
    return KerbFrame(
        kerb["id"], side, kerb["profile"], float(kerb["heightM"]),
        where.s, inner, out, offsets[:, 0, 0].copy(), narrowed,
    )  # fmt: skip


def group_values(frame: KerbFrame, tile_m: float) -> dict[str, float]:
    """The kerb group's input values for `frame`, drawn with a texture of `tile_m` a repeat."""
    # A hand-edited kerb takes its shape from the physics, so the group adds no preset rise.
    preset = GROUP_CUSTOM_PROFILE if frame.profile == CUSTOM_PROFILE else frame.profile
    return {
        "Profile": float(PROFILES.index(preset)),
        "Side": float(SIDES.index(frame.side)),
        "Height": frame.height_m,
        "Tile": tile_m,
    }
