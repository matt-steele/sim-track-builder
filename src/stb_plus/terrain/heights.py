"""Terrain heights: the document's near the track, real open data far out.

Three parts, all measured from the ground's border (where the editor's ground ends):

- Near: the document's heightmap, lifted by one datum so it meets the border's
  real heights on average, plus each border vertex's own leftover difference, which
  fades out over `settle_m` (so the first ring continues the border exactly).
- Far: the ingest artefact's heights, shifted by one offset so they too meet the
  border on average. Without an artefact the far ground is flat at the border's
  median height.
- Between: the near part holds for `hold_m`, then a smoothstep hands over to the far
  part across `blend_m` (docs/DECISIONS.md).

The editor pads its heightmap past the ground it modelled by stretching the last
rows and columns outwards, so its margins are streaks: heights that change along
the edge but not across it. Read as hills, they draw a comb of parallel ridges
round the track. `streak_margins` finds those margins, and as the near part enters
them it gives way (across `EDGE_FADE_M`) to a copy of itself blurred over
`EDGE_BLUR_M`, which keeps the margins' broad rise and fall but not their streaks.
"""

from __future__ import annotations

from dataclasses import dataclass, field

import numpy as np

from stb_plus.terrain.field import GridField

DEFAULT_HOLD_M = 100.0
"""Distance from the border over which the document's heights hold, metres."""
DEFAULT_BLEND_M = 300.0
"""Width of the hand-over from the document's heights to the real ones, metres."""
DEFAULT_SETTLE_M = 60.0
"""Distance over which each border vertex's own difference fades out, metres."""
EDGE_FADE_M = 80.0
"""Distance over which the document's heights give way inside a streaked margin, metres."""
EDGE_BLUR_M = 150.0
"""Half-width of the box blur that takes the streaks out of the margins, metres."""
STREAK_SHARE = 0.25
"""A row (or column) is streaked while its change to the next is under this share of
the grid's median change between neighbouring rows (columns)."""
SMOOTH_VERTICES = 9
"""Border vertices averaged (a running mean round the loop) for the leftover difference."""


@dataclass(frozen=True)
class HeightModel:
    """Where terrain heights come from and how they hand over.

    Attributes:
        near: the document's heights, or None (then the border's heights carry on).
        far: real heights (ingest artefact), or None (flat at the border's median).
        hold_m: distance the near heights hold, metres.
        blend_m: width of the hand-over, metres.
        settle_m: distance the border's leftover differences fade over, metres.

    """

    near: GridField | None = None
    far: GridField | None = None
    hold_m: float = DEFAULT_HOLD_M
    blend_m: float = DEFAULT_BLEND_M
    settle_m: float = DEFAULT_SETTLE_M


def smoothstep(t: np.ndarray) -> np.ndarray:
    """3t^2 - 2t^3 of `t` clamped to [0, 1]: 0 to 1 with flat ends."""
    c = np.clip(np.asarray(t, dtype=np.float64), 0.0, 1.0)
    return np.asarray(c * c * (3.0 - 2.0 * c))


def _sample(source: GridField | None, x: np.ndarray, z: np.ndarray) -> np.ndarray:
    """`source` interpolated at (x, z), or zeros when there is none."""
    if source is None:
        return np.zeros(np.shape(x))
    return source.bilinear(x, z)


def edge_run(steps: np.ndarray) -> int:
    """How many leading entries of `steps` are under `STREAK_SHARE` of their median."""
    if len(steps) == 0:
        return 0
    small = steps < STREAK_SHARE * float(np.median(steps))
    return len(steps) if small.all() else int(np.argmin(small))


def streak_margins(values: np.ndarray) -> tuple[int, int, int, int]:
    """Streaked (south, north, west, east) margins of a height grid, in rows and columns.

    A margin row barely differs from the row inside it however much it varies along
    its length, so it is measured by the largest change from row to row.
    """
    rows = np.abs(np.diff(values, axis=0)).max(axis=1)
    cols = np.abs(np.diff(values, axis=1)).max(axis=0)
    return edge_run(rows), edge_run(rows[::-1]), edge_run(cols), edge_run(cols[::-1])


def outside_trusted(source: GridField, x: np.ndarray, z: np.ndarray) -> np.ndarray:
    """Distance of kn5 points (x, z) outside the part of `source` its margins do not streak.

    Metres; 0 inside it. Points beyond the grid count from the same box.
    """
    rows, cols = source.values.shape
    south, north, west, east = streak_margins(source.values)
    col = (np.asarray(x, dtype=np.float64) - source.origin_m[0]) / source.spacing_m
    row = (-np.asarray(z, dtype=np.float64) - source.origin_m[1]) / source.spacing_m
    out_col = np.maximum(np.maximum(west - col, col - (cols - 1 - east)), 0.0)
    out_row = np.maximum(np.maximum(south - row, row - (rows - 1 - north)), 0.0)
    return np.asarray(np.hypot(out_col, out_row) * source.spacing_m)


