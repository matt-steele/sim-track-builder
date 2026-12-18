"""The service road's mesh: cross-sections along its centreline, laid on the built ground.

Each cross-section has `columns` vertices across the road. An inner vertex stands
`lift_m` above the highest ground under a small cross of samples round it, so the
road never sinks into a bump of the ground between its vertices by more than the
ground can rise within half a sample spacing. The two edge vertices stand `lift_m`
above the ground at their own spot (a sample uphill on a cross slope would hold the
edge up in the air), and a skirt runs from each edge `skirt_m` out and `sink_m`
down into the ground, so no edge shows a lip or a gap: the road meets the ground
along a line that follows it, as a real road's shoulder does. Normals come from the laid surface
itself; tangents follow world x, as the atlas maps u along x (as the editor's area
meshes and the run-off copies do). The road is cut into chunks no longer than
`chunk_m`, which share their end cross-sections, so each chunk is one compact chart.
"""

from __future__ import annotations

import numpy as np

from stb_plus.scatter import GroundProbe
from stb_plus.service.route import tangents
from stb_plus.service.settings import ServiceSettings

VERTEX_COLUMNS = 11
"""Columns of a kn5 vertex: position, normal, uv, tangent."""
FOOTPRINT = np.array([[0.0, 0.0], [1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]])
"""Ground samples round each vertex, in units of `footprint_m`."""


def cross_sections(line: np.ndarray, ground: GroundProbe, settings: ServiceSettings) -> np.ndarray:
    """World positions (rows, columns + 2, 3) of the road along plan centreline `line` (rows, 2).

    Columns 1 to `columns` are the road; the first and last are its skirts
    (`skirt_m` out, sunk `sink_m` into the ground). Raises ValueError where no ground
    is under a vertex's samples.
    """
    along = tangents(line, closed=False)
    across = np.stack([along[:, 1], -along[:, 0]], axis=1)
    offsets = column_offsets(settings.width_m, settings)
    return laid(line[:, None, :] + across[:, None, :] * offsets[None, :, None], ground, settings)


def column_offsets(width_m: float, settings: ServiceSettings) -> np.ndarray:
    """Offsets across a road `width_m` wide of its skirt, its `columns` and its other skirt."""
    half = width_m / 2.0
    skirt = half + settings.skirt_m
    return np.concatenate([[-skirt], np.linspace(-half, half, settings.columns), [skirt]])


def laid(plan: np.ndarray, ground: GroundProbe, settings: ServiceSettings) -> np.ndarray:
    """World positions (rows, columns, 3) of a plan grid (rows, columns, 2) laid on `ground`.

    The first and last columns are skirts, the next ones in the road's edges. Raises
    ValueError where no ground is under a vertex's samples.
    """
    # Step 1: the ground under each vertex's cross of samples (its own spot first).
    samples = plan[:, :, None, :] + FOOTPRINT[None, None] * settings.footprint_m
    heights = ground.probe(samples[..., 0].ravel(), samples[..., 1].ravel()).height
    heights = heights.reshape(samples.shape[:3])
    if np.isnan(heights).all(axis=2).any() or np.isnan(heights[:, :, 0]).any():
        raise ValueError("no ground under part of the service road")
    # Step 2: inner vertices clear the highest sample; the road's edges sit on the
    # ground at their own spot, so they never stand proud of a cross slope (the
    # skirt carries them down), and the skirts sink into it.
    top = np.nanmax(heights, axis=2) + settings.lift_m
    top[:, [1, -2]] = heights[:, [1, -2], 0] + settings.lift_m
    top[:, [0, -1]] = heights[:, [0, -1], 0] - settings.sink_m
    return np.concatenate([plan[..., :1], top[..., None], plan[..., 1:]], axis=2)


def grid_triangles(rows: int, columns: int) -> np.ndarray:
    """Triangles (k, 3) of a rows x columns vertex grid (row-major), two per cell."""
    r, c = np.meshgrid(np.arange(rows - 1), np.arange(columns - 1), indexing="ij")
    a = (r * columns + c).ravel()
    b, d = a + 1, a + columns
    return np.concatenate([np.stack([a, b, d + 1], axis=1), np.stack([a, d + 1, d], axis=1)])


def upward(positions: np.ndarray, triangles: np.ndarray) -> np.ndarray:
    """`triangles` (k, 3) over flat `positions` (n, 3), each wound so its normal points up."""
    p = positions[triangles]
    normal_y = np.cross(p[:, 1] - p[:, 0], p[:, 2] - p[:, 0])[:, 1]
    return np.where((normal_y < 0)[:, None], triangles[:, [0, 2, 1]], triangles)


def kn5_vertices(positions: np.ndarray) -> np.ndarray:
    """kn5 vertices (rows * columns, 11) of a cross-section grid (rows, columns, 3).

    Normals are area-weighted from the grid's triangles; UVs are left 0 for the atlas;
    tangents are world x made perpendicular to each normal.
    """
    rows, columns, _ = positions.shape
    flat = positions.reshape(-1, 3)
    triangles = upward(flat, grid_triangles(rows, columns))
    p = flat[triangles]
    face = np.cross(p[:, 1] - p[:, 0], p[:, 2] - p[:, 0])
    normals = np.zeros_like(flat)
    for corner in range(3):
        np.add.at(normals, triangles[:, corner], face)
    normals /= np.maximum(np.linalg.norm(normals, axis=1, keepdims=True), 1e-12)
    tangent = np.array([1.0, 0.0, 0.0]) - normals * normals[:, :1]
    tangent /= np.maximum(np.linalg.norm(tangent, axis=1, keepdims=True), 1e-12)
    vertices = np.zeros((len(flat), VERTEX_COLUMNS))
    vertices[:, 0:3], vertices[:, 3:6], vertices[:, 8:11] = flat, normals, tangent
    return vertices


def chunk_rows(rows: int, step_m: float, chunk_m: float) -> list[range]:
    """Row ranges of chunks at most `chunk_m` long (rows `step_m` apart), sharing end rows."""
    per = max(int(chunk_m // step_m), 1)
    starts = list(range(0, max(rows - 1, 1), per))
    return [range(start, min(start + per, rows - 1) + 1) for start in starts]
