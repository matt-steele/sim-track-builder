"""Test doubles for the barrier node groups: what they build from a frame, without Blender."""

from dataclasses import replace

import numpy as np

from stb_plus.build import PlacedRead, SweptRead, physics_meshes, with_barriers
from stb_plus.build.barrier_parts import SECTIONS, PlacedPart


def swept_read(planned, part):
    """What the swept group makes of `part` on `planned`'s frame (UVs in metres)."""
    frame, section = planned.frame, SECTIONS[part.section]
    across = np.minimum(section[None, :, 0], frame.reach[:, None])
    points = frame.face[:, None, :] + across[..., None] * frame.out[:, None, :]
    points[:, :, 1] = np.maximum(frame.top[:, None] - section[None, :, 1], frame.bottom[:, None])
    steps = np.linalg.norm(np.diff(points, axis=1), axis=2)
    v = np.concatenate([np.zeros((len(points), 1)), np.cumsum(steps, axis=1)], axis=1)
    uvs = np.stack(np.broadcast_arrays(frame.s[:, None], v), axis=2)
    return SweptRead(planned.element, part.part, points, uvs)


def placed_read(planned, part):
    """What the placed group makes of `part`: here one upright quad per spot on the face."""
    frame = planned.frame
    spots = np.arange(frame.s[0] + part.spacing_m * part.phase, frame.s[-1], part.spacing_m)
    face = np.stack([np.interp(spots, frame.s, frame.face[:, k]) for k in range(3)], axis=1)
    bottom, top = np.interp(spots, frame.s, frame.bottom), np.interp(spots, frame.s, frame.top)
    corners = []
    for point, low, high in zip(face, bottom, top, strict=True):
        corners += [[*point[:1], low, point[2]], [point[0] + 0.1, low, point[2]]]
        corners += [[point[0] + 0.1, high, point[2]], [point[0], high, point[2]]]
    positions = np.array(corners).reshape(-1, 3)
    quads = np.arange(len(spots))[:, None] * 4
    triangles = np.concatenate([quads + np.array([0, 1, 2]), quads + np.array([0, 2, 3])])
    uvs = np.zeros((len(positions), 2))
    return PlacedRead(planned.element, part.part, positions, uvs, triangles, np.repeat(spots, 4))


def scene_reads(plan):
    """A read of every part the barrier plan calls for, as the groups would build them."""
    return [
        placed_read(planned, part) if isinstance(part, PlacedPart) else swept_read(planned, part)
        for planned in plan.frames
        for part in planned.parts
    ]


def with_scene_barriers(plan, package):
    """`plan` with its barriers as the barrier groups would build them."""
    if plan.edges is None or plan.edges.barrier_plan is None:
        return plan
    reads = scene_reads(plan.edges.barrier_plan)
    return replace(plan, edges=with_barriers(plan.edges, reads, physics_meshes(package)))
