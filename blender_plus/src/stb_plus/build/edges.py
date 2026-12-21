"""Tier 2 edges: every kerb of the document, and the KERB physics meshes they cover.

`build_edges` is the one call the build plan makes. It plans the kerbs on the
conformed road and the KERB physics (their frames, `kerb_frames`: the `.blend`'s kerb
node group builds the meshes, and `with_kerbs` takes them back with their fit report).
Once the meshes are back it works out which KERB physics meshes they cover: only those
are hidden (by their render flags, Matt's decision), so a physics mesh with no visual
replacement keeps drawing. The group writes its UVs already scaled to the edges pack.

Barriers are not built here: the editor builds the walls' shapes (T-291) and they reach
the kn5 as drawn meshes, which this stage leaves as they are.
"""

from __future__ import annotations

from dataclasses import dataclass, replace
from typing import Any

import numpy as np

from stb_plus.build.edge_frames import track_of
from stb_plus.build.edge_look import EdgeLook, default_edge_look, edge_licence_files
from stb_plus.build.edge_mesh import EdgeMesh
from stb_plus.build.kerb_frames import KerbPlan, kerb_plan
from stb_plus.build.kerbs import KerbRead, KerbReport, fit_kerbs
from stb_plus.build.physics import PhysicsMesh
from stb_plus.build.road import RoadGrid
from stb_plus.core import SurfaceIndex, triangles_of

KERB_SURFACE = "KERB"
"""Surface key of the editor's kerb meshes."""
EDGE_SURFACES = (KERB_SURFACE,)
"""Physics surfaces the edges replace visually."""
UNCOVERED_SLACK_M2 = 0.05
"""Plan area of a hidden kerb mesh that may stay uncovered (slivers at kerb ends)."""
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
    hidden: tuple[str, ...]
    look: EdgeLook | None = None
    kerb_plan: KerbPlan | None = None

    def problems(self) -> list[str]:
        """Reasons the edges fail their checks (a fit report that did not pass)."""
        problems = []
        if self.kerbs is not None and not self.kerbs.passed:
            problems.append(f"kerbs do not fit the KERB physics: {self.kerbs}")
        return problems

    def warnings(self) -> list[str]:
        """What the edges left to the editor's own meshes (kerbs they could not follow)."""
        return self.kerbs.warnings() if self.kerbs is not None else []

    def licence_files(self) -> dict[str, bytes]:
        """The licence files the edges' pack needs in the package; none without meshes."""
        if not self.meshes or self.look is None:
            return {}
        return edge_licence_files(self.look)


def build_edges(
    document: dict[str, Any], road: RoadGrid, physics: list[PhysicsMesh], tolerance_m: float
) -> EdgeBuild:
    """The document's kerbs planned against the conformed `road` and `physics`."""
    # Step 1: the kerbs' frames, laid on the KERB physics in the scene (none without it).
    track = track_of(document)
    kerbs = document.get("kerbs", [])
    has_kerb_physics = any(m.surface == KERB_SURFACE for m in physics)
    kerb_frames = kerb_plan(kerbs, track, road, tolerance_m) if kerbs and has_kerb_physics else None
    # Step 2: the pack the group draws with, when there are kerbs to build.
    look = default_edge_look() if kerb_frames else None
    return EdgeBuild([], None, (), look, kerb_frames)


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
