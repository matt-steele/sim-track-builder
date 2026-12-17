"""The scatter's output check: nothing drawn over a drivable or run-off surface.

It tests the consequence, not the rules that should have caused it: every vertex
of every merged mesh is probed against the keep-out surfaces with the same probe
placement used. So a shape that grew past its footprint radius, a rule with too
small a clearance or a bug in placement all fail here alike.
"""

from __future__ import annotations

from stb_plus.core import MAX_MESH_VERTICES
from stb_plus.scatter.merge import ScatterMesh
from stb_plus.scatter.probe import GroundProbe


def scatter_problems(meshes: list[ScatterMesh], keepout: GroundProbe) -> list[str]:
    """One line per mesh with vertices over a keep-out surface or too many vertices."""
    problems = []
    for mesh in meshes:
        over = int(keepout.probe(mesh.positions[:, 0], mesh.positions[:, 2]).hit.sum())
        if over:
            problems.append(f"scatter mesh {mesh.name}: {over} vertices over keep-out surfaces")
        if len(mesh.positions) > MAX_MESH_VERTICES:
            problems.append(f"scatter mesh {mesh.name}: {len(mesh.positions)} vertices")
    return problems
