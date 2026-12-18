"""Own-work trackside structures: light pole, start gantry and a grandstand module.

Sizes follow docs/reference/TRACKSIDE.md (sections 5 and 6): overhead structures
clear the track by at least 4.5 m and light panels hang at least 2.5 m up (FIA
Appendix O, article 10). Origins are on the ground; fronts face -z, as the furniture.
"""

from __future__ import annotations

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
from stb_plus.library.props_track import BLACK, CLADDING, CONCRETE, SIGN_HOARDING, STEEL, WHITE

SEATS = "prop_seat_blue"
"""Catalogue material of plastic grandstand seats."""
LAMP = "prop_lamp_red"
"""Catalogue material of the start lights' lenses (unlit)."""
POLE_HEIGHT_M = 14.0
"""Light or camera pole height (10 to 30 m)."""
GANTRY_CLEARANCE_M = 6.0
"""Start gantry: underside of the beam above the track (at least 4.5 m)."""
GANTRY_BEAM_M = 1.2
"""Start gantry: beam depth (top to bottom)."""
LIGHT_COLUMNS = 5
"""Start gantry: columns of start lights."""
ROW_DEPTH_M = 0.8
"""Grandstand: depth of one row of seats."""
ROW_RISE_M = 0.4
"""Grandstand: rise from one row to the next."""
ROOF_CLEARANCE_M = 3.0
"""Grandstand: height of the roof above the top row."""
COLUMN_SPACING_M = 5.0
"""Grandstand: distance between roof columns."""


def light_pole(low: bool = False) -> list[PropMesh]:
    """A tapering steel pole with a lamp head and a camera platform."""
    sides = 6 if low else 12
    parts = prism(circle(0.15, sides), Upright(0.0, POLE_HEIGHT_M, taper=0.6), STEEL)
    parts += box((1.4, 0.4, 0.6), (0.0, POLE_HEIGHT_M + 0.2, -0.2), BLACK)
    if not low:
        parts += box((1.0, 0.08, 1.0), (0.0, POLE_HEIGHT_M * 0.6, 0.0), STEEL)
        parts += box((1.0, 0.6, 0.04), (0.0, POLE_HEIGHT_M * 0.6 + 0.34, 0.48), STEEL)
    return merged(parts)


def start_gantry(span_m: float = 16.0, low: bool = False, drop_m: float = 0.0) -> list[PropMesh]:
    """A start gantry over a track `span_m` wide: two columns, a beam, a lights panel.

    Heights are from the road; the columns reach `drop_m` below it, down to the ground
    of a leg standing lower than the road.
    """
    half = span_m / 2.0 + 0.6
    beam_y = GANTRY_CLEARANCE_M + GANTRY_BEAM_M / 2.0
    top = GANTRY_CLEARANCE_M + GANTRY_BEAM_M
    # Step 1: columns and beam, with a sponsor band on the beam's front.
    parts = []
    for x in (-half, half):
        parts += box((0.6, top + drop_m, 0.6), (x, (top - drop_m) / 2.0, 0.0), STEEL)
    beam_w = 2 * half + 0.6
    if low:
        parts += box((beam_w, GANTRY_BEAM_M, 0.5), (0.0, beam_y, 0.0), WHITE)
    else:
        # The sponsor panels replace the beam's front where they sit: no overlapping faces.
        parts += box((beam_w, GANTRY_BEAM_M, 0.5), (0.0, beam_y, 0.0), WHITE, omit=(FRONT_FACE,))
        face = ((-beam_w / 2.0, beam_w / 2.0), (top - GANTRY_BEAM_M, top), -0.25)
        parts += front_around(
            face, [_panel_hole(x, beam_y, half - 2.0) for x in _panel_xs(half)], WHITE
        )
    parts += box((2.4, 1.0, 0.25), (0.0, GANTRY_CLEARANCE_M - 0.5, -0.1), BLACK)
    if low:
        return merged(parts)
    # Step 2: hoarding panels either side of the lights, and two lenses per light column.
    for x in _panel_xs(half):
        parts += _front_panel(x, beam_y, half - 2.0)
    for column in range(LIGHT_COLUMNS):
        x = (column - (LIGHT_COLUMNS - 1) / 2.0) * 0.42
        for y in (GANTRY_CLEARANCE_M - 0.3, GANTRY_CLEARANCE_M - 0.7):
            parts += box((0.22, 0.22, 0.06), (x, y, -0.26), LAMP)
    return merged(parts)


def grandstand(width_m: float = 20.0, rows: int = 12, low: bool = False) -> list[PropMesh]:
    """A covered grandstand module `width_m` wide with `rows` rows of seats rising backwards."""
    # Step 1: the stepped concrete terraces (the low variant joins rows in threes).
    step = 3 if low else 1
    parts = []
    for row in range(0, rows, step):
        count = min(step, rows - row)
        height = ROW_RISE_M * (row + count)
        z = (row + count / 2.0) * ROW_DEPTH_M
        parts += box((width_m, height, count * ROW_DEPTH_M), (0.0, height / 2.0, z), CONCRETE)
        if not low:
            parts += box((width_m - 0.4, 0.42, 0.42), (0.0, height + 0.21, z + 0.1), SEATS)
    # Step 2: front wall, back wall, and a roof on columns along the back.
    depth = rows * ROW_DEPTH_M
    top = ROW_RISE_M * rows
    roof_y = top + ROOF_CLEARANCE_M
    parts += box((width_m, 1.1, 0.15), (0.0, 0.55, -0.08), WHITE)
    parts += box((width_m, roof_y, 0.2), (0.0, roof_y / 2.0, depth + 0.1), CONCRETE)
    parts += box(
        (width_m + 1.0, 0.2, depth + 1.5), (0.0, roof_y + 0.1, depth / 2.0 - 0.6), CLADDING
    )
    if not low:
        count = max(2, round(width_m / COLUMN_SPACING_M) + 1)
        for x in np.linspace(-width_m / 2.0 + 0.2, width_m / 2.0 - 0.2, count):
            parts += box((0.3, roof_y, 0.3), (x, roof_y / 2.0, depth - 0.3), STEEL)
    return merged(parts)


def _front_panel(x: float, y: float, length: float) -> list[PropMesh]:
    """A sponsor panel on the gantry beam's front, centred at `x`, `y`, `length` wide."""
    return [sign_quad((length, 0.9), (x, y, -0.25), SIGN_HOARDING)]


def _panel_xs(half: float) -> tuple[float, float]:
    """Centres (x) of the two sponsor panels either side of the lights."""
    return (-half / 2.0 - 1.0, half / 2.0 + 1.0)


def _panel_hole(
    x: float, y: float, length: float
) -> tuple[tuple[float, float], tuple[float, float]]:
    """The beam-front hole a sponsor panel at `x`, `y`, `length` wide fills (x and y ranges)."""
    return ((x - length / 2.0, x + length / 2.0), (y - 0.45, y + 0.45))
