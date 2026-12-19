"""Decals as meshes: each a small grid of quads draped on the ground, merged per plan area.

A decal is a (segments + 1) x (segments + 1) grid of vertices whose heights are probed
on the final ground and lifted by the rule's `lift_m`, so it hugs bumps without
z-fighting. Its normals come from the slope of that grid, so lighting runs on into the
ground's own. Decals that would reach a keep-out surface (a corner on the road) are
dropped. The meshes go out as `ScatterMesh` records of kind `decal`, so the kn5 writer
draws them like every other scatter kind (alpha tested, with the atlas's normal map).
"""

from __future__ import annotations

import numpy as np

from stb_plus.core import MAX_MESH_VERTICES
from stb_plus.decals.place import DecalPlacement
from stb_plus.scatter import (
    DecalSettings,
    GroundProbe,
    ScatterMesh,
    atlas_rect,
    fit_uvs,
)
from stb_plus.scatter.merge import MESH_FORMAT, PART_FORMAT

KIND = "decal"
"""Kind (and kn5 group suffix) of the decal meshes."""
PROBE_CHUNK = 200_000
"""Vertices probed at a time, so the probe's (point, triangle) pairs stay small."""
UP = 1.0
"""The y part of a level normal before it is made a unit vector."""


def grid_axes(yaw: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
    """(n, 2) plan unit vectors of each decal's local u and v axes."""
    c, s = np.cos(yaw), np.sin(yaw)
    return np.stack([c, s], axis=1), np.stack([-s, c], axis=1)


def vertex_plan(placement: DecalPlacement, segments: int) -> np.ndarray:
    """(n, m, 2) plan points of each decal's (segments + 1)^2 vertices, row by row (v then u)."""
    # Step 1: local offsets from the centre in unit sides, rows then columns.
    steps = np.linspace(-0.5, 0.5, segments + 1)
    local_v, local_u = np.meshgrid(steps, steps, indexing="ij")
    u_axis, v_axis = grid_axes(placement.yaw)
    # Step 2: turned to the plan and scaled by each decal's size.
    local = local_u.ravel()[None, :, None] * u_axis[:, None, :]
    local = local + local_v.ravel()[None, :, None] * v_axis[:, None, :]
    return np.asarray(placement.positions[:, None, :] + local * placement.size[:, None, None])


def probed(probe: GroundProbe, points: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
    """(heights, hit) of `probe` under the plan `points` (k, 2), in chunks of `PROBE_CHUNK`."""
    heights, hits = [], []
    for start in range(0, len(points), PROBE_CHUNK):
        chunk = probe.probe(
            points[start : start + PROBE_CHUNK, 0], points[start : start + PROBE_CHUNK, 1]
        )
        heights.append(chunk.height)
        hits.append(chunk.hit)
    if not heights:
        return np.zeros(0), np.zeros(0, dtype=bool)
    return np.concatenate(heights), np.concatenate(hits)


def draped(
    placement: DecalPlacement, settings: DecalSettings, ground: GroundProbe, keepout: GroundProbe
) -> tuple[DecalPlacement, np.ndarray]:
    """The decals that fit the ground, and their (n, m, 3) vertices (kn5 frame, lifted).

    A decal is dropped when a vertex lies over a keep-out surface or over no ground at
    all (the ground ends under it).
    """
    plan = vertex_plan(placement, settings.segments)
    flat = plan.reshape(-1, 2)
    heights, hit = probed(ground, flat)
    _, blocked = probed(keepout, flat)
    count = plan.shape[1]
    ok = (hit & ~blocked).reshape(len(placement), count).all(axis=1)
    height = heights.reshape(len(placement), count)[ok] + settings.lift_m
    kept = placement.take(ok)
    xz = plan[ok]
    return kept, np.concatenate([xz[..., :1], height[..., None], xz[..., 1:]], axis=2)


def grid_normals(vertices: np.ndarray, placement: DecalPlacement, segments: int) -> np.ndarray:
    """(n, m, 3) unit normals from the slope of each decal's height grid."""
    # Step 1: the height's slope along each local axis, per metre.
    n = len(placement)
    side = segments + 1
    heights = vertices[..., 1].reshape(n, side, side)
    step = (placement.size / segments)[:, None, None]
    d_v, d_u = np.gradient(heights, axis=(1, 2))
    # Step 2: turned onto the plan axes: the surface normal is (-slope_x, 1, -slope_z).
    u_axis, v_axis = grid_axes(placement.yaw)
    slope = (d_u / step).reshape(n, -1, 1) * u_axis[:, None, :]
    slope = slope + (d_v / step).reshape(n, -1, 1) * v_axis[:, None, :]
    normals = np.concatenate(
        [-slope[..., :1], np.full_like(slope[..., :1], UP), -slope[..., 1:]], axis=2
    )
    return np.asarray(normals / np.linalg.norm(normals, axis=2, keepdims=True))


def grid_triangles(segments: int) -> np.ndarray:
    """(t, 3) triangles of one decal's grid, wound to face up (+y) in the kn5 frame."""
    side = segments + 1
    index = np.arange(side * side).reshape(side, side)
    a, b = index[:-1, :-1].ravel(), index[:-1, 1:].ravel()
    c, d = index[1:, :-1].ravel(), index[1:, 1:].ravel()
    return np.concatenate([np.stack([a, c, b], axis=1), np.stack([b, c, d], axis=1)])


def grid_uvs(placement: DecalPlacement, settings: DecalSettings) -> np.ndarray:
    """(n, m, 2) UVs: each decal's grid spread over its atlas cell, with the rule's gutter."""
    side = settings.segments + 1
    steps = np.linspace(0.0, 1.0, side)
    v, u = np.meshgrid(steps, steps, indexing="ij")
    unit = np.stack([u.ravel(), v.ravel()], axis=1)
    columns, rows = settings.grid
    out = np.empty((len(placement), side * side, 2))
    for cell in np.unique(placement.cell):
        rect = atlas_rect(int(cell), columns, rows)
        out[placement.cell == cell] = fit_uvs(unit, rect, settings.inset)
    return out


def chunk_numbers(placement: DecalPlacement, chunk_m: float) -> np.ndarray:
    """(n,) the plan area number of each decal: areas of `chunk_m` ranked in x then z order."""
    areas = np.floor(placement.positions / chunk_m).astype(np.int64)
    _, numbers = np.unique(areas, axis=0, return_inverse=True)
    return np.asarray(numbers).ravel()


def decal_meshes(
    placement: DecalPlacement, settings: DecalSettings, ground: GroundProbe, keepout: GroundProbe
) -> list[ScatterMesh]:
    """`placement`'s decals draped on `ground` and merged per plan area, as scatter meshes."""
    # Step 1: drape, then everything per vertex.
    kept, vertices = draped(placement, settings, ground, keepout)
    if not len(kept):
        return []
    normals = grid_normals(vertices, kept, settings.segments)
    uvs = grid_uvs(kept, settings)
    triangles = grid_triangles(settings.segments)
    per_decal = vertices.shape[1]
    numbers = chunk_numbers(kept, settings.chunk_m)
    # Step 2: one mesh per area, split where 16-bit indices run out.
    most = max(1, MAX_MESH_VERTICES // per_decal)
    meshes = []
    for chunk in np.unique(numbers):
        members = np.flatnonzero(numbers == chunk)
        name = MESH_FORMAT.format(KIND, int(chunk))
        for part, start in enumerate(range(0, len(members), most)):
            ids = members[start : start + most]
            offsets = (np.arange(len(ids)) * per_decal)[:, None, None]
            meshes.append(
                ScatterMesh(
                    name if part == 0 else PART_FORMAT.format(name, part),
                    KIND,
                    settings.texture,
                    int(chunk),
                    settings.lod_out_m,
                    len(ids),
                    vertices[ids].reshape(-1, 3),
                    (triangles[None] + offsets).reshape(-1, 3),
                    uvs[ids].reshape(-1, 2),
                    normals[ids].reshape(-1, 3),
                )
            )
    return meshes
