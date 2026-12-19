"""Splitting a mesh into tiles that each fit the `.stbg` chunk grid.

The packager only translates a mesh, so each mesh must already sit inside one chunk's
reach. A small mesh stays whole, placed at the centre of its bounds. A big one (terrain,
a long road) is cut along the chunk grid: each triangle goes to the square holding its
centre, and each square's triangles become a tile with its own origin.
"""

from __future__ import annotations

from dataclasses import dataclass

import numpy as np

from stb_plus.stbg.constants import CHUNK_SIZE_M, MAX_LOCAL_HEIGHT_M, TILE_REACH_FRACTION
from stb_plus.stbg.glb import MeshArrays

HALF_CHUNK = 0.5
"""Share of a chunk from a square's centre to its edge."""


@dataclass(frozen=True)
class Tile(MeshArrays):
    """One mesh piece: its origin in the world (f64) and its vertices relative to it."""

    position: np.ndarray

    @property
    def bounds(self) -> tuple[np.ndarray, np.ndarray]:
        """Object-space minimum and maximum of the vertices (float32)."""
        return self.positions.min(axis=0), self.positions.max(axis=0)


def _cell(x: np.ndarray, size: float) -> np.ndarray:
    """The grid square number holding each coordinate."""
    return np.asarray(np.floor(x / size), dtype=np.int64)


def _fits(world: np.ndarray, size: float) -> bool:
    """Whether a mesh placed at its bounds' centre stays within reach of its own chunk."""
    low, high = world.min(axis=0), world.max(axis=0)
    centre = (low + high) / 2
    cx, cz = (_cell(centre[[0, 2]], size) + 0.5) * size
    reach = TILE_REACH_FRACTION * size
    inside = max(abs(world[:, 0] - cx).max(), abs(world[:, 2] - cz).max()) <= reach
    return bool(inside and (high[1] - low[1]) / 2 <= MAX_LOCAL_HEIGHT_M)


def _tile(world: MeshArrays) -> Tile:
    """A tile of the given vertices and triangles, placed at the centre of its bounds."""
    position = (world.positions.min(axis=0) + world.positions.max(axis=0)) / 2
    return Tile(
        (world.positions - position).astype(np.float32),
        world.normals.astype(np.float32),
        world.uvs.astype(np.float32),
        np.asarray(world.indices).astype(np.uint32),
        position,
    )


def _subset(world: MeshArrays, triangles: np.ndarray) -> MeshArrays:
    """The vertices `triangles` (k, 3) use, renumbered from 0, with the triangles."""
    used, inverse = np.unique(triangles, return_inverse=True)
    return MeshArrays(
        world.positions[used], world.normals[used], world.uvs[used], inverse.reshape(-1)
    )


def _bisect_once(mesh: MeshArrays, limit: float) -> tuple[MeshArrays, bool]:
    """The mesh with every triangle whose longest edge exceeds `limit` cut in two there."""
    triangles = np.asarray(mesh.indices).reshape(-1, 3)
    corners = mesh.positions[triangles]
    lengths = np.linalg.norm(corners - np.roll(corners, -1, axis=1), axis=2)
    longest = lengths.argmax(axis=1)
    cut = lengths.max(axis=1) > limit
    if not cut.any():
        return mesh, False
    # Step 1: turn each cut triangle so its longest edge runs from corner 0 to corner 1.
    order = (longest[cut, None] + np.arange(3)) % 3
    turned = np.take_along_axis(triangles[cut], order, axis=1)
    a, b, c = turned.T
    # Step 2: one new vertex halfway along that edge, then two triangles around it.
    mid = len(mesh.positions) + np.arange(len(a))
    halves = [(array[a] + array[b]) / 2 for array in (mesh.positions, mesh.normals, mesh.uvs)]
    halves[1] = halves[1] / np.maximum(np.linalg.norm(halves[1], axis=1, keepdims=True), 1e-12)
    kept = triangles[~cut]
    pieces = np.concatenate([kept, np.stack([a, mid, c], axis=1), np.stack([mid, b, c], axis=1)])
    return (
        MeshArrays(
            np.concatenate([mesh.positions, halves[0]]),
            np.concatenate([mesh.normals, halves[1]]),
            np.concatenate([mesh.uvs, halves[2]]),
            pieces.reshape(-1),
        ),
        True,
    )


def bisect_long_edges(mesh: MeshArrays, limit: float) -> MeshArrays:
    """The mesh with no edge longer than `limit`: long triangles are cut across their longest edge.

    New vertices take the average position, UV and (renormalised) normal of the edge's
    ends, so the surface is unchanged and has no cracks.
    """
    changed = True
    while changed:
        mesh, changed = _bisect_once(mesh, limit)
    return mesh


def split_mesh(world: MeshArrays, size: float = CHUNK_SIZE_M) -> list[Tile]:
    """The tiles of a mesh given in world positions (f64, n x 3) with its normals, UVs, indices.

    A mesh that fits one chunk is one tile. Otherwise long triangles are cut first, so
    that any triangle reaches at most `TILE_REACH_FRACTION - 0.5` of a chunk from its own
    centre, then each triangle goes to the square holding its centre. Order is by chunk
    square, then first triangle, so the same mesh always gives the same tiles.
    """
    # Step 1: a mesh that fits is one tile.
    if not len(world.positions):
        return []
    if _fits(world.positions, size):
        return [_tile(world)]
    # Step 2: otherwise each triangle goes to the square holding its centre.
    cut = bisect_long_edges(world, (TILE_REACH_FRACTION - HALF_CHUNK) * size)
    triangles = np.asarray(cut.indices).reshape(-1, 3)
    centres = cut.positions[triangles].mean(axis=1)
    keys = np.stack([_cell(centres[:, 0], size), _cell(centres[:, 2], size)], axis=1)
    squares, group = np.unique(keys, axis=0, return_inverse=True)
    return [_tile(_subset(cut, triangles[group.ravel() == n])) for n in range(len(squares))]
