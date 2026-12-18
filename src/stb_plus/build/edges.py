"""Tier 2 edges: every kerb and barrier of the document, and the physics meshes they cover.

`build_edges` is the one call the build plan makes. It plans the kerbs on the
conformed road and the KERB physics (their frames, `kerb_frames`: the `.blend`'s kerb
node group builds the meshes, and `with_kerbs` takes them back with their fit report),
builds the barriers on the physics walls, and works out which KERB and WALL physics
meshes the new meshes cover: only those are hidden (by their render flags, Matt's
decision), so a physics mesh with no visual replacement (the editor's boundary walls,
or the editor's kerbs when no scene built new ones) keeps drawing. Barrier UVs are
scaled to the edges pack here; the kerb group writes its own scaled.
"""

from __future__ import annotations

from dataclasses import dataclass, replace
from typing import Any

import numpy as np

from stb_plus.build.barriers import BarrierReport, build_barriers
from stb_plus.build.edge_frames import track_of
from stb_plus.build.edge_look import EdgeLook, default_edge_look, edge_licence_files, textured
from stb_plus.build.edge_mesh import EdgeMesh
from stb_plus.build.kerb_frames import KerbPlan, kerb_plan
from stb_plus.build.kerbs import KerbRead, KerbReport, fit_kerbs
from stb_plus.build.physics import PhysicsMesh
from stb_plus.build.road import RoadGrid
from stb_plus.build.wall_lines import WALL_SURFACE, probe, wall_line, wall_lines
from stb_plus.core import SurfaceIndex, triangles_of

KERB_SURFACE = "KERB"
"""Surface key of the editor's kerb meshes."""
EDGE_SURFACES = (KERB_SURFACE, WALL_SURFACE)
"""Physics surfaces the edges replace visually."""
UNCOVERED_SLACK_M2 = 0.05
"""Plan area of a hidden kerb mesh that may stay uncovered (slivers at kerb ends)."""
WALL_COVER_M = 0.5
"""Furthest a hidden wall's station may be from a barrier in plan (wall ends overhang)."""
EDGE_CELL_M = 1.0
"""Grid cell of the kerb height and cover indexes: kerb triangles are small and dense."""
SLIVER_SHARE = 1e-9
"""Triangles whose doubled area is below this share of their longest side squared."""


@dataclass(frozen=True)
class EdgeBuild:
    """The edge meshes, how they fit the physics, the physics they cover, and their look.

    `look` is the pack the meshes' UVs are scaled to; None only when there are none to
    build. `kerb_plan` holds the kerbs' frames for the node group; `kerbs` is their fit
    report once `with_kerbs` has taken the built kerbs back (None until then).
    """

    meshes: list[EdgeMesh]
    kerbs: KerbReport | None
    barriers: BarrierReport | None
    hidden: tuple[str, ...]
    look: EdgeLook | None = None
    kerb_plan: KerbPlan | None = None

    def problems(self) -> list[str]:
        """Reasons the edges fail their checks (a fit report that did not pass)."""
        problems = []
        if self.kerbs is not None and not self.kerbs.passed:
            problems.append(f"kerbs do not fit the KERB physics: {self.kerbs}")
        if self.barriers is not None and not self.barriers.passed:
            problems.append(f"barriers do not fit the physics walls: {self.barriers}")
        return problems

    def licence_files(self) -> dict[str, bytes]:
        """The licence files the edges' pack needs in the package; none without meshes."""
        if not self.meshes or self.look is None:
            return {}
        return edge_licence_files(self.look)


def build_edges(
    document: dict[str, Any], road: RoadGrid, physics: list[PhysicsMesh], tolerance_m: float
) -> EdgeBuild:
    """The document's kerbs planned and walls built against the conformed `road` and `physics`."""
    # Step 1: the kerbs' frames, laid on the KERB physics in the scene (none without it).
    track = track_of(document)
    kerbs = document.get("kerbs", [])
    has_kerb_physics = any(m.surface == KERB_SURFACE for m in physics)
    kerb_frames = kerb_plan(kerbs, track, road, tolerance_m) if kerbs and has_kerb_physics else None
    # Step 2: barriers on the physics walls.
    meshes: list[EdgeMesh] = []
    barrier_report = None
    walls = document.get("walls", [])
    if walls:
        meshes, barrier_report = build_barriers(walls, track, wall_lines(physics))
    # Step 3: the physics walls the barriers cover, which the export hides.
    hidden = covered_walls(meshes, physics)
    # Step 4: UVs from metres to each material's texture repeat.
    look = default_edge_look() if meshes or kerb_frames else None
    if look is not None:
        meshes = [textured(mesh, look) for mesh in meshes]
    return EdgeBuild(
        meshes, None, barrier_report, tuple(sorted(hidden)), look, kerb_frames
    )  # fmt: skip


