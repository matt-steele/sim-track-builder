"""The props' output check: no prop surface low over a drivable or run-off surface.

It tests the consequence, not the rules that should have caused it. Every vertex,
edge middle and triangle centre of every merged mesh is probed against the
keep-out surfaces with the same probe placement used; any of them less than
`overheadM` above a keep-out surface fails (FIA Appendix O art. 10: overhead
structures clear the track by at least 4.5 m). So a model that grew past its
footprint, a gantry beam hung too low or a placement bug all fail here alike.
"""

from __future__ import annotations

import numpy as np

from stb_plus.core import MAX_MESH_VERTICES
from stb_plus.props.meshes import PropsMesh
from stb_plus.scatter import GroundProbe


def surface_points(mesh: PropsMesh) -> np.ndarray:
    """(n, 3) points on the mesh: its vertices, its edges' middles and its triangles' centres."""
    corners = mesh.positions[mesh.triangles]
    middles = (corners + corners[:, [1, 2, 0]]) / 2.0
    centres = corners.mean(axis=1)
    return np.concatenate([mesh.positions, middles.reshape(-1, 3), centres])


def props_problems(meshes: list[PropsMesh], keepout: GroundProbe, overhead_m: float) -> list[str]:
    """One line per mesh with points low over keep-out surfaces or too many vertices."""
    problems = []
    for mesh in meshes:
        points = surface_points(mesh)
        below = keepout.probe(points[:, 0], points[:, 2]).height
        low = np.isfinite(below) & (points[:, 1] - below < overhead_m)
        if low.any():
            problems.append(
                f"props mesh {mesh.name}: {int(low.sum())} points less than "
                f"{overhead_m} m over keep-out surfaces"
            )
        if len(mesh.positions) > MAX_MESH_VERTICES:
            problems.append(f"props mesh {mesh.name}: {len(mesh.positions)} vertices")
    return problems