def blurred(source: GridField, radius_m: float) -> GridField:
    """`source` box-blurred over a square `radius_m` each way (whole nodes), edges repeated."""
    radius = max(1, round(radius_m / source.spacing_m))
    out = source.values.astype(np.float64)
    kernel = np.full(2 * radius + 1, 1.0 / (2 * radius + 1))
    for axis in (0, 1):
        padded = np.pad(out, [(radius, radius) if k == axis else (0, 0) for k in (0, 1)], "edge")
        out = np.apply_along_axis(np.convolve, axis, padded, kernel, mode="valid")
    return GridField(source.origin_m, source.spacing_m, out)


def near_heights(
    source: GridField | None, x: np.ndarray, z: np.ndarray, keep: np.ndarray
) -> np.ndarray:
    """The document's heights at kn5 points (x, z), their streaked margins blurred.

    `keep` (0..1 per point) holds the raw heights regardless, so the border's
    neighbours still meet it exactly.
    """
    if source is None:
        return np.zeros(np.shape(x))
    raw = source.bilinear(x, z)
    streaked = smoothstep(outside_trusted(source, x, z) / EDGE_FADE_M) * (1.0 - keep)
    if not streaked.any():
        return raw
    smooth = blurred(source, EDGE_BLUR_M).bilinear(x, z)
    return np.asarray(raw * (1.0 - streaked) + smooth * streaked)


def circular_mean(values: np.ndarray, window: int) -> np.ndarray:
    """Running mean of `values` round a closed loop, `window` wide (odd; at most the loop)."""
    n = len(values)
    half = (min(window, n) - 1) // 2  # why: a window wider than the loop would count twice
    padded = np.concatenate([values[n - half :], values, values[:half]]) if half else values
    kernel = np.full(2 * half + 1, 1.0 / (2 * half + 1))
    return np.asarray(np.convolve(padded, kernel, mode="valid"))


@dataclass(frozen=True)
class Seam:
    """The ground's border, where terrain heights start.

    Attributes:
        border: (n, 3) kn5 points in ring order; their heights are kept exactly.
        u: (n,) each point's position along the perimeter, non-decreasing.
        total: the perimeter's length, which closes the loop.

    """

    border: np.ndarray = field(repr=False)
    u: np.ndarray = field(repr=False)
    total: float


@dataclass(frozen=True)
class Spots:
    """Terrain vertices to give heights to.

    Attributes:
        xz: (m, 2) kn5 (x, z) points.
        u: (m,) perimeter position of each point's foot.
        distance_m: (m,) distance outside the border, metres.

    """

    xz: np.ndarray = field(repr=False)
    u: np.ndarray = field(repr=False)
    distance_m: np.ndarray = field(repr=False)


def terrain_heights(model: HeightModel, seam: Seam, spots: Spots) -> np.ndarray:
    """Heights of the terrain vertices `spots` round the ground's border `seam`.

    Each vertex takes the border's leftover difference at its own perimeter position,
    so the ring next to the border follows it vertex for vertex; further out the
    leftovers are smoothed, then fade away.
    """
    bx, by, bz = seam.border[:, 0], seam.border[:, 1], seam.border[:, 2]
    x, z, distance = spots.xz[:, 0], spots.xz[:, 1], spots.distance_m
    # Step 1: near heights meet the border on average (datum) and locally (leftovers).
    difference = by - _sample(model.near, bx, bz)
    datum = float(np.median(difference))
    raw = np.interp(spots.u, seam.u, difference - datum, period=seam.total)
    smooth = np.interp(
        spots.u, seam.u, circular_mean(difference - datum, SMOOTH_VERTICES), period=seam.total
    )
    settled = smoothstep(distance / model.settle_m)
    leftover = (raw * (1.0 - settled) + smooth * settled) * (1.0 - settled)
    near = near_heights(model.near, x, z, 1.0 - settled) + datum + leftover
    # Step 2: far heights shifted to meet the border on average.
    offset = float(np.median(by - _sample(model.far, bx, bz)))
    far = _sample(model.far, x, z) + offset
    # Step 3: hold the near heights, then hand over.
    weight = smoothstep((distance - model.hold_m) / model.blend_m)
    return np.asarray(near * (1.0 - weight) + far * weight)
