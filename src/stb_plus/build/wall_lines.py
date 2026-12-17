"""The physics walls as lines in plan, with their top and foot heights, for barriers to stand on.

The editor's WALL meshes are vertical strips: at each station along a wall a top and
a bottom vertex share one x, z. Read back as stations in plan (each with a top and a
bottom height) joined by the segments the mesh's triangles draw between them, a wall
answers "where is the face nearest this point, and how high does it reach there?".
Visual barriers take their face position check, their top and their foot from it, so
they stand exactly where the car collides.
"""

from __future__ import annotations

from dataclasses import dataclass

import numpy as np

from stb_plus.build.physics import PhysicsMesh

WALL_SURFACE = "WALL"
"""Surface key of the editor's wall meshes."""
PLAN_ROUND_M = 1e-3
"""Vertices closer than this in plan count as one station of a wall."""
LENGTH_FLOOR = 1e-12
"""Squared segment length below which a segment is a point."""


@dataclass(frozen=True)
class WallLine:
    """One physics wall: per station a plan point, top and foot; and the segments joining them.

    `segments` (k, 2) holds station index pairs that a triangle of the mesh joins.
    """

    name: str
    plan: np.ndarray
    top: np.ndarray
    bottom: np.ndarray
    segments: np.ndarray


@dataclass(frozen=True)
class Probe:
    """The nearest physics wall face to a point: which wall, how far, how high there."""

    name: str
    distance_m: float
    top: float
    bottom: float


def wall_lines(meshes: list[PhysicsMesh]) -> list[WallLine]:
    """The WALL physics meshes as lines in plan."""
    lines = []
    for mesh in meshes:
        if mesh.surface != WALL_SURFACE or mesh.node.mesh is None:
            continue
        triangles = mesh.node.mesh.indices.reshape(-1, 3).astype(np.int64)
        lines.append(wall_line(mesh.node.name, mesh.world_positions(), triangles))
    return lines


def wall_line(name: str, positions: np.ndarray, triangles: np.ndarray) -> WallLine:
    """One wall from its vertex positions (n, 3) and triangles (k, 3)."""
    # Step 1: group vertices sharing a plan point into stations.
    keys = np.round(positions[:, [0, 2]] / PLAN_ROUND_M).astype(np.int64)
    _, first, group = np.unique(keys, axis=0, return_index=True, return_inverse=True)
    group = group.reshape(-1)
    # Step 2: each station's highest and lowest vertex give its top and its foot.
    top = np.full(len(first), -np.inf)
    bottom = np.full(len(first), np.inf)
    np.maximum.at(top, group, positions[:, 1])
    np.minimum.at(bottom, group, positions[:, 1])
    # Step 3: every triangle edge between two different stations is a segment of face.
    stations = group[triangles]
    pairs = np.concatenate([stations[:, [0, 1]], stations[:, [1, 2]], stations[:, [2, 0]]])
    pairs = np.sort(pairs[pairs[:, 0] != pairs[:, 1]], axis=1)
    segments = np.unique(pairs, axis=0).reshape(-1, 2)
    return WallLine(name, positions[first][:, [0, 2]], top, bottom, segments)


def probe(lines: list[WallLine], x: float, z: float) -> Probe | None:
    """The nearest wall face to (x, z) in plan, with top and foot interpolated there."""
    best: Probe | None = None
    point = np.array([x, z])
    for line in lines:
        if not len(line.segments):
            continue
        # Nearest point on every segment, then the closest segment of this wall.
        a, b = line.plan[line.segments[:, 0]], line.plan[line.segments[:, 1]]
        span = b - a
        length2 = np.maximum(np.sum(span * span, axis=1), LENGTH_FLOOR)
        t = np.clip(np.sum((point - a) * span, axis=1) / length2, 0.0, 1.0)
        distance = np.linalg.norm(a + span * t[:, None] - point, axis=1)
        i = int(np.argmin(distance))
        if best is None or distance[i] < best.distance_m:
            j, k = line.segments[i]
            top = line.top[j] + (line.top[k] - line.top[j]) * t[i]
            bottom = line.bottom[j] + (line.bottom[k] - line.bottom[j]) * t[i]
            best = Probe(line.name, float(distance[i]), float(top), float(bottom))
    return best
