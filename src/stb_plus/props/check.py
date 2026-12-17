"""The props' output check: no prop surface low over a drivable or run-off surface.

It tests the consequence, not the rules that should have caused it. Every vertex,
edge middle and triangle centre of every merged mesh is probed against the
keep-out surfaces with the same probe placement used; any of them less than
`overheadM` above a keep-out surface fails (FIA Appendix O art. 10: overhead
structures clear the track by at least 4.5 m). So a model that grew past its
footprint, a gantry beam hung too low or a placement bug all fail here alike.

Braking boards are checked the same way (T-91): each placed board's base is taken
back onto the built road and the distance driven from there to the next corner's
turn-in must match the number on the board.
"""

from __future__ import annotations

import numpy as np

from stb_plus.core import MAX_MESH_VERTICES
from stb_plus.props.config import PropSettings
from stb_plus.props.meshes import PropsMesh
from stb_plus.props.place import PlacedProp
from stb_plus.props.track import Track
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


def along(track: Track, point: np.ndarray) -> float:
    """Centreline distance of plan `point` (x, z): its nearest row, moved along the road."""
    # Step 1: the nearest row of the road's middle.
    middle = (track.left + track.right) / 2.0
    row = int(np.argmin(np.linalg.norm(middle - point, axis=1)))
    # Step 2: the remainder along the driving direction at that row.
    ahead, behind = min(row + 1, len(middle) - 1), max(row - 1, 0)
    forward = middle[ahead] - middle[behind]
    forward /= np.linalg.norm(forward)
    return track.wrap(float(track.s[row] + (point - middle[row]) @ forward))


def board_problems(props: list[PlacedProp], track: Track, settings: PropSettings) -> list[str]:
    """One line per braking board further than `toleranceM` from its distance to the turn-in.

    The next corner is the next one turning `kinkDeg` or more, as the approach is.
    """
    rule = settings.braking_board
    numbers = {
        rule.model_format.format(int(d)): d for d in (*rule.distances_m, rule.hairpin_distance_m)
    }
    starts = [c.start for c in track.corners if c.turn_deg >= settings.kink_deg]
    problems = []
    for prop in props:
        if prop.rule != "braking_board" or not starts:
            continue
        # Step 1: where the board stands along the road, then the drive to the next turn-in.
        s = along(track, prop.position[[0, 2]])
        ahead = [g for g in (track.gap(s, start) for start in starts) if g >= -rule.tolerance_m]
        measured = min(ahead, default=float("inf"))
        if abs(measured - numbers[prop.model]) > rule.tolerance_m:
            problems.append(
                f"braking board {prop.model} at s {s:.1f} m stands {measured:.1f} m "
                f"before the next corner, not {numbers[prop.model]:.0f} m"
            )
    return problems
