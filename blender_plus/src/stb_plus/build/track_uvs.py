"""Track-space UVs on the road: metres along the lap and metres across the road (STBG-FR-5).

The kn5 road UVs (`road_atlas`) are shaped for the AO bake and the tiling asphalt, so
they cannot say where on the road a texel is. The Godot target needs that to read the
road surface, rubber and wear in track space (STBG-18, STBG-19). This second UV set
is the road's own coordinate system, in metres and unscaled:

- U is the distance along the lap, continuous across chunk seams and over the finish
  line (the last chunk of a closed lap ends at the lap's full length, not at 0);
- V is the distance across the road from the centreline, positive to the left, so the
  edges sit at minus the right and plus the left half width.
"""

from __future__ import annotations

import numpy as np

from stb_plus.build.kn5_road import continuous_s
from stb_plus.build.road import RoadGrid, chunk_rows

TRACK_SPACE_UV = "track_space"
"""Name of the UV layer holding the track-space coordinates."""


def across_metres(grid: RoadGrid) -> np.ndarray:
    """Signed distance (rows, columns) of each vertex from its row's centre column.

    Negative towards the right edge, positive towards the left, measured along the
    conformed surface as the editor measures its own across coordinate.
    """
    # Step 1: the centre vertex of each row, and every vertex's distance from it.
    _, columns = grid.shape
    centre = columns // 2
    distance = np.linalg.norm(grid.positions - grid.positions[:, centre : centre + 1, :], axis=2)
    # Step 2: columns before the centre lie to the right.
    sign = np.sign(np.arange(columns) - centre)
    return np.asarray(distance * sign[None, :])


def track_space_uvs(grid: RoadGrid, rows: np.ndarray) -> np.ndarray:
    """Track-space UVs (len(rows) * columns, 2) for the chunk made of `rows`, in vertex order."""
    # Step 1: distance along the lap per row, and across per vertex.
    along = continuous_s(grid, rows)
    across = across_metres(grid)[rows]
    # Step 2: pair them per vertex, rows outermost as the chunk's vertices run.
    spread = np.broadcast_to(along[:, None], across.shape)
    return np.asarray(np.stack([spread, across], axis=2).reshape(-1, 2))


def chunk_track_uvs(grid: RoadGrid) -> tuple[np.ndarray, ...]:
    """The track-space UVs of every road chunk, in the order `chunk_rows` cuts them."""
    return tuple(track_space_uvs(grid, rows) for rows in chunk_rows(grid.s, grid.closed))
