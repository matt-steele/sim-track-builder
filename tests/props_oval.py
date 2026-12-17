"""A synthetic oval track for the props tests: document, built edges and a probed site.

Two 400 m straights joined by right-hand half circles of radius 100 m, 12 m wide,
on flat ground at height 0 (grass everywhere), with the road as keep-out, a gravel
trap on the outside of the first corner, a pit lane strip on the right of the main
straight and a wall along part of the main straight's left side.
"""

from __future__ import annotations

from typing import Any

import numpy as np

from stb_plus.props import Footprint, Track, track_from
from stb_plus.scatter import GroundProbe, Site

STRAIGHT_M = 400.0
RADIUS_M = 100.0
HALF_WIDTH_M = 6.0
STEP_M = 2.0
WALL_OFFSET_M = 8.0
LAP_M = 2 * STRAIGHT_M + 2 * np.pi * RADIUS_M


def centre_at(s: float) -> tuple[np.ndarray, np.ndarray]:
    """Centre point and unit forward (plan x, z) at distance `s` round the oval."""
    s %= LAP_M
    arc = np.pi * RADIUS_M
    if s < STRAIGHT_M:
        return np.array([s, -RADIUS_M]), np.array([1.0, 0.0])
    if s < STRAIGHT_M + arc:
        a = (s - STRAIGHT_M) / RADIUS_M - np.pi / 2
        return np.array([STRAIGHT_M + RADIUS_M * np.cos(a), RADIUS_M * np.sin(a)]), np.array(
            [-np.sin(a), np.cos(a)]
        )
    if s < 2 * STRAIGHT_M + arc:
        return np.array([STRAIGHT_M - (s - STRAIGHT_M - arc), RADIUS_M]), np.array([-1.0, 0.0])
    a = (s - 2 * STRAIGHT_M - arc) / RADIUS_M + np.pi / 2
    return np.array([RADIUS_M * np.cos(a), RADIUS_M * np.sin(a)]), np.array([-np.sin(a), np.cos(a)])


def rows() -> tuple[np.ndarray, np.ndarray]:
    """(s, edges): distances and (n, 2, 2) right then left edge points."""
    s = np.arange(0.0, LAP_M, STEP_M)
    edges = []
    for at in s:
        centre, forward = centre_at(at)
        left = np.array([forward[1], -forward[0]])
        edges.append([centre - left * HALF_WIDTH_M, centre + left * HALF_WIDTH_M])
    return s, np.array(edges)


def document(pit: bool = True, gate: bool = True) -> dict[str, Any]:
    """The oval's document: elements, start gate at s = 200 and a pit lane on the right."""
    arc = np.pi * RADIUS_M
    corner = {"kind": "corner", "turnDeg": 180.0, "direction": "right"}
    doc: dict[str, Any] = {
        "meta": {"closed": True, "lapLengthM": LAP_M},
        "elements": [
            {"kind": "straight", "sRange": [0.0, STRAIGHT_M]},
            corner | {"sRange": [STRAIGHT_M, STRAIGHT_M + arc]},
            {"kind": "straight", "sRange": [STRAIGHT_M + arc, 2 * STRAIGHT_M + arc]},
            corner | {"sRange": [2 * STRAIGHT_M + arc, LAP_M]},
        ],
    }
    if gate:
        doc["timing"] = {"gates": [{"index": 0, "left": [200, 0, -106], "right": [200, 0, -94]}]}
    if pit:
        doc["pitLane"] = {"path": [{"p": [x, 0.0, -80.0]} for x in range(100, 300, 20)]}
    return doc


def oval_track(**kwargs: bool) -> Track:
    """The oval as placement sees it."""
    s, edges = rows()
    return track_from(document(**kwargs), s, edges, 15.0)


def quads(a: np.ndarray, b: np.ndarray) -> np.ndarray:
    """(n, 3, 3) flat triangles between two point rows (n + 1, 2) at height 0."""
    a3 = np.c_[a[:, 0], np.zeros(len(a)), a[:, 1]]
    b3 = np.c_[b[:, 0], np.zeros(len(b)), b[:, 1]]
    first = np.stack([a3[:-1], b3[:-1], b3[1:]], axis=1)
    second = np.stack([a3[:-1], b3[1:], a3[1:]], axis=1)
    return np.concatenate([first, second])


def oval_site(walls: bool = True, verge: bool = False) -> Site:
    """Flat grass ground, the road plus a gravel trap and pit strip as keep-out, a wall.

    With `verge`, a run-off strip 0 to 7 m out from the left of the first straight is
    ground (the site braking boards see) and without it keep-out (the site others see).
    """
    s, edges = rows()
    loop = np.concatenate([edges, edges[:1]])
    keepout = [quads(loop[:, 0], loop[:, 1])]
    # A gravel trap 10 to 25 m out on the left (outside) of the first corner's middle.
    first = (s > STRAIGHT_M + 100) & (s < STRAIGHT_M + 200)
    inner, outer = (_out(edges[first], d) for d in (10.0, 25.0))
    keepout.append(quads(inner, outer))
    # The pit lane strip 14 to 24 m out from the right... of the main straight.
    keepout.append(
        quads(
            np.array([[100.0, -86.0], [300.0, -86.0]]), np.array([[100.0, -76.0], [300.0, -76.0]])
        )
    )
    ground = [
        quads(
            np.array([[-400.0, -400.0], [800.0, -400.0]]),
            np.array([[-400.0, 400.0], [800.0, 400.0]]),
        )
    ]
    runoff = quads(
        np.array([[100.0, -106.0], [380.0, -106.0]]), np.array([[100.0, -113.0], [380.0, -113.0]])
    )
    (ground if verge else keepout).append(runoff)
    wall = np.c_[
        np.arange(150.0, 260.0, 0.5), np.full(220, -RADIUS_M - HALF_WIDTH_M - WALL_OFFSET_M)
    ]
    plan_edges = edges.reshape(-1, 2)
    return Site(
        GroundProbe(np.concatenate(ground)),
        GroundProbe(np.concatenate(keepout)),
        plan_edges,
        np.repeat(s, 2),
        wall if walls else np.zeros((0, 2)),
    )


def _out(edges: np.ndarray, distance: float) -> np.ndarray:
    """Points `distance` out past the left edge, along the right-to-left direction."""
    across = edges[:, 1] - edges[:, 0]
    unit = across / np.linalg.norm(across, axis=1)[:, None]
    return edges[:, 1] + unit * distance


FOOTPRINTS = {
    "marshal_post": Footprint(-1.5, 1.5, -1.52, 1.5),
    "hoarding": Footprint(-3.0, 3.0, -0.03, 0.65),
    "cone": Footprint(-0.19, 0.19, -0.19, 0.19),
    "tecpro_run": Footprint(-6.1, 6.1, -0.5, 0.5),
    "light_pole": Footprint(-0.7, 0.7, -0.5, 0.5),
    "grandstand": Footprint(-10.5, 10.5, -1.35, 9.8),
    **{f"distance_board_{d}": Footprint(-0.9, 0.9, -0.25, 0.25) for d in (300, 200, 100, 50)},
}
"""Plan rectangles of the library models (their bounds), as the build will pass them."""
