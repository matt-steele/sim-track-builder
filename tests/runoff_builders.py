"""Test-only builders for the run-off: a flat square area mesh and a straight road's edges."""

from __future__ import annotations

import numpy as np

from stb_plus.runoff import AreaMesh, TrackEdges, track_edges


def square_area(name: str, surface: str, corner: tuple[float, float], side: float) -> AreaMesh:
    """A flat square area mesh (two triangles) at height 1 with the editor's vertex layout."""
    x, z = corner
    positions = [[x, 1, z], [x + side, 1, z], [x + side, 1, z + side], [x, 1, z + side]]
    vertices = np.zeros((4, 11))
    vertices[:, 0:3] = positions
    vertices[:, 4] = 1.0
    vertices[:, 6:8] = np.asarray(positions)[:, [0, 2]] * 0.1
    vertices[:, 8] = 1.0
    return AreaMesh(name, surface, vertices, np.array([0, 2, 1, 0, 3, 2], dtype=np.uint16))


def straight_edges(length: float = 100.0, half_width: float = 5.0) -> TrackEdges:
    """The edges of a straight road along +z from z = 0, centred on x = 0."""
    rows = np.linspace(0.0, length, 11)
    positions = np.zeros((len(rows), 3, 3))
    positions[:, :, 0] = [-half_width, 0.0, half_width]
    positions[:, :, 2] = rows[:, None]
    return track_edges(positions, rows)
