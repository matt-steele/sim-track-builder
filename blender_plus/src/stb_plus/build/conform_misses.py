"""Why the road missed the physics, and where: the conform report's miss stretches.

A grid vertex misses when no physics surface lies within `LEVEL_REACH_M` of its
design height (T-69). That has two causes worth telling apart (T-78): nothing is
under the vertex at all (the road runs off the physics in plan), or a surface is
under it but further than the reach in height (the design heights drift from the
physics). Misses are grouped into stretches of consecutive rows with one cause, and
each stretch says where it is along the lap, which side, and how far off it is.
"""

from __future__ import annotations

from dataclasses import dataclass
from typing import Any

import numpy as np

from stb_plus.core import LayeredSurface, SurfaceIndex

NO_SURFACE = "no_surface"
"""Cause: nothing at all lies under the vertex."""
LEVEL_REACH = "level_reach"
"""Cause: a surface lies under the vertex, but further than the level reach in height."""
MAX_STRETCHES = 20
"""Most stretches the report lists; the counts always cover every miss."""
REPORT_DECIMALS = 2
"""Decimals kept for distances and coordinates in the report (centimetres)."""


@dataclass(frozen=True)
class MissStretch:
    """Consecutive grid rows whose missed vertices share one cause.

    Attributes:
        reason: `NO_SURFACE` or `LEVEL_REACH`.
        s_from_m: distance along the centreline of the first row (metres).
        s_to_m: distance of the last row (metres).
        vertices: missed vertices in the stretch.
        side: "right edge", "left edge", "both edges" or "across the road", from the
            missed columns.
        gap_m: the largest height gap to the nearest surface (None for `NO_SURFACE`).
        at: (x, y, z) of the worst vertex, kn5 frame, design height (metres).

    """

    reason: str
    s_from_m: float
    s_to_m: float
    vertices: int
    side: str
    gap_m: float | None
    at: tuple[float, float, float]


def nearest_gaps(surface: SurfaceIndex | LayeredSurface, points: np.ndarray) -> np.ndarray:
    """Height gap from each point (n, 3) to the surface under it nearest its height.

    No level reach applies here, so a gap above `LEVEL_REACH_M` shows a drifted
    design height. NaN where nothing at all is under the point.
    """
    found = surface.hits(points[:, 0], points[:, 2], points[:, 1]).position
    return np.asarray(np.abs(found[:, 1] - points[:, 1]))


def miss_stretches(
    positions: np.ndarray, s: np.ndarray, missed: np.ndarray, gaps: np.ndarray
) -> tuple[MissStretch, ...]:
    """The misses grouped by cause into runs of consecutive rows, first `MAX_STRETCHES`.

    Args:
        positions: the grid's design positions (rows, columns, 3).
        s: each row's distance along the centreline (rows,).
        missed: (rows, columns) True where the vertex missed.
        gaps: (rows, columns) the nearest gap from `nearest_gaps` (NaN: no surface).

    Returns:
        The stretches in order along the lap, no-surface before level-reach on a tie.

    """
    stretches = []
    for reason, mask in _by_reason(missed, gaps).items():
        # Step 1: runs of consecutive rows holding a miss of this cause.
        rows = np.flatnonzero(mask.any(axis=1))
        for run in np.split(rows, np.flatnonzero(np.diff(rows) > 1) + 1) if rows.size else []:
            stretches.append(_stretch(reason, run, mask, (positions, s, gaps)))
    # Step 2: in lap order, so the report reads along the track.
    stretches.sort(key=lambda item: (item.s_from_m, item.reason != NO_SURFACE))
    return tuple(stretches[:MAX_STRETCHES])


def _by_reason(missed: np.ndarray, gaps: np.ndarray) -> dict[str, np.ndarray]:
    """The missed vertices split by cause, each a (rows, columns) mask."""
    nothing = np.isnan(gaps)
    return {NO_SURFACE: missed & nothing, LEVEL_REACH: missed & ~nothing}


def _stretch(
    reason: str, run: np.ndarray, mask: np.ndarray, grid: tuple[np.ndarray, ...]
) -> MissStretch:
    """One stretch over rows `run`; `grid` is (positions, s, gaps) of the whole road."""
    positions, s, gaps = grid
    # Step 1: the missed vertices of the run, as (row, column) pairs.
    rows, columns = np.nonzero(mask[run])
    rows = run[rows]
    # Step 2: the worst vertex: the largest gap, or the middle miss when nothing is under.
    pick = int(np.argmax(gaps[rows, columns])) if reason == LEVEL_REACH else len(rows) // 2
    worst = positions[rows[pick], columns[pick]]
    gap = round(float(gaps[rows[pick], columns[pick]]), REPORT_DECIMALS)
    return MissStretch(
        reason=reason,
        s_from_m=round(float(s[run[0]]), REPORT_DECIMALS),
        s_to_m=round(float(s[run[-1]]), REPORT_DECIMALS),
        vertices=len(rows),
        side=_side(columns, mask.shape[1]),
        gap_m=gap if reason == LEVEL_REACH else None,
        at=(
            round(float(worst[0]), REPORT_DECIMALS),
            round(float(worst[1]), REPORT_DECIMALS),
            round(float(worst[2]), REPORT_DECIMALS),
        ),
    )


def _side(columns: np.ndarray, width: int) -> str:
    """Which side the missed `columns` are on; column 0 is the right edge (u = -1)."""
    if set(columns.tolist()) == {0, width - 1}:
        return "both edges"
    middle = (width - 1) / 2.0
    if columns.max() < middle:
        return "right edge"
    if columns.min() > middle:
        return "left edge"
    return "across the road"


def describe(stretch: MissStretch, reach_m: float) -> str:
    """One sentence for a stretch, for the build report's problems."""
    where = f"s {stretch.s_from_m:.2f} to {stretch.s_to_m:.2f} m, {stretch.side}"
    x, y, z = stretch.at
    point = f"({x:.2f}, {y:.2f}, {z:.2f})"
    if stretch.reason == NO_SURFACE:
        return (
            f"road misses the physics at {where}: {stretch.vertices} vertices have no "
            f"surface under them (e.g. at {point}); the road runs off the physics in plan"
        )
    return (
        f"road misses the physics at {where}: {stretch.vertices} vertices are more than "
        f"{reach_m:g} m from any surface in height, worst {stretch.gap_m:.2f} m at "
        f"{point}; the design height drifts from the physics"
    )


def stretch_dict(stretch: MissStretch) -> dict[str, Any]:
    """A stretch as JSON-ready camelCase fields, for the export report."""
    return {
        "reason": stretch.reason,
        "sFromM": stretch.s_from_m,
        "sToM": stretch.s_to_m,
        "vertices": stretch.vertices,
        "side": stretch.side,
        "gapM": stretch.gap_m,
        "at": list(stretch.at),
    }
