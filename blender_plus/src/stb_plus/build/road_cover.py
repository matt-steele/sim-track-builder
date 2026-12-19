"""Which road physics the polished lap road covers, and the copies that draw the rest.

Matt's rule (19 Dec 2026): Blender builds polished visible road from every road physics
mesh (the lap, pit lane, joining and service roads, spurs, A-to-B tracks), and hides
an editor mesh only where polished road covers it; anything left uncovered keeps the
editor's own surface, with a warning. The lap road is the conformed grid; a road
physics mesh it mostly covers is one of the lap's own (it is conformed on those
first, `road_surfaces`). Every other ROAD or PIT mesh, and the parts of the lap's own
that the grid leaves (a flare where the pit lane joins), is drawn by a visual copy of
itself (`lane_areas`, the `LANE` run-off surface), so it fits its physics exactly.
"""

from __future__ import annotations

import numpy as np

from stb_plus.build.kn5_runoff import area_mesh
from stb_plus.build.physics import DRIVING_SURFACES, PhysicsMesh, driving_surface
from stb_plus.build.road import RoadGrid, grid_faces
from stb_plus.core import SurfaceIndex, triangles_of
from stb_plus.runoff import AreaMesh, RunoffBuild, TrackEdges, lane_surface

ROAD_SURFACE = "ROAD"
"""Surface key of the editor's road meshes (the lap, the pit lane outside its limiter, spurs)."""
PAVED_SURFACES = (ROAD_SURFACE, "PIT")
"""Surfaces drawn as polished road: by the lap road where it covers them, else by copies."""
LAP_SHARE = 0.5
"""Share of a ROAD mesh's triangles the lap road must cover for the mesh to be the lap's own."""
QUAD_TRIANGLES = ((0, 1, 2), (0, 2, 3))
"""Corners of a grid quad forming its two triangles."""


def grid_cover(grid: RoadGrid) -> SurfaceIndex:
    """The grid's triangles, indexed for "is the lap road over this x, z?"."""
    rows, columns = grid.shape
    quads = grid_faces(rows, columns, grid.closed)
    triangles = np.concatenate([quads[:, list(corners)] for corners in QUAD_TRIANGLES])
    return SurfaceIndex(triangles_of(grid.positions.reshape(-1, 3), triangles.ravel()))


def uncovered(mesh: PhysicsMesh, cover: SurfaceIndex) -> np.ndarray:
    """(triangles,) True where a triangle's centre has no lap road over it, in plan.

    The same test as the export's coverage check, so what this leaves is what it finds.
    """
    assert mesh.node.mesh is not None  # why: physics meshes are mesh nodes
    centres = triangles_of(mesh.world_positions(), mesh.node.mesh.indices).mean(axis=1)
    return np.asarray(~cover.hits(centres[:, 0], centres[:, 2]).found)


def lap_meshes(meshes: list[PhysicsMesh], cover: SurfaceIndex) -> list[PhysicsMesh]:
    """The ROAD meshes the lap road covers at least `LAP_SHARE` of: the lap's own physics."""
    return [
        mesh
        for mesh in meshes
        if mesh.surface == ROAD_SURFACE
        and mesh.node.mesh is not None
        and 1.0 - uncovered(mesh, cover).mean() >= LAP_SHARE
    ]


def road_surfaces(
    meshes: list[PhysicsMesh], cover: SurfaceIndex
) -> tuple[SurfaceIndex, SurfaceIndex | None]:
    """(the lap's own road, the other driving surfaces or None) for the conform.

    With no mesh the lap road covers (a document and package that do not match), every
    driving surface is the road and there is no fallback, as before the split.
    """
    lap = {mesh.node.name for mesh in lap_meshes(meshes, cover)}
    if not lap:
        return driving_surface(meshes), None
    own = [m for m in meshes if m.node.name in lap]
    others = [m for m in meshes if m.node.name not in lap and m.surface in DRIVING_SURFACES]
    return driving_surface(own), driving_surface(others) if others else None


def lane_areas(meshes: list[PhysicsMesh], cover: SurfaceIndex) -> list[AreaMesh]:
    """What copies must draw: each paved mesh not the lap's own, and what the lap leaves of its own.

    A mesh that is not the lap's own is copied whole, so where a pit lane overlaps the
    lap road (2 cm above it, where the car drives) the copy draws on top.
    """
    lap = {mesh.node.name for mesh in lap_meshes(meshes, cover)}
    areas = []
    for mesh in meshes:
        if mesh.surface not in PAVED_SURFACES or mesh.node.mesh is None:
            continue
        if mesh.node.name not in lap:
            areas.append(area_mesh(mesh))
            continue
        left = uncovered(mesh, cover)
        if left.any():
            areas.append(area_mesh(mesh, mesh.node.mesh.indices.reshape(-1, 3)[left].ravel()))
    return areas


def with_lanes(
    runoff: RunoffBuild, meshes: list[PhysicsMesh], grid: RoadGrid, edges: TrackEdges
) -> RunoffBuild:
    """`runoff` with copies of the road the conformed lap road `grid` leaves, as its last surface.

    `edges` are the lap's edges, which the copies' macro wear follows. Unchanged when
    the lap road covers every road mesh.
    """
    surface = lane_surface(lane_areas(meshes, grid_cover(grid)), edges)
    return runoff if surface is None else RunoffBuild((*runoff.surfaces, surface))


def covered_road(meshes: list[PhysicsMesh], cover: SurfaceIndex) -> list[str]:
    """Names of the paved meshes the lap road covers completely: hidden with no copy needed."""
    return [
        mesh.node.name
        for mesh in meshes
        if mesh.surface in PAVED_SURFACES
        and mesh.node.mesh is not None
        and not uncovered(mesh, cover).any()
    ]


def kept_road_notes(meshes: list[PhysicsMesh], hidden: frozenset[str]) -> list[str]:
    """A warning for each paved mesh that keeps the editor's surface: no polished road covers it."""
    return [
        f"road mesh {mesh.node.name} keeps the editor's surface: no polished road covers it"
        for mesh in meshes
        if mesh.surface in PAVED_SURFACES and mesh.node.name not in hidden
    ]
