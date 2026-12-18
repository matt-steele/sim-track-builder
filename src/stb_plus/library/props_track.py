"""Own-work trackside furniture: marshal post, distance board, hoarding, cone, Tecpro run.

Sizes follow docs/reference/TRACKSIDE.md (sections 4 and 5). Every model stands on
the ground at its origin and faces the track along -z (its front, where signs read).
Each builder takes `low`: the low-detail variant keeps the silhouette with fewer
parts, for the presets' far LOD.
"""

from __future__ import annotations

from itertools import pairwise

import numpy as np

from stb_plus.library.mesh import (
    FRONT_FACE,
    PropMesh,
    Upright,
    box,
    circle,
    front_around,
    merged,
    prism,
    sign_quad,
)

CONCRETE = "prop_concrete"
"""Catalogue material of cast concrete (plinths, walls)."""
STEEL = "prop_steel_galvanised"
"""Catalogue material of galvanised steel (posts, frames)."""
CLADDING = "prop_cladding"
"""Catalogue material of profiled metal sheet (roofs)."""
WHITE = "prop_paint_white"
"""Catalogue material of white-painted surfaces (board backs, frames)."""
BLACK = "prop_paint_black"
"""Catalogue material of black-painted surfaces (light panels)."""
ORANGE = "prop_plastic_orange"
"""Catalogue material of orange plastic (cones)."""
TECPRO_COLOURS = ("prop_tecpro_red", "prop_tecpro_white")
"""Catalogue materials of Tecpro blocks, alternating along a run."""
SIGN_MARSHAL = "sign_marshal_post"
"""Catalogue material of a marshal post's number board."""
SIGN_HOARDING = "sign_hoarding"
"""Catalogue material of an advertising hoarding (fictional sponsors only)."""
DISTANCE_SIGN = "sign_distance_{metres}"
"""Catalogue material of a distance board, by its number of metres."""

POST_M = 2.6
"""Marshal post: plinth side, metres (about 2.5 m square, TRACKSIDE.md section 5)."""
POST_HEIGHT_M = 2.6
"""Marshal post: height of the roof's underside."""
BOARD_SIZE_M = (1.8, 0.8, 0.15)
"""Distance board: width, height and depth of the panel, a wide frangible box (T-92)."""
BOARD_FOOT_M = 0.35
"""Distance board: height of the panel's lower edge; real boards stand low."""
BOARD_FEET_M = (0.12, 0.5)
"""Distance board: width and depth of each of its two low black feet."""
HOARDING_HEIGHT_M = 1.0
"""Hoarding: panel height (boards 1 to 1.5 m tall)."""
HOARDING_FOOT_M = 0.3
"""Hoarding: height of the panel's lower edge."""
POST_SPACING_M = 2.0
"""Hoarding: distance between its frame posts."""
CONE_HEIGHT_M = 0.7
"""Cone: height (0.5 to 0.75 m)."""
TECPRO_BLOCK_M = (1.5, 1.2, 1.0)
"""Tecpro block: length along the run, height, depth (1.2 m high, 1 m wide)."""
TECPRO_GAP_M = 0.03
"""Tecpro: gap between neighbouring blocks."""


def marshal_post(low: bool = False) -> list[PropMesh]:
    """A marshal post: plinth, corner posts, low walls, roof, number board and light panel."""
    half = POST_M / 2.0
    # Step 1: plinth and roof, which also make the low variant's silhouette.
    parts = box((POST_M, 0.15, POST_M), (0.0, 0.075, 0.0), CONCRETE)
    parts += box((POST_M + 0.4, 0.12, POST_M + 0.4), (0.0, POST_HEIGHT_M + 0.06, 0.0), CLADDING)
    if low:
        # No backing slab here, so the plain sign cannot overlap a host face.
        parts.append(sign_quad((1.2, 0.6), (0.0, POST_HEIGHT_M + 0.42, -half - 0.21), SIGN_MARSHAL))
        parts += box(
            (POST_M, POST_HEIGHT_M - 0.15, 0.2), (0.0, POST_HEIGHT_M / 2, half - 0.1), CONCRETE
        )
        return merged(parts)
    # Step 2: four corner posts, a waist-high back and side walls, a light panel.
    for x in (-half + 0.06, half - 0.06):
        for z in (-half + 0.06, half - 0.06):
            parts += box((0.1, POST_HEIGHT_M - 0.15, 0.1), (x, POST_HEIGHT_M / 2 + 0.07, z), STEEL)
    parts += box((POST_M, 1.1, 0.12), (0.0, 0.7, half - 0.06), CONCRETE)
    for x in (-half + 0.06, half - 0.06):
        parts += box((0.12, 1.1, POST_M - 0.24), (x, 0.7, 0.0), CONCRETE)
    parts += box((0.8, 0.8, 0.12), (half - 0.5, POST_HEIGHT_M - 0.5, -half - 0.08), BLACK)
    parts += _sign_backing((1.3, 0.7), (1.2, 0.6), (POST_HEIGHT_M + 0.42, -half - 0.21))
    return merged(parts)


