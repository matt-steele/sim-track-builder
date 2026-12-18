"""One generated edge mesh (a kerb or a barrier part) and how a swept grid becomes one.

Edge meshes are kept in the kn5 frame, like the conformed road grid, so the kn5 export
writes them directly and the build plan turns them to Blender space. Each names the
editor material it draws with and the document element it came from, so a later
rebuild or hand edit can key on the element id (NFR-17).
"""

from __future__ import annotations

from dataclasses import dataclass, field

import numpy as np

from stb_plus.build.kn5_road import quads_to_triangles
from stb_plus.build.road import chunk_rows, grid_faces
from stb_plus.core import MAX_MESH_VERTICES

EDGE_CHUNK_M = 200.0
"""Longest stretch one edge mesh covers, as for road chunks (FR-21)."""
NAME_FORMAT = "polish_{kind}_{element}_{part}{index}"
"""Mesh name: no leading digits, so AC treats it as graphics only."""


@dataclass(frozen=True)
class EdgeMesh:
    """A generated mesh: kn5-frame positions (n, 3), UVs (n, 2) and triangles (k, 3)."""

    name: str
    element: str
    material: str
    positions: np.ndarray = field(repr=False)
    uvs: np.ndarray = field(repr=False)
    triangles: np.ndarray = field(repr=False)


@dataclass(frozen=True)
class MeshName:
    """The parts of an edge mesh's name: element kind and id, and the part's label."""

    kind: str
    element: str
    part: str = ""

    def format(self, index: int) -> str:
        """The mesh name of chunk `index` of this part."""
        part = f"{self.part}_" if self.part else ""
        return NAME_FORMAT.format(kind=self.kind, element=self.element, part=part, index=index)


def grid_triangles(rows: int, columns: int, flip: bool) -> np.ndarray:
    """Triangles (k, 3) joining a (rows, columns) grid, reversed when `flip`."""
    triangles = quads_to_triangles(grid_faces(rows, columns, wrap=False))
    return triangles[:, ::-1].copy() if flip else triangles


def strip_meshes(
    name: MeshName, material: str, grid: tuple[np.ndarray, np.ndarray], s: np.ndarray
) -> list[EdgeMesh]:
    """A swept grid as meshes of at most `EDGE_CHUNK_M` each, sharing their seam rows.

    `grid` is (points (rows, columns, 3), uvs (rows, columns, 2)) and `s` each row's
    distance along. Rows are joined so that the grid's first column, last column and
    rows' order give upward faces; a strip running the other way passes its points
    reversed across. Raises ValueError if one chunk would pass AC's vertex limit.
    """
    points, uvs = grid
    columns = points.shape[1]
    meshes = []
    for index, rows in enumerate(chunk_rows(s - s[0], closed=False, length_m=EDGE_CHUNK_M)):
        if len(rows) * columns > MAX_MESH_VERTICES:
            raise ValueError(f"{name.format(index)}: more than {MAX_MESH_VERTICES} vertices")
        meshes.append(
            EdgeMesh(
                name.format(index),
                name.element,
                material,
                points[rows].reshape(-1, 3),
                uvs[rows].reshape(-1, 2),
                grid_triangles(len(rows), columns, flip=False),
            )
        )
    return meshes
