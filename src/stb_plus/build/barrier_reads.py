"""Shipped barriers: the barrier node groups' meshes read back, cut into chunks and checked.

The `.blend`'s barrier groups (`barrier_frames`) build each part of each wall as one
object. Here, without Blender, a swept part's read-back grid is cut into strips of at
most `EDGE_CHUNK_M` (faces out on either side) and capped at both ends from its end
rows, and a placed part's shapes are grouped into chunks by their distance along. A
planned part with no read-back is counted as unread, which fails the barrier report.
"""

from __future__ import annotations

from dataclasses import dataclass, replace

import numpy as np

from stb_plus.build.barrier_parts import PlacedPart, SweptPart
from stb_plus.build.barriers import BarrierPlan, BarrierReport, WallFrame
from stb_plus.build.edge_mesh import EDGE_CHUNK_M, EdgeMesh, MeshName, strip_meshes
from stb_plus.build.edge_sweep import cap


@dataclass(frozen=True)
class SweptRead:
    """A swept part as the group built it (kn5 frame): (stations, points) grid and UVs."""

    element: str
    part: str
    points: np.ndarray
    uvs: np.ndarray


@dataclass(frozen=True)
class PlacedRead:
    """A placed part as the group built it (kn5 frame): vertices, UVs, triangles, distances.

    `s` holds each vertex's shape's distance along the wall, for cutting into chunks.
    """

    element: str
    part: str
    positions: np.ndarray
    uvs: np.ndarray
    triangles: np.ndarray
    s: np.ndarray


BarrierRead = SweptRead | PlacedRead
"""One barrier part read back from the scene."""


def swept_meshes(
    part: SweptPart, frame: WallFrame, read: SweptRead, name: MeshName
) -> list[EdgeMesh]:
    """A read-back swept part as strips of at most `EDGE_CHUNK_M`, its open ends capped."""
    grid = (read.points, read.uvs)
    # Columns reversed on the right (and for a back face), so faces point out.
    if (frame.side == "right") != part.back:
        grid = (read.points[:, ::-1], read.uvs[:, ::-1])
    meshes = strip_meshes(name, part.material, grid, frame.s)
    columns = read.points.shape[1]
    first = meshes[0]
    start = cap(first.positions.reshape(-1, columns, 3), 0, -frame.forward[0])
    meshes[0] = replace(first, triangles=np.concatenate([first.triangles, start]))
    last = meshes[-1]
    rows = len(last.positions) // columns
    end = cap(last.positions.reshape(-1, columns, 3), rows - 1, frame.forward[-1])
    meshes[-1] = replace(last, triangles=np.concatenate([last.triangles, end]))
    return meshes


def placed_meshes(
    part: PlacedPart, frame: WallFrame, read: PlacedRead, name: MeshName
) -> list[EdgeMesh]:
    """A read-back placed part's shapes grouped into chunks of `EDGE_CHUNK_M` along the wall."""
    if not len(read.triangles):
        return []
    # Step 1: each triangle's chunk, by its first vertex's shape's distance along.
    chunk = ((read.s[read.triangles[:, 0]] - frame.s[0]) // EDGE_CHUNK_M).astype(np.int64)
    meshes = []
    for index, key in enumerate(np.unique(chunk)):
        # Step 2: the chunk's triangles over only the vertices they use.
        triangles = read.triangles[chunk == key]
        used, local = np.unique(triangles, return_inverse=True)
        meshes.append(
            EdgeMesh(
                name.format(index), name.element, part.material,
                read.positions[used], read.uvs[used], local.reshape(-1, 3).astype(np.int64),
            )
        )  # fmt: skip
    return meshes


def fit_barriers(
    plan: BarrierPlan, reads: list[BarrierRead]
) -> tuple[list[EdgeMesh], BarrierReport]:
    """The shipped meshes of every read-back part and the plan's report with the unread parts.

    `reads` holds one entry per part the scene built, matched by element id and part.
    """
    by_part = {(read.element, read.part): read for read in reads}
    meshes: list[EdgeMesh] = []
    unread = 0
    for planned in plan.frames:
        for part in planned.parts:
            read = by_part.get((planned.element, part.part))
            name = MeshName("barrier", planned.element, part.part)
            if isinstance(part, SweptPart) and isinstance(read, SweptRead):
                meshes += swept_meshes(part, planned.frame, read, name)
            elif isinstance(part, PlacedPart) and isinstance(read, PlacedRead):
                meshes += placed_meshes(part, planned.frame, read, name)
            else:
                unread += 1
    return meshes, replace(plan.report, unread=unread)
