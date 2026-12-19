"""The props' output check: no prop surface low over a drivable or run-off surface.

It tests the consequence, not where the editor put the item. Every vertex, edge middle and
triangle centre of every merged mesh is probed against the keep-out surfaces; any of them
less than `OVERHEAD_M` above a keep-out surface is reported (FIA Appendix O art. 10:
overhead structures clear the track by at least 4.5 m). The editor owns placement (T-273),
so this is a warning for the person's own items, not a reason to refuse the export; only a
mesh that passes the kn5's index limit is a problem.
"""

from __future__ import annotations

import numpy as np

from stb_plus.core import MAX_MESH_VERTICES
from stb_plus.props.meshes import PropsMesh
from stb_plus.props.settings import OVERHEAD_M
from stb_plus.scatter import GroundProbe


def surface_points(mesh: PropsMesh) -> np.ndarray:
    """(n, 3) points on the mesh: its vertices, its edges' middles and its triangles' centres."""
    corners = mesh.positions[mesh.triangles]
    middles = (corners + corners[:, [1, 2, 0]]) / 2.0
    centres = corners.mean(axis=1)
    return np.concatenate([mesh.positions, middles.reshape(-1, 3), centres])


def low_over(points: np.ndarray, keepout: GroundProbe, overhead_m: float) -> np.ndarray:
    """(n,) whether each of `points` (n, 3) is less than `overhead_m` above `keepout`."""
    below = keepout.probe(points[:, 0], points[:, 2]).height
    return np.asarray(np.isfinite(below) & (points[:, 1] - below < overhead_m))


def props_warnings(meshes: list[PropsMesh], keepout: GroundProbe) -> list[str]:
    """One line per mesh with points less than `OVERHEAD_M` over keep-out surfaces."""
    warnings = []
    for mesh in meshes:
        low = low_over(surface_points(mesh), keepout, OVERHEAD_M)
        if low.any():
            warnings.append(
                f"props mesh {mesh.name}: {int(low.sum())} points less than "
                f"{OVERHEAD_M} m over keep-out surfaces (an item stands over the road or a kerb)"
            )
    return warnings


def props_problems(meshes: list[PropsMesh]) -> list[str]:
    """One line per mesh with more vertices than a kn5 mesh may hold."""
    return [
        f"props mesh {mesh.name}: {len(mesh.positions)} vertices"
        for mesh in meshes
        if len(mesh.positions) > MAX_MESH_VERTICES
    ]
