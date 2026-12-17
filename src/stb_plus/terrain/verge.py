"""Worn verges: the bare, dusty shoulder the ground shows beside a service road.

A road laid on grass or scrub with a clean edge reads as a decal. Real access roads
have a worn shoulder: vehicles put a wheel off, dust and grit wash off the asphalt,
and the plants give way to bare dirt for a metre or two (TRACKSIDE.md, section 3).
Here the ground's own mask takes more of its bare layer along each road, from the
road's edge out over `VERGE_WIDTH_M`, its outer line wavering with noise, and the
macro is darker there (grit and tyre dirt off the asphalt), fading out with it. The
pale ground then steps down toward the dark asphalt over a metre or two instead of
meeting it in a hard line.
"""

from __future__ import annotations

from dataclasses import dataclass, field

import numpy as np

from stb_plus.terrain.heights import smoothstep
from stb_plus.terrain.noise import fbm
from stb_plus.terrain.paint import MacroFrame

VERGE_WIDTH_M = 2.2
"""Width of the worn shoulder beyond the road's edge, metres."""
VERGE_JITTER_M = 0.8
"""Farthest the noise pushes the shoulder's outer line out, metres."""
VERGE_WAVELENGTHS_M = (6.0, 2.0)
"""Feature sizes of the noise that breaks up the shoulder's outer line, metres."""
VERGE_WEIGHT = 2.5
"""Weight added to the bare layer at full strength (the other layers sum to about 1)."""
VERGE_SHADE = 0.3
"""Share the macro darkens by on a full-strength shoulder: grit, oil and tyre dirt
washed off the asphalt, which takes the ground down toward the road's tone."""
VERGE_SEED = 2000
"""Seed offset of the shoulder noise, apart from the patches' and the macro's."""
POINT_BLOCK = 2048
"""Texels measured against every road point at once (bounds the memory)."""


@dataclass(frozen=True)
class Verges:
    """Where the ground is worn: plan points along each road's centreline, each with its half width.

    `points` (n, 2) are (x, z) no farther apart than about the shoulder's width;
    `half_widths_m` (n,) is the road's half width at each.
    """

    points: np.ndarray = field(repr=False)
    half_widths_m: np.ndarray = field(repr=False)


def verge_strength(verges: Verges, frame: MacroFrame, side: int, seed: int) -> np.ndarray:
    """(side, side) how worn the ground is over `frame`, 0 to 1, row 0 at v = 0.

    Full at the road's edge, none past the shoulder; only texels near a road point
    are measured.
    """
    out = np.zeros((side, side))
    if not len(verges.points):
        return out
    # Step 1: texels within reach of a road point: the rest stay 0.
    reach = float(verges.half_widths_m.max()) + VERGE_WIDTH_M + VERGE_JITTER_M
    xs, zs = frame.texel_axes(side)
    rows, cols = near_texels(verges.points, frame, side, reach)
    if not len(rows):
        return out
    # Step 2: each one's distance past the edge of the road nearest it.
    texels = np.stack([xs[cols], zs[rows]], axis=1)
    past = np.concatenate(
        [
            edge_distance(block, verges)
            for block in np.array_split(texels, max(1, len(texels) // POINT_BLOCK))
        ]
    )
    # Step 3: the shoulder reaches farther in places (noise -1..1 to 0..1 of the jitter),
    # never into the road.
    noise = fbm(xs, zs, VERGE_WAVELENGTHS_M, seed + VERGE_SEED)[rows, cols]
    beyond = past - VERGE_JITTER_M * 0.5 * (noise + 1.0)
    out[rows, cols] = 1.0 - smoothstep(beyond / VERGE_WIDTH_M)
    return out


def edge_distance(texels: np.ndarray, verges: Verges) -> np.ndarray:
    """(n,) how far past the nearest road edge each of `texels` (n, 2) lies.

    That is the least, over the centreline points, of the distance to the point less
    the road's half width there.
    """
    gap = np.linalg.norm(texels[:, None, :] - verges.points[None, :, :], axis=2)
    return np.asarray((gap - verges.half_widths_m[None, :]).min(axis=1))


def near_texels(
    points: np.ndarray, frame: MacroFrame, side: int, reach_m: float
) -> tuple[np.ndarray, np.ndarray]:
    """(rows, cols) of the texels over `frame` (side x side) within about `reach_m` of `points`.

    That is each of `points` (n, 2)'s own texel and a square of that reach round it.
    """
    size = frame.size_m / side
    radius = int(np.ceil(reach_m / size)) + 1
    uv = frame.uv(points[:, 0], points[:, 1])
    centre = np.clip(np.floor(uv * side).astype(np.int64), -radius - 1, side + radius)
    hit = np.zeros((side, side), dtype=bool)
    offsets = np.arange(-radius, radius + 1)
    for d_row in offsets:
        row = centre[:, 1] + d_row
        for d_col in offsets:
            col = centre[:, 0] + d_col
            inside = (row >= 0) & (row < side) & (col >= 0) & (col < side)
            hit[row[inside], col[inside]] = True
    rows, cols = np.nonzero(hit)
    return rows, cols
