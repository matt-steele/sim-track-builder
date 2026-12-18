"""The scatter's view of the built track: ground, keep-out, road edges and walls.

Scatter stands on the ground meshes the build made (the editor's GRASS physics,
which is also what draws as ground), never on any other surface the physics
names: road, kerb, run-off, gravel, sand and pit are all keep-out, so nothing is
placed where a car can drive or run off. Walls are vertical, so they are handed
over as points along their edges and kept clear by distance. When the build has a
terrain, its mesh joins the ground and its land cover weights the density.
"""

from __future__ import annotations

from dataclasses import dataclass, field

import numpy as np

from stb_plus.build.edge_mesh import EdgeMesh
from stb_plus.build.physics import PhysicsMesh
from stb_plus.build.road import RoadGrid
from stb_plus.core import triangles_of
from stb_plus.scatter import (
    ClassLookup,
    GroundProbe,
    LandformLookup,
    ScatterBuild,
    Site,
    regional_scatter,
)

GROUND_SURFACES = frozenset({"GRASS"})
"""Physics surfaces scatter may stand on."""
WALL_SURFACES = frozenset({"WALL"})
"""Physics surfaces kept clear by distance (vertical, so no probe meets them)."""
WALL_STEP_M = 1.0
"""Spacing of the points laid along each wall triangle's edges, metres."""
WALL_SNAP_M = 0.5
"""Wall points closer than this in plan are merged, metres."""


@dataclass(frozen=True)
class GroundExtras:
    """Ground beyond the editor's that scatter may stand on too, and the land cover.

    Attributes:
        triangles: (n, 3, 3) world triangles (the terrain mesh), kn5 frame.
        classes_at: land-cover lookup; None leaves every class allowed.
        landforms_at: the terrain's wash, crest, hollow and steep strengths; None
            leaves every rule at its plain density.

    """

    triangles: np.ndarray = field(repr=False)
    classes_at: ClassLookup | None = None
    landforms_at: LandformLookup | None = None


def scatter_site(
    grid: RoadGrid,
    meshes: list[PhysicsMesh],
    extras: GroundExtras | None = None,
    barriers: list[EdgeMesh] | None = None,
) -> Site:
    """The site for the conformed road `grid` and the package's physics `meshes`.

    `extras` adds ground beyond the editor's (the terrain) and its land cover.
    `barriers` are the built kerb and barrier meshes: tyre stacks and fence posts can
    stand off the physics wall line, so their vertices are kept clear like the walls.
    """
    ground = [_triangles(m) for m in meshes if m.surface in GROUND_SURFACES]
    if extras is not None:
        ground.append(extras.triangles)
    keepout = [_triangles(m) for m in meshes if m.surface not in GROUND_SURFACES]
    walls = [_triangles(m) for m in meshes if m.surface in WALL_SURFACES]
    edges = np.concatenate([grid.positions[:, 0], grid.positions[:, -1]])[:, [0, 2]]
    return Site(
        ground=GroundProbe(_stack(ground)),
        keepout=GroundProbe(_stack(keepout)),
        edges=edges,
        edge_s=np.concatenate([grid.s, grid.s]),
        walls=np.concatenate([wall_points(_stack(walls)), barrier_points(barriers or [])]),
        classes_at=extras.classes_at if extras else None,
        landforms_at=extras.landforms_at if extras else None,
    )


def track_scatter(
    grid: RoadGrid,
    meshes: list[PhysicsMesh],
    barriers: list[EdgeMesh] | None = None,
    extras: GroundExtras | None = None,
) -> ScatterBuild:
    """The scatter of an untagged track placed on the built track.

    The pack is the one its land cover (from `extras`) or the registry's default picks.
    """
    return regional_scatter((), scatter_site(grid, meshes, extras, barriers))


def barrier_points(barriers: list[EdgeMesh]) -> np.ndarray:
    """(k, 2) plan points of every edge mesh vertex, one per WALL_SNAP_M cell."""
    if not barriers:
        return np.zeros((0, 2))
    points = np.concatenate([mesh.positions[:, [0, 2]] for mesh in barriers])
    _, first = np.unique(np.round(points / WALL_SNAP_M), axis=0, return_index=True)
    return np.asarray(points[np.sort(first)])


def wall_points(triangles: np.ndarray) -> np.ndarray:
    """(k, 2) plan points every WALL_STEP_M or closer along every triangle edge, snapped."""
    if not len(triangles):
        return np.zeros((0, 2))
    # Step 1: each edge of each triangle, in plan.
    starts = triangles[:, :, [0, 2]].reshape(-1, 2)
    ends = triangles[:, [1, 2, 0]][:, :, [0, 2]].reshape(-1, 2)
    steps = np.maximum(1, np.ceil(np.linalg.norm(ends - starts, axis=1) / WALL_STEP_M)).astype(int)
    # Step 2: points along each edge, then one per snapped cell.
    counts = steps + 1
    edge = np.repeat(np.arange(len(starts)), counts)
    index = np.arange(len(edge)) - np.repeat(np.cumsum(counts) - counts, counts)
    t = index / np.repeat(steps, counts)
    points = starts[edge] + (ends[edge] - starts[edge]) * t[:, None]
    _, first = np.unique(np.round(points / WALL_SNAP_M), axis=0, return_index=True)
    return np.asarray(points[np.sort(first)])


def _triangles(mesh: PhysicsMesh) -> np.ndarray:
    """The mesh's world triangles (n, 3, 3)."""
    assert mesh.node.mesh is not None  # why: physics meshes are built only from mesh nodes
    return triangles_of(mesh.world_positions(), mesh.node.mesh.indices)


def _stack(parts: list[np.ndarray]) -> np.ndarray:
    """The triangle sets as one (n, 3, 3) array; empty when there are none."""
    return np.concatenate(parts) if parts else np.zeros((0, 3, 3))
