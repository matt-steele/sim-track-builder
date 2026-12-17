"""Rings of terrain round the ground's border, from fine at the border to coarse far out.

Each ring is the border's convex hull grown by a distance (straight edges moved out,
round arcs at the corners), so rings never cross themselves or each other. Every
vertex carries a position `u` along the hull's perimeter (its foot on the hull), and
neighbouring rings are joined by merging their vertices in `u` order (a zipper), so
no triangle overlaps another and a corner becomes a fan. The innermost loop is the
border itself, vertex for vertex.
"""

from __future__ import annotations

from dataclasses import dataclass, field

import numpy as np

ARC_STEP_RAD = np.radians(15.0)
"""Largest turn between two vertices of a ring's corner arc."""
U_EPS = 1e-9
"""Share of the perimeter that orders a corner arc's vertices after its corner."""


@dataclass(frozen=True)
class Ring:
    """One closed loop of plan points, anticlockwise, sorted by perimeter position.

    Attributes:
        plan: (n, 2) plan (east, north) points.
        u: (n,) perimeter position of each point's foot on the hull, non-decreasing.
        distance_m: how far the ring lies outside the hull (0 for the border).
        start: for the border, the index of the loop vertex the ring starts at.

    """

    plan: np.ndarray = field(repr=False)
    u: np.ndarray = field(repr=False)
    distance_m: float
    start: int = 0


def convex_hull(plan: np.ndarray) -> np.ndarray:
    """The anticlockwise convex hull of plan points (monotone chain), collinear points out."""
    points = sorted(map(tuple, np.asarray(plan, dtype=np.float64)))
    if len(points) < 3:
        raise ValueError("a hull needs at least three points")

    def half(sequence: list[tuple[float, float]]) -> list[tuple[float, float]]:
        """One side of the hull: drop points that do not turn left."""
        out: list[tuple[float, float]] = []
        for p in sequence:
            while len(out) >= 2 and _cross(out[-2], out[-1], p) <= 0.0:
                out.pop()
            out.append(p)
        return out

    lower, upper = half(points), half(points[::-1])
    hull = np.array(lower[:-1] + upper[:-1])
    if len(hull) < 3:
        raise ValueError("the points are collinear")
    return hull


def _cross(o: tuple[float, float], a: tuple[float, float], b: tuple[float, float]) -> float:
    """Z of (a - o) x (b - o): positive when o, a, b turn left."""
    return (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])


def perimeter(hull: np.ndarray) -> np.ndarray:
    """Perimeter position of each hull vertex, plus the full length as a last entry."""
    lengths = np.linalg.norm(np.roll(hull, -1, axis=0) - hull, axis=1)
    return np.concatenate([[0.0], np.cumsum(lengths)])


def border_ring(plan: np.ndarray, hull: np.ndarray) -> Ring:
    """The border loop as a ring: each point's `u` is its nearest foot on the hull.

    The loop is turned to start at its smallest `u`; `u` is then forced non-decreasing,
    which only changes points of a concave stretch (they project out of order).
    """
    ends = perimeter(hull)
    starts, edges = hull, np.roll(hull, -1, axis=0) - hull
    lengths = np.diff(ends)
    # Step 1: foot on every hull edge; keep the nearest.
    rel = plan[:, None, :] - starts[None, :, :]
    t = np.clip(np.einsum("pek,ek->pe", rel, edges) / lengths**2, 0.0, 1.0)
    gap = np.linalg.norm(rel - t[..., None] * edges[None, :, :], axis=2)
    edge = np.argmin(gap, axis=1)
    u = ends[edge] + t[np.arange(len(plan)), edge] * lengths[edge]
    u = np.where(u >= ends[-1], u - ends[-1], u)
    # Step 2: start at the smallest u and keep the order monotone.
    first = int(np.argmin(u))
    plan, u = np.roll(plan, -first, axis=0), np.roll(u, -first)
    return Ring(plan, np.maximum.accumulate(u), 0.0, first)


def grown_ring(hull: np.ndarray, distance_m: float, spacing_m: float) -> Ring:
    """The hull grown by `distance_m`, with vertices about `spacing_m` apart."""
    ends = perimeter(hull)
    nxt = np.roll(hull, -1, axis=0)
    direction = (nxt - hull) / np.diff(ends)[:, None]
    normal = np.c_[direction[:, 1], -direction[:, 0]]  # outward for an anticlockwise hull
    points, u = [], []
    for i in range(len(hull)):
        # The corner arc, both ends included, from the previous edge's normal to this one's.
        before = np.arctan2(normal[i - 1][1], normal[i - 1][0])
        turn = (np.arctan2(normal[i][1], normal[i][0]) - before) % (2.0 * np.pi)
        most = max(1, int(np.ceil(turn / ARC_STEP_RAD)))
        steps = int(np.clip(np.ceil(turn * distance_m / spacing_m), 1, most))
        for k in range(steps + 1):
            angle = before + turn * k / steps
            points.append(hull[i] + distance_m * np.array([np.cos(angle), np.sin(angle)]))
            u.append(ends[i] + U_EPS * ends[-1] * k / steps)
        # The straight edge moved out, without its ends (the corner arcs hold them).
        count = max(1, round((ends[i + 1] - ends[i]) / spacing_m))
        for k in range(1, count):
            points.append(hull[i] + normal[i] * distance_m + (nxt[i] - hull[i]) * k / count)
            u.append(ends[i] + (ends[i + 1] - ends[i]) * k / count)
    return Ring(np.array(points), np.array(u), distance_m)


def zipper(inner: Ring, outer: Ring, total: float) -> np.ndarray:
    """Triangles joining two rings, as index pairs (ring, vertex): (m, 3, 2).

    Ring 0 is `inner` and 1 is `outer`; `total` is the hull's perimeter, which closes
    the loop. Each step advances the ring whose next vertex comes first in `u`.
    """
    ui = np.append(inner.u, inner.u[0] + total)
    uo = np.append(outer.u, outer.u[0] + total)
    # why: both rings start at their smallest u; whichever starts later is joined
    # from the other's start, so the first triangles may fan from one vertex.
    i = j = 0
    n, m = len(inner.u), len(outer.u)
    triangles = []
    while i < n or j < m:
        if j >= m or (i < n and ui[i + 1] <= uo[j + 1]):
            triangles.append(((0, i % n), (1, j % m), (0, (i + 1) % n)))
            i += 1
        else:
            triangles.append(((0, i % n), (1, j % m), (1, (j + 1) % m)))
            j += 1
    return np.array(triangles, dtype=np.int64)
