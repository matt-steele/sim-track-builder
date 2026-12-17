"""Bays of a concave border: the pockets between the border and its convex hull.

The terrain's rings grow from the border's convex hull. Where the border bends in
(a U-shaped ground, a bay), its points project out of order onto the hull and a
zipper straight from the border would fold triangles over each other. Instead, the
rings start from the border points that lie on the hull, and each pocket between
two of them (the border dipping in, closed by the hull edge) is filled on its own by
ear clipping, using only the border's own vertices.
"""

from __future__ import annotations

import numpy as np

ON_HULL_M = 1e-3
"""A border point closer than this to the hull lies on it, metres."""
AREA_EPS = 1e-9
"""Twice a triangle's area at or below this counts as no ear (flat or turning right)."""


def hull_gap(plan: np.ndarray, hull: np.ndarray) -> np.ndarray:
    """Distance from each plan point to the nearest edge of the anticlockwise `hull`."""
    starts, edges = hull, np.roll(hull, -1, axis=0) - hull
    rel = plan[:, None, :] - starts[None, :, :]
    t = np.clip(np.einsum("pek,ek->pe", rel, edges) / np.sum(edges**2, axis=1), 0.0, 1.0)
    return np.asarray(np.linalg.norm(rel - t[..., None] * edges[None, :, :], axis=2).min(axis=1))


def pocket_triangles(plan: np.ndarray, on_hull: np.ndarray) -> np.ndarray:
    """(m, 3) triangles, anticlockwise, filling every pocket of the border loop `plan`.

    `on_hull` marks the loop's points on the hull; each run of other points, with the
    hull points either side of it, is one pocket. Indices are into `plan`.
    """
    on = [int(i) for i in np.flatnonzero(on_hull)]
    out = []
    for a, b in zip(on, on[1:] + on[:1], strict=True):
        end = b + 1 if b > a else b + 1 + len(plan)
        chain = np.arange(a, end, dtype=np.int64) % len(plan)
        if len(chain) > 2:  # why: two hull points in a row are joined by the rings' zipper
            out.append(chain[ear_clip(plan[chain])])
    return np.vstack(out) if out else np.zeros((0, 3), dtype=np.int64)


def ear_clip(points: np.ndarray) -> np.ndarray:
    """(n - 2, 3) anticlockwise triangles of a simple polygon, by clipping ears.

    If no ear is left (a polygon that touches itself), the rest is fanned.
    """
    order = list(range(len(points)))
    if _area2(points[order]) < 0.0:
        order.reverse()
    out = []
    while len(order) > 3:
        ear = next((k for k in range(len(order)) if _is_ear(points, order, k)), None)
        if ear is None:
            break
        out.append((order[ear - 1], order[ear], order[(ear + 1) % len(order)]))
        order.pop(ear)
    out += [(order[0], order[k], order[k + 1]) for k in range(1, len(order) - 1)]
    return np.array(out, dtype=np.int64).reshape(-1, 3)


def _is_ear(points: np.ndarray, order: list[int], k: int) -> bool:
    """Whether corner `k` of the polygon `order` turns left with no other point inside."""
    a, b, c = order[k - 1], order[k], order[(k + 1) % len(order)]
    pa, pb, pc = points[a], points[b], points[c]
    if _cross(pa, pb, pc) <= AREA_EPS:
        return False
    rest = points[[i for i in order if i not in (a, b, c)]]
    if not len(rest):
        return True
    inside = (
        (_cross_many(pa, pb, rest) >= 0.0)
        & (_cross_many(pb, pc, rest) >= 0.0)
        & (_cross_many(pc, pa, rest) >= 0.0)
    )
    return not bool(inside.any())


def _area2(points: np.ndarray) -> float:
    """Twice the signed area of a polygon (positive anticlockwise)."""
    x, y = points[:, 0], points[:, 1]
    return float(np.sum(x * np.roll(y, -1) - np.roll(x, -1) * y))


def _cross(o: np.ndarray, a: np.ndarray, b: np.ndarray) -> float:
    """Z of (a - o) x (b - o)."""
    return float((a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]))


def _cross_many(o: np.ndarray, a: np.ndarray, points: np.ndarray) -> np.ndarray:
    """Z of (a - o) x (p - o) for each point p."""
    return np.asarray((a[0] - o[0]) * (points[:, 1] - o[1]) - (a[1] - o[1]) * (points[:, 0] - o[0]))
