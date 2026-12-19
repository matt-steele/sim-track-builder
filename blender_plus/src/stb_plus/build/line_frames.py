"""Racing line frames on the finished road: position, forward and up (STBG-FR-6).

The Godot target drives, scores and draws rubber along the racing line, so it needs
the line as frames lying on the road the cars will actually meet: the conformed road
surface, not the editor's design heights. Each sample keeps its place along the line;
its position is put on the road surface under it, its up is that surface's normal and
its forward is the line's own direction flattened into the road's plane.

Where data is missing the build never fails (hard rule on universality): a document
without a racing line uses the centreline, and a sample off the road keeps the line's
own position with a level frame; both are reported in `LineFrames`.
"""

from __future__ import annotations

from dataclasses import dataclass

import numpy as np

from stb_plus.build.kn5_road import quads_to_triangles
from stb_plus.build.road import UP, RoadGrid, grid_faces
from stb_plus.core.surface_index import SurfaceIndex, triangles_of

SOURCE_LINE = "racing line"
"""Frames taken from the document's racing line."""
SOURCE_CENTRELINE = "centreline"
"""Frames taken from the road's centre column, for a document with no racing line."""
MIN_LENGTH = 1e-9
"""Shortest vector taken as a direction."""


@dataclass(frozen=True)
class LineFrames:
    """Frames along a line, in the kn5 frame.

    Attributes:
        s: (n,) distance of each sample along the line, metres, from the first sample.
        position: (n, 3) on the road surface where the road is under the line.
        forward: (n, 3) unit direction of travel, in the road's plane.
        up: (n, 3) unit road normal.
        on_road: (n,) False for samples with no road under them (level frame kept).
        source: `SOURCE_LINE` or `SOURCE_CENTRELINE`.
        closed: True when the line returns to its first sample.

    """

    s: np.ndarray
    position: np.ndarray
    forward: np.ndarray
    up: np.ndarray
    on_road: np.ndarray
    source: str
    closed: bool

    @property
    def missed(self) -> int:
        """How many samples have no road under them."""
        return int(np.count_nonzero(~self.on_road))


def road_surface(grid: RoadGrid) -> SurfaceIndex:
    """A height index over the conformed road grid's triangles."""
    rows, columns = grid.shape
    triangles = quads_to_triangles(grid_faces(rows, columns, wrap=grid.closed))
    return SurfaceIndex(triangles_of(grid.positions.reshape(-1, 3), triangles))


def _unit(vectors: np.ndarray, fallback: np.ndarray) -> np.ndarray:
    """`vectors` scaled to unit length; rows with no length become `fallback`."""
    length = np.linalg.norm(vectors, axis=1, keepdims=True)
    return np.asarray(
        np.where(length > MIN_LENGTH, vectors / np.maximum(length, MIN_LENGTH), fallback)
    )


def line_directions(points: np.ndarray, closed: bool) -> np.ndarray:
    """Unit direction of travel (n, 3) at each point: the central difference of its neighbours.

    Ends of an open line use the one neighbour they have; a closed line wraps. Points
    that coincide with their neighbours take the previous direction (the first real one
    for leading points).
    """
    # Step 1: the difference between the next and previous point.
    if closed:
        step = np.roll(points, -1, axis=0) - np.roll(points, 1, axis=0)
    else:
        step = np.gradient(points, axis=0)
    # Step 2: unit length; a zero step repeats the one before it.
    units = _unit(step, np.zeros(3))
    moving = np.flatnonzero(np.any(units, axis=1))
    if not len(moving):
        return np.asarray(units)
    # why: leading zero steps take the first real direction, later ones the previous.
    units[: moving[0]] = units[moving[0]]
    for index in range(moving[0] + 1, len(units)):
        if not np.any(units[index]):
            units[index] = units[index - 1]
    return np.asarray(units)


def frames_on_road(
    points: np.ndarray, closed: bool, surface: SurfaceIndex, source: str
) -> LineFrames:
    """Frames for the line through `points` (n, 3), laid on `surface`."""
    # Step 1: distance along the line and its direction.
    steps = np.linalg.norm(np.diff(points, axis=0), axis=1)
    s = np.r_[0.0, np.cumsum(steps)]
    direction = line_directions(points, closed)
    # Step 2: the road under each point, nearest the line's own height (bridges).
    hits = surface.hits(points[:, 0], points[:, 2], points[:, 1])
    found = hits.found
    position = np.where(found[:, None], hits.position, points)
    up = np.where(found[:, None], hits.normal, UP)
    # Step 3: forward flattened into the road plane.
    flat = direction - up * np.sum(direction * up, axis=1, keepdims=True)
    forward = _unit(flat, direction)
    return LineFrames(s, position, forward, up, found, source, closed)


def racing_line_frames(line: np.ndarray | None, closed: bool, grid: RoadGrid) -> LineFrames:
    """Frames of the racing line `line` (n, 3, kn5 frame; None or under 2 points: no line).

    With no usable line the road's centre column stands in, so the target still gets
    a line to drive; `LineFrames.source` says which was used.
    """
    surface = road_surface(grid)
    if line is not None and len(line) >= 2:
        return frames_on_road(np.asarray(line, dtype=np.float64), closed, surface, SOURCE_LINE)
    centre = grid.positions[:, grid.shape[1] // 2, :]
    return frames_on_road(centre, grid.closed, surface, SOURCE_CENTRELINE)