def _sign_backing(
    outer: tuple[float, float], inner: tuple[float, float], place: tuple[float, float]
) -> list[PropMesh]:
    """A white backing slab with its front face replaced by a sign and a white border.

    `outer` and `inner` are (width, height) of the slab and the sign, `place` the
    centre's (y, z of the front plane). The sign sits exactly in the front plane, with
    no host polygon behind it, so nothing z-fights with it at distance.
    """
    y, z = place
    parts = box((outer[0], outer[1], 0.04), (0.0, y, z + 0.02), WHITE, omit=(FRONT_FACE,))
    hole = ((-inner[0] / 2.0, inner[0] / 2.0), (y - inner[1] / 2.0, y + inner[1] / 2.0))
    face = ((-outer[0] / 2.0, outer[0] / 2.0), (y - outer[1] / 2.0, y + outer[1] / 2.0), z)
    parts += front_around(face, [hole], WHITE)
    return [*parts, sign_quad(inner, (0.0, y, z), SIGN_MARSHAL)]


def distance_board(metres: int, low: bool = False) -> list[PropMesh]:
    """A braking-point board for `metres`: a low, wide white panel on two black feet.

    Shaped after reference photos of real boards (T-92): landscape, about twice as
    wide as tall, a thick frangible box standing just off the ground.
    """
    width, height, depth = BOARD_SIZE_M
    middle = BOARD_FOOT_M + height / 2.0
    sign = DISTANCE_SIGN.format(metres=metres)
    # Step 1: the readable face on the front of the white panel box.
    parts = [sign_quad((width, height), (0.0, middle, -depth / 2.0), sign)]
    parts += box((width, height, depth), (0.0, middle, 0.0), WHITE, omit=(FRONT_FACE,))
    # Step 2: feet from the ground into the panel: two near its ends, or one wide
    # foot in the middle for the low variant (it still stands on the ground).
    foot_w, foot_d = BOARD_FEET_M
    reach = BOARD_FOOT_M + 0.1
    feet = (
        [(0.0, width * 0.76 + foot_w)] if low else [(-width * 0.38, foot_w), (width * 0.38, foot_w)]
    )
    for x, size in feet:
        parts += box((size, reach, foot_d), (x, reach / 2.0, 0.0), BLACK)
    return merged(parts)


def hoarding(length_m: float = 6.0, low: bool = False) -> list[PropMesh]:
    """An advertising hoarding `length_m` long: a sign panel on a steel frame."""
    middle = HOARDING_FOOT_M + HOARDING_HEIGHT_M / 2.0
    # Step 1: the panel face and its painted back.
    parts = [sign_quad((length_m, HOARDING_HEIGHT_M), (0.0, middle, -0.02), SIGN_HOARDING)]
    parts += box((length_m, HOARDING_HEIGHT_M, 0.04), (0.0, middle, 0.0), WHITE, omit=(FRONT_FACE,))
    # Step 2: frame posts at both ends and, for the high variant, every `POST_SPACING_M`
    # between, braced behind.
    count = 2 if low else max(2, round(length_m / POST_SPACING_M) + 1)
    top = HOARDING_FOOT_M + HOARDING_HEIGHT_M
    for x in np.linspace(-length_m / 2.0 + 0.05, length_m / 2.0 - 0.05, count):
        parts += box((0.05, top, 0.05), (x, top / 2.0, 0.05), STEEL)
        if not low:
            parts += box((0.04, 0.04, 0.6), (x, 0.4, 0.35), STEEL)
    return merged(parts)


def cone(low: bool = False) -> list[PropMesh]:
    """A traffic cone: square foot and a tapering body with a white band."""
    sides = 6 if low else 16
    radius, top = 0.17, 0.03
    # Step 1: the foot.
    parts = box((0.38, 0.03, 0.38), (0.0, 0.015, 0.0), ORANGE)
    # Step 2: the body in three slices, the middle one white; each slice tapers on.
    cuts = (0.03, 0.32, 0.46, CONE_HEIGHT_M)
    colours = (ORANGE, WHITE, ORANGE)
    for (lower, upper), colour in zip(pairwise(cuts), colours, strict=True):
        r0 = radius + (top - radius) * (lower - cuts[0]) / (cuts[-1] - cuts[0])
        r1 = radius + (top - radius) * (upper - cuts[0]) / (cuts[-1] - cuts[0])
        parts += prism(circle(r0, sides), Upright(lower, upper, r1 / r0), colour)
    return merged(parts)


def tecpro_run(blocks: int = 8, low: bool = False) -> list[PropMesh]:
    """A straight run of `blocks` Tecpro blocks along x, alternating red and white."""
    length, height, depth = TECPRO_BLOCK_M
    pitch = length + TECPRO_GAP_M
    parts: list[PropMesh] = []
    for index in range(blocks):
        # Step 1: each block's body; the high variant adds a stepped, chamfer-like top.
        x = (index - (blocks - 1) / 2.0) * pitch
        colour = TECPRO_COLOURS[index % len(TECPRO_COLOURS)]
        body = height if low else height - 0.08
        parts += box((length, body, depth), (x, body / 2.0, 0.0), colour)
        if not low:
            parts += box((length - 0.1, 0.08, depth - 0.1), (x, height - 0.04, 0.0), colour)
    return merged(parts)
