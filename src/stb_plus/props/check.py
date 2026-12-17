"""The props' output check: no prop surface low over a drivable or run-off surface.

It tests the consequence, not the rules that should have caused it. Every vertex,
edge middle and triangle centre of every merged mesh is probed against the
keep-out surfaces with the same probe placement used; any of them less than
`overheadM` above a keep-out surface fails (FIA Appendix O art. 10: overhead
structures clear the track by at least 4.5 m). So a model that grew past its
footprint, a gantry beam hung too low or a placement bug all fail here alike.

Braking boards are checked the same way (T-91): each placed board's base is taken
back onto the built road, near the distance it was placed at (T-101: so a section
running beside it is never mistaken for its own), and the distance driven from there
to the next corner's turn-in must match the number on the board.

Boards alone may stand low over run-off (T-107): run-off is the one keep-out surface
a point may be low over, and only inside a placed board's footprint. Everything else
fails over run-off as over the road.
"""

from __future__ import annotations

import numpy as np

from stb_plus.core import MAX_MESH_VERTICES
from stb_plus.props.config import PropSettings
from stb_plus.props.meshes import PropsMesh
from stb_plus.props.place import PlacedProp
from stb_plus.props.slots import BOARD_RULE
from stb_plus.props.track import Track
from stb_plus.scatter import GroundProbe

EDGE_SLACK_M = 0.01
"""Rounding slack for a mesh point on a footprint's edge, metres."""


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


def inside_boards(points: np.ndarray, props: list[PlacedProp]) -> np.ndarray:
    """(n,) whether each of `points` (n, 3) lies in plan over a placed braking board's footprint."""
    inside = np.zeros(len(points), dtype=bool)
    for prop in props:
        if prop.rule != BOARD_RULE:
            continue
        # Step 1: the points in the board's own frame (the inverse of `to_world`).
        c, s = np.cos(prop.yaw), np.sin(prop.yaw)
        dx, dz = points[:, 0] - prop.position[0], points[:, 2] - prop.position[2]
        local_x, local_z = dx * c - dz * s, dx * s + dz * c
        # Step 2: inside any of its footprints, with a hair of slack for rounding.
        for foot in prop.feet:
            inside |= (
                (local_x >= foot.min_x - EDGE_SLACK_M)
                & (local_x <= foot.max_x + EDGE_SLACK_M)
                & (local_z >= foot.min_z - EDGE_SLACK_M)
                & (local_z <= foot.max_z + EDGE_SLACK_M)
            )
    return inside


def props_problems(
    meshes: list[PropsMesh],
    keepout: GroundProbe,
    overhead_m: float,
    boards: tuple[GroundProbe, list[PlacedProp]] | None = None,
) -> list[str]:
    """One line per mesh with points low over keep-out surfaces or too many vertices.

    `boards` is the keep-out without run-off and the placed props: a point low over
    run-off only (and inside a board's footprint) is allowed. None allows nothing.
    """
    problems = []
    for mesh in meshes:
        points = surface_points(mesh)
        low = low_over(points, keepout, overhead_m)
        if boards is not None:
            hard, props = boards
            low &= low_over(points, hard, overhead_m) | ~inside_boards(points, props)
        if low.any():
            problems.append(
                f"props mesh {mesh.name}: {int(low.sum())} points less than "
                f"{overhead_m} m over keep-out surfaces"
            )
        if len(mesh.positions) > MAX_MESH_VERTICES:
            problems.append(f"props mesh {mesh.name}: {len(mesh.positions)} vertices")
    return problems


def along(track: Track, point: np.ndarray, near: tuple[float, float] | None = None) -> float:
    """Centreline distance of plan `point` (x, z): its nearest row, moved along the road.

    `near` is (distance, window): only rows within `window` metres of that distance on
    the lap count, so a stretch of road passing beside `point` cannot claim it; NaN when
    no row is that near.
    """
    # Step 1: the nearest row of the road's middle (of those near the wanted distance).
    middle = (track.left + track.right) / 2.0
    away = np.linalg.norm(middle - point, axis=1)
    if near is not None:
        offset = track.s - near[0]
        if track.closed:
            offset = (offset + track.lap_m / 2.0) % track.lap_m - track.lap_m / 2.0
        away = np.where(np.abs(offset) <= near[1], away, np.inf)
    if not np.isfinite(away).any():
        return float("nan")
    row = int(np.argmin(away))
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
        if prop.rule != BOARD_RULE or not starts:
            continue
        # Step 1: where the board stands along the road, then the drive to the next turn-in.
        s = along(track, prop.position[[0, 2]], (prop.s, rule.match_window_m))
        if np.isnan(s):
            problems.append(f"braking board {prop.model} stands on no road near s {prop.s:.1f} m")
            continue
        ahead = [g for g in (track.gap(s, start) for start in starts) if g >= -rule.tolerance_m]
        measured = min(ahead, default=float("inf"))
        if abs(measured - numbers[prop.model]) > rule.tolerance_m:
            problems.append(
                f"braking board {prop.model} at s {s:.1f} m stands {measured:.1f} m "
                f"before the next corner, not {numbers[prop.model]:.0f} m"
            )
    return problems
