"""What the barrier node groups are given: their contracts and each part's input values (T-120).

A barrier part's mesh comes from one of two Geometry Nodes groups in the `.blend`,
both fed the wall's frame (`barriers.WallFrame`): one point per station on the face
line, carrying the frame's vectors and heights as point attributes (`stb_out`, `stb_forward`,
`stb_top`, `stb_bottom`, `stb_s` and `stb_reach`).
`STB Barrier Swept` sweeps a section of `barrier_parts.SECTIONS` between the top and
the foot, kept from folding by the station's reach, caps both ends and writes UVs
round the section; `STB Barrier Placed` stands posts or tyre stacks at a spacing along
the frame, each from the face back, foot to top. `barrier_reads` takes them back.
"""

from __future__ import annotations

from stb_plus.bake import GroupInput
from stb_plus.build.barrier_parts import (
    ARMCO_POST,
    ARMCO_POST_SPACING_M,
    SECTIONS,
    SHAPES,
    TYRE_SIDES,
    PlacedPart,
    SweptPart,
)

DEFAULT_TILE_M = 1.0
"""A group's `Tile` when nothing sets it: UVs in metres."""
SWEPT_CONTRACT: tuple[GroupInput, ...] = (
    GroupInput("Geometry", "GEOMETRY", 0.0, 0.0, ()),
    GroupInput("Section", "INT", 0.0, float(len(SECTIONS) - 1), (0.0,)),
    GroupInput("Flip", "INT", 0.0, 1.0, (0.0,)),
    GroupInput("Tile", "VALUE", 0.01, 100.0, (DEFAULT_TILE_M,)),
)
"""The swept group's inputs in order.

`Geometry` is the frame; `Section` indexes `SECTIONS`; `Flip` is 1 when the faces must
turn the other way round (a right-hand wall, or a back panel, but not both); `Tile` is
metres per texture repeat, so the UVs come out as the kn5 draws them.
"""
SWEPT_OUTPUTS: dict[str, str] = {"Geometry": "GEOMETRY", "stb_uv": "FLOAT2"}
"""The swept group's output contract: its one geometry output, then its point attribute.

The geometry starts with a grid of (stations, section points) vertices, station-major
(vertex = station * points + point), then one n-gon cap at each end (none for a
section of two points, which has no area). `stb_uv` holds each vertex's UVs in texture
repeats: u along by distance, v round the section from its first point.
"""
PLACED_CONTRACT: tuple[GroupInput, ...] = (
    GroupInput("Geometry", "GEOMETRY", 0.0, 0.0, ()),
    GroupInput("Shape", "INT", 0.0, float(len(SHAPES) - 1), (0.0,)),
    GroupInput("Spacing", "VALUE", 0.1, 100.0, (ARMCO_POST_SPACING_M,)),
    GroupInput("Along", "VALUE", 0.01, 10.0, (ARMCO_POST[0],)),
    GroupInput("Near", "VALUE", 0.0, 10.0, (ARMCO_POST[1],)),
    GroupInput("Far", "VALUE", 0.01, 10.0, (ARMCO_POST[2],)),
    GroupInput("Sides", "INT", 3.0, 64.0, (float(TYRE_SIDES),)),
    GroupInput("Tile", "VALUE", 0.01, 100.0, (DEFAULT_TILE_M,)),
    GroupInput("Phase", "VALUE", 0.0, 2.0, (0.5,)),
)
"""The placed group's inputs in order.

`Geometry` is the frame; `Shape` indexes `SHAPES` (a box post, or a tyre stack of
`Sides` sides). One stands every `Spacing` metres, the first `Phase` spacings in, each
`Along` long (a box) and reaching from `Near` to `Far` behind the face, foot to top.
"""
PLACED_OUTPUTS: dict[str, str] = {"Geometry": "GEOMETRY", "stb_s": "FLOAT"}
"""The placed group's output contract: its one geometry output, then its point attribute.

The geometry is the shapes, realised: no bottoms, faces out, its face corners carrying
the UVs (in texture repeats) as the mesh's UV map. `stb_s` holds each vertex's shape's
distance along, for cutting the shapes into chunks.
"""


def part_values(part: SweptPart | PlacedPart, side: str, tile_m: float) -> dict[str, float]:
    """The input values of `part`'s group for a wall on `side`, drawn at `tile_m` a repeat.

    A swept part's faces turn the other way round on the right, and for a back panel
    (but not both); a placed part's shape stands the same on either side.
    """
    if isinstance(part, SweptPart):
        return {
            "Section": float(list(SECTIONS).index(part.section)),
            "Flip": float((side == "right") != part.back),
            "Tile": tile_m,
        }
    along, near, far = part.size
    return {
        "Shape": float(SHAPES.index(part.shape)),
        "Spacing": part.spacing_m,
        "Along": along,
        "Near": near,
        "Far": far,
        "Tile": tile_m,
        "Phase": part.phase,
    }
