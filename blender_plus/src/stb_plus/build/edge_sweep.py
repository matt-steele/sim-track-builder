"""Sweeping a cross-section along stations, safely on tight bends, and capping its ends.

A kerb or barrier is a cross-section (points across and up) repeated at each station
and joined into quads. On the inside of a bend tighter than the section is wide, the
far points of neighbouring sections cross over and the strip folds back on itself.
`limit_reach` shortens the sections there so they stop short of where neighbouring
sections meet: the strip narrows instead of turning inside out, and a column at no
outward offset (the one a kerb shares with the road) never moves.
"""

from __future__ import annotations

import numpy as np

from stb_plus.build.road import UP

REACH_SHARE = 0.9
"""Share of the way to where neighbouring sections meet that a section may reach."""
PARALLEL_FLOOR = 1e-12
"""Cross product below which two section directions count as parallel (never meet)."""
WINDING_FLOOR = 1e-12
"""Summed cap normal length below which the cap is flat to nothing and left out."""


def sweep(base: np.ndarray, out: np.ndarray, offsets: np.ndarray) -> np.ndarray:
    """Section points (stations, columns, 3) from per-station offsets.

    `base` (n, 3) is each station's origin, `out` (n, 3) its unit level outward vector
    and `offsets` (n, m, 2) each column's (outward, up) offset in metres.
    """
    across = offsets[:, :, 0:1] * out[:, None, :]
    up = offsets[:, :, 1:2] * UP[None, None, :]
    return np.asarray(base[:, None, :] + across + up)


def limit_reach(base: np.ndarray, out: np.ndarray, offsets: np.ndarray) -> int:
    """Shortens outward offsets (in place) so neighbouring sections never cross.

    Each section runs along a ray from `base` (n, 3) in the level direction `out`
    (n, 3). On the inside of a bend, neighbouring rays meet at the bend's centre; a
    column reaching past `REACH_SHARE` of the way there is pulled back to that point,
    so the strip narrows instead of folding. Returns how many offsets were shortened.
    """
    reach = station_reach(base, out)
    across = offsets[:, :, 0]
    over = across > reach[:, None]
    across[over] = np.broadcast_to(reach[:, None], across.shape)[over]
    return int(over.sum())


def station_reach(base: np.ndarray, out: np.ndarray) -> np.ndarray:
    """How far outward each station's section may reach before it meets a neighbour's.

    `np.inf` where nothing limits it (straights, the outside of bends).
    """
    reach = np.full(len(base), np.inf)
    for i in range(len(base) - 1):
        meet = _meeting(base[i], out[i], base[i + 1], out[i + 1])
        if meet is not None:
            reach[i] = min(reach[i], meet[0] * REACH_SHARE)
            reach[i + 1] = min(reach[i + 1], meet[1] * REACH_SHARE)
    return reach


def _meeting(
    a: np.ndarray, da: np.ndarray, b: np.ndarray, db: np.ndarray
) -> tuple[float, float] | None:
    """Distances along two level rays (in plan) to where they meet, if both are ahead."""
    # Solve a + s da = b + t db in x-z by Cramer's rule.
    det = da[2] * db[0] - da[0] * db[2]
    if abs(det) < PARALLEL_FLOOR:
        return None
    gap = b - a
    s = (gap[2] * db[0] - gap[0] * db[2]) / det
    t = (gap[2] * da[0] - gap[0] * da[2]) / det
    return (float(s), float(t)) if s > 0 and t > 0 else None


def cap(points: np.ndarray, station: int, facing: np.ndarray) -> np.ndarray:
    """Triangles (k, 3) closing the section at `station`, wound to face `facing`.

    Vertex indices are `station * columns + column`, as in `grid_faces`. The section
    is fanned from its first point, which suits the convex sections used here.
    Returns no triangles when the section has no area.
    """
    columns = points.shape[1]
    first = station * columns
    fan = np.array(
        [(first, first + c + 1, first + c) for c in range(1, columns - 1)], dtype=np.int64
    ).reshape(-1, 3)
    # Turn the fan to face `facing` by the sign of its summed normal.
    flat = points.reshape(-1, 3)
    corners = flat[fan]
    normal = np.cross(corners[:, 1] - corners[:, 0], corners[:, 2] - corners[:, 0]).sum(axis=0)
    if float(np.linalg.norm(normal)) < WINDING_FLOOR:
        return np.zeros((0, 3), dtype=np.int64)
    return fan if float(normal @ facing) > 0 else fan[:, ::-1].copy()
