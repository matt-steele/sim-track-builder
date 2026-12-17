"""The polished road as kn5 mesh nodes: positions, normals, UVs and tangents per vertex.

A kn5 v6 static vertex is position, normal, uv and tangent (11 floats). The road
comes straight from the conformed grid, which is already in the kn5 frame, so no
Blender round trip is involved. UVs follow the editor's own road mapping, so the
editor's road material (and its macro texture) can draw the new geometry unchanged.
"""

from __future__ import annotations

import numpy as np

from stb_plus.build.road import RoadGrid, chunk_rows, grid_faces
from stb_plus.core import NODE_DUMMY, NODE_MESH, Mesh, Node

MACRO_SPAN_M = 1024.0
"""Metres of road one texture repeat spans, along and across. Measured on the Cholla
r2 export: the editor's road UVs are v = s / 1024 and u = (2 m + across) / 1024."""
MACRO_U_OFFSET_M = 2.0
"""Across-road offset of the editor's road UVs, metres (see `MACRO_SPAN_M`)."""
ROAD_GROUP = "polish_road"
"""Name of the dummy holding the road chunks. No leading digits: graphics only."""
CHUNK_NAME_FORMAT = "polish_road_{:03d}"
"""Name of each road chunk mesh (visual only by the AC naming rules)."""
NORMAL_FLOOR = 1e-12
"""Length below which a summed normal or tangent is treated as zero."""


def chunk_node_name(index: int) -> str:
    """The kn5 node name of road chunk `index`."""
    return CHUNK_NAME_FORMAT.format(index)


def road_group(grid: RoadGrid, material_id: int) -> Node:
    """A dummy node holding one mesh node per road chunk, in the kn5 frame.

    `grid` must be conformed already; `material_id` indexes the target kn5's
    material list (the editor's road material).
    """
    # Step 1: continuous distance along the road, so UVs never jump inside a chunk.
    _, columns = grid.shape
    children = []
    for index, rows in enumerate(chunk_rows(grid.s, grid.closed)):
        positions = grid.positions[rows]
        uvs = road_uvs(positions, continuous_s(grid, rows))
        # Step 2: one mesh per chunk, split into triangles and given full vertices.
        quads = grid_faces(len(rows), columns, wrap=False)
        triangles = quads_to_triangles(quads)
        vertices = mesh_vertices(positions.reshape(-1, 3), uvs.reshape(-1, 2), triangles)
        mesh = Mesh(
            cast_shadows=False,
            visible=True,
            transparent=False,
            vertices=vertices,
            indices=triangles.reshape(-1).astype(np.uint16),
            material_id=material_id,
            layer=0,
            lod_in=0.0,
            lod_out=0.0,
            sphere=bounding_sphere(vertices[:, 0:3]),
            renderable=True,
        )
        children.append(Node(NODE_MESH, chunk_node_name(index), True, mesh=mesh))
    return Node(NODE_DUMMY, ROAD_GROUP, True, matrix=np.identity(4), children=tuple(children))


def continuous_s(grid: RoadGrid, rows: np.ndarray) -> np.ndarray:
    """Distance along the road of each of `rows`, never stepping back on a closed lap.

    The last chunk of a closed lap ends on row 0, whose `s` is 0; it gets the lap's
    full length instead (last row's `s` plus the gap back to row 0 on the centre column).
    """
    s = np.asarray(grid.s[rows], dtype=np.float64)
    if len(rows) > 1 and s[-1] < s[-2]:
        centre = grid.shape[1] // 2
        gap = np.linalg.norm(grid.positions[rows[-1], centre] - grid.positions[rows[-2], centre])
        s[-1] = s[-2] + gap
    return s


def road_uvs(positions: np.ndarray, s: np.ndarray) -> np.ndarray:
    """UVs (rows, columns, 2) in the editor's mapping: across and along over 1024 m."""
    across = np.linalg.norm(positions - positions[:, :1, :], axis=2)
    along = np.broadcast_to(s[:, None], across.shape)
    return np.asarray(np.stack([across + MACRO_U_OFFSET_M, along], axis=2) / MACRO_SPAN_M)


def quads_to_triangles(quads: np.ndarray) -> np.ndarray:
    """Triangles (2n, 3) from quads (n, 4), keeping their winding."""
    first = quads[:, [0, 1, 2]]
    second = quads[:, [0, 2, 3]]
    return np.asarray(np.stack([first, second], axis=1).reshape(-1, 3))


def mesh_vertices(positions: np.ndarray, uvs: np.ndarray, triangles: np.ndarray) -> np.ndarray:
    """Full kn5 vertices (n, 11) as float32: position, normal, uv, tangent."""
    normals = vertex_normals(positions, triangles)
    tangents = vertex_tangents(positions, uvs, normals, triangles)
    return np.concatenate([positions, normals, uvs, tangents], axis=1).astype(np.float32)


def vertex_normals(positions: np.ndarray, triangles: np.ndarray) -> np.ndarray:
    """Unit normals (n, 3): each vertex sums its triangles' area-weighted normals."""
    corners = positions[triangles]
    face = np.cross(corners[:, 1] - corners[:, 0], corners[:, 2] - corners[:, 0])
    summed = np.zeros_like(positions, dtype=np.float64)
    for corner in range(3):
        np.add.at(summed, triangles[:, corner], face)
    return _unit(summed)


def vertex_tangents(
    positions: np.ndarray, uvs: np.ndarray, normals: np.ndarray, triangles: np.ndarray
) -> np.ndarray:
    """Unit tangents (n, 3) along increasing u, made perpendicular to each normal.

    Per triangle, the tangent solves dP = T du + B dv over two edges (the usual
    UV-derived tangent); vertices sum their triangles' tangents.
    """
    # Step 1: edge vectors and their UV steps for every triangle.
    p, t = positions[triangles], uvs[triangles]
    e1, e2 = p[:, 1] - p[:, 0], p[:, 2] - p[:, 0]
    d1, d2 = t[:, 1] - t[:, 0], t[:, 2] - t[:, 0]
    det = d1[:, 0] * d2[:, 1] - d2[:, 0] * d1[:, 1]
    # Step 2: the tangent of each triangle; UV-degenerate triangles add nothing.
    safe = np.where(np.abs(det) > NORMAL_FLOOR, det, np.inf)
    face = (e1 * d2[:, 1:2] - e2 * d1[:, 1:2]) / safe[:, None]
    summed = np.zeros_like(positions, dtype=np.float64)
    for corner in range(3):
        np.add.at(summed, triangles[:, corner], face)
    # Step 3: remove the normal's share (Gram-Schmidt), then normalise.
    summed -= normals * np.sum(summed * normals, axis=1, keepdims=True)
    return _unit(summed)


def bounding_sphere(points: np.ndarray) -> tuple[float, float, float, float]:
    """A sphere (centre x, y, z, radius) around `points`: the box centre and farthest point."""
    if not len(points):
        return (0.0, 0.0, 0.0, 0.0)
    centre = (points.min(axis=0) + points.max(axis=0)) / 2.0
    radius = float(np.linalg.norm(points - centre, axis=1).max())
    return (float(centre[0]), float(centre[1]), float(centre[2]), radius)


def _unit(vectors: np.ndarray) -> np.ndarray:
    """`vectors` scaled to unit length; zero vectors stay zero."""
    length = np.linalg.norm(vectors, axis=1, keepdims=True)
    return np.asarray(vectors / np.where(length > NORMAL_FLOOR, length, 1.0))