def with_kerbs(edges: EdgeBuild, reads: list[KerbRead], physics: list[PhysicsMesh]) -> EdgeBuild:
    """`edges` with the kerbs the scene built: their meshes, fit report and covered physics."""
    if edges.kerb_plan is None:
        return edges
    kerb_physics = [m for m in physics if m.surface == KERB_SURFACE]
    surface = SurfaceIndex(np.concatenate([world_triangles(m) for m in kerb_physics]), EDGE_CELL_M)
    meshes, report = fit_kerbs(edges.kerb_plan, reads, surface)
    hidden = sorted({*edges.hidden, *covered_kerbs(meshes, kerb_physics)})
    return replace(edges, meshes=edges.meshes + meshes, kerbs=report, hidden=tuple(hidden))


def covered_kerbs(meshes: list[EdgeMesh], kerbs: list[PhysicsMesh]) -> list[str]:
    """KERB physics meshes whose triangles the kerb meshes cover in plan."""
    parts = [m.positions[m.triangles] for m in meshes if m.name.startswith("polish_kerb_")]
    if not parts:
        return []
    index = SurfaceIndex(np.concatenate(parts), EDGE_CELL_M)
    return [m.node.name for m in kerbs if uncovered_area(m, index) <= UNCOVERED_SLACK_M2]


def uncovered_area(mesh: PhysicsMesh, cover: SurfaceIndex) -> float:
    """Plan area of the mesh's triangles whose centre `cover` has nothing over."""
    triangles = world_triangles(mesh)
    plan = triangles[:, :, [0, 2]]
    a, b = plan[:, 1] - plan[:, 0], plan[:, 2] - plan[:, 0]
    area = np.abs(a[:, 0] * b[:, 1] - a[:, 1] * b[:, 0]) / 2.0
    longest = np.max(np.linalg.norm(plan - np.roll(plan, 1, axis=1), axis=2), axis=1)
    # why: slivers (collinear corners) have centres on an edge, where rounding decides.
    real = 2.0 * area > SLIVER_SHARE * longest**2
    centres = triangles.mean(axis=1)
    missed = real & ~cover.hits(centres[:, 0], centres[:, 2]).found
    return float(area[missed].sum())


def world_triangles(mesh: PhysicsMesh) -> np.ndarray:
    """A physics mesh's triangles (n, 3, 3) in world space."""
    assert mesh.node.mesh is not None  # why: physics meshes are mesh nodes
    return triangles_of(mesh.world_positions(), mesh.node.mesh.indices)


def covered_walls(meshes: list[EdgeMesh], physics: list[PhysicsMesh]) -> list[str]:
    """WALL physics meshes every station of which lies within `WALL_COVER_M` of a barrier."""
    barriers = [
        wall_line(m.name, m.positions, m.triangles)
        for m in meshes
        if m.name.startswith("polish_barrier_")
    ]
    if not barriers:
        return []
    covered = []
    for line in wall_lines(physics):
        # Only barriers whose plan box comes near this wall's box can cover it.
        low, high = line.plan.min(axis=0) - WALL_COVER_M, line.plan.max(axis=0) + WALL_COVER_M
        near = [b for b in barriers if _overlaps(b.plan, low, high)]
        # why: a generator, so a wall stops at its first uncovered station.
        stations = (probe(near, float(x), float(z)) for x, z in line.plan)
        if near and all(p is not None and p.distance_m <= WALL_COVER_M for p in stations):
            covered.append(line.name)
    return covered


def _overlaps(plan: np.ndarray, low: np.ndarray, high: np.ndarray) -> bool:
    """Whether the plan points' bounding box meets the box from `low` to `high`."""
    return bool(np.all(plan.min(axis=0) <= high) and np.all(plan.max(axis=0) >= low))
