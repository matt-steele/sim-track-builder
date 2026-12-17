"""The outer edge of the editor's ground: where the terrain starts.

The editor draws its ground with the physics meshes themselves (grass, run-off,
sand ...), each a separate mesh. Welded by position, their triangles form one sheet;
its outer boundary is the loop the terrain meets. The loop keeps the physics
vertices' exact coordinates, so the terrain can share them (dev bible: build on the
host's own vertices and keep every seam exact).
"""

from __future__ import annotations

from collections import defaultdict
from collections.abc import Sequence

import numpy as np

WELD_M = 1e-3
"""Vertices of different meshes closer than this are the same vertex, metres."""
TURN_EPS = 1e-9
"""Turn angles closer than this (radians) are ties; the first neighbour found wins."""

Piece = tuple[np.ndarray, np.ndarray]
"""One ground mesh: world positions (n, 3) in the kn5 frame and triangles (m, 3)."""


class BorderError(ValueError):
    """The ground has no closed outer boundary to build terrain against."""


def ground_border(pieces: Sequence[Piece]) -> np.ndarray:
    """The ground's outer boundary loop, (n, 3) kn5 points, anticlockwise seen from above.

    Anticlockwise is in plan (east, north), that is (x, -z). Raises BorderError when
    there are no triangles or the boundary does not close.
    """
    # Step 1: one welded sheet of every piece.
    points, triangles = _welded(pieces)
    # Step 2: edges used by a single triangle are boundary edges.
    neighbours = _boundary_neighbours(triangles)
    if not neighbours:
        raise BorderError("the ground meshes have no boundary")
    # Step 3: walk the outermost boundary from its westernmost vertex.
    loop = _walk_outer(points, neighbours)
    return np.asarray(points[loop])


def _welded(pieces: Sequence[Piece]) -> tuple[np.ndarray, np.ndarray]:
    """All pieces as one vertex list (first of each welded group kept) and its triangles."""
    if not pieces:
        raise BorderError("no ground meshes")
    positions = np.vstack([np.asarray(p, dtype=np.float64) for p, _ in pieces])
    offsets = np.cumsum([0] + [len(p) for p, _ in pieces[:-1]])
    triangles = np.vstack(
        [
            np.asarray(t, dtype=np.int64).reshape(-1, 3) + o
            for (_, t), o in zip(pieces, offsets, strict=True)
        ]
    )
    if len(triangles) == 0:
        raise BorderError("the ground meshes have no triangles")
    keys = np.rint(positions / WELD_M).astype(np.int64)
    _, first, inverse = np.unique(keys, axis=0, return_index=True, return_inverse=True)
    return positions[first], inverse.ravel()[triangles]


def _boundary_neighbours(triangles: np.ndarray) -> dict[int, list[int]]:
    """Each boundary vertex's neighbours along boundary edges (edges of one triangle)."""
    # Degenerate triangles (two corners welded together) add no area and are dropped.
    keep = (
        (triangles[:, 0] != triangles[:, 1])
        & (triangles[:, 1] != triangles[:, 2])
        & (triangles[:, 2] != triangles[:, 0])
    )
    tri = triangles[keep]
    edges = np.sort(np.vstack([tri[:, [0, 1]], tri[:, [1, 2]], tri[:, [2, 0]]]), axis=1)
    unique, counts = np.unique(edges, axis=0, return_counts=True)
    neighbours: dict[int, list[int]] = defaultdict(list)
    for a, b in unique[counts == 1]:
        neighbours[int(a)].append(int(b))
        neighbours[int(b)].append(int(a))
    return dict(neighbours)


def _walk_outer(points: np.ndarray, neighbours: dict[int, list[int]]) -> list[int]:
    """The outer boundary as vertex indices, walked with the ground on the left.

    Starts at the westernmost boundary vertex (lowest x, then highest z), which is
    always on the outer loop, heading south first. At a vertex where several boundary
    edges meet, the sharpest right turn keeps the walk on the outside.
    """
    plan = np.c_[points[:, 0], -points[:, 2]]
    start = min(neighbours, key=lambda v: (plan[v, 0], -plan[v, 1], v))
    # Step 1: leave the start heading as far south (clockwise from north) as possible.
    north = plan[start] + np.array([0.0, 1.0])
    loop, previous, current = [start], start, _rightmost(plan, north, start, neighbours[start])
    # Step 2: follow the rightmost turn until the walk returns to the start.
    limit = sum(len(n) for n in neighbours.values())
    while current != start:
        loop.append(current)
        if len(loop) > limit:
            raise BorderError("the ground's outer boundary does not close")
        candidates = [v for v in neighbours[current] if v != previous] or [previous]
        previous, current = current, _rightmost(plan, plan[previous], current, candidates)
    if len(loop) < 3:
        raise BorderError("the ground's outer boundary is not a loop")
    return loop


def _rightmost(plan: np.ndarray, came_from: np.ndarray, at: int, candidates: list[int]) -> int:
    """Of `candidates`, the vertex reached by the sharpest right turn at `at`."""
    incoming = plan[at] - came_from
    best, best_turn = candidates[0], np.inf
    for vertex in candidates:
        outgoing = plan[vertex] - plan[at]
        cross = incoming[0] * outgoing[1] - incoming[1] * outgoing[0]
        turn = float(np.arctan2(cross, float(incoming @ outgoing)))
        if turn < best_turn - TURN_EPS:
            best, best_turn = vertex, turn
    return best
