"""What placement reads about the track: road edges by distance, corners, start and pit side.

Edges come from the built road (plan x, z in the kn5 frame), so props line up with
the road that was really made. Corners, the start line and the pit lane come from
the document (`elements`, `timing.gates`, `pitLane`), never re-derived from shape.
Distances `s` are metres along the centreline; on a closed track they wrap at `lap_m`.
"""

from __future__ import annotations

from dataclasses import dataclass
from typing import Any

import numpy as np

LEFT = "left"
"""The left side of the road, seen in the driving direction."""
RIGHT = "right"
"""The right side of the road."""
DEFAULT_PIT_SIDE = RIGHT
"""Pit side assumed when the document has no pit lane."""
TANGENT_STEP_M = 1.0
"""Half the distance over which the driving direction is measured."""


def outside(direction: str) -> str:
    """The outside of a corner turning `direction` (left or right)."""
    return RIGHT if direction == LEFT else LEFT


def opposite(side: str) -> str:
    """The other side of the road."""
    return RIGHT if side == LEFT else LEFT


@dataclass(frozen=True)
class Frame:
    """The road at one distance and side: edge point, outward unit normal, forward unit vector."""

    edge: np.ndarray
    normal: np.ndarray
    forward: np.ndarray


@dataclass(frozen=True)
class Corner:
    """A corner element: its distance range, turn, direction, and the straight before it."""

    start: float
    end: float
    turn_deg: float
    direction: str
    approach_m: float

    def radius_m(self, lap_m: float) -> float:
        """Mean radius along the centreline: length over turn (infinite with no turn)."""
        if self.turn_deg <= 0:
            return float("inf")
        return float((self.end - self.start) % lap_m / np.radians(self.turn_deg))


@dataclass(frozen=True)
class Track:
    """Road edges by distance and the document's corners, start line and pit side.

    Attributes:
        s: (n,) distance of each edge pair, increasing.
        left: (n, 2) left edge points, plan x, z.
        right: (n, 2) right edge points.
        lap_m: lap length (wrap distance when `closed`).
        closed: whether the track is a loop.
        corners: corner elements in document order.
        start_s: distance of the start line.
        pit_side: the side the pit lane lies on.
        main: (start, end) distance range of the straight holding the start line.

    """

    s: np.ndarray
    left: np.ndarray
    right: np.ndarray
    lap_m: float
    closed: bool
    corners: tuple[Corner, ...]
    start_s: float
    pit_side: str
    main: tuple[float, float]

    def wrap(self, s: float) -> float:
        """`s` brought into [0, lap) on a closed track; clipped to the road on an open one."""
        if self.closed:
            return float(s % self.lap_m)
        return float(np.clip(s, self.s[0], self.s[-1]))

    def edge(self, s: float, side: str) -> np.ndarray:
        """The road edge point on `side` at distance `s` (plan x, z)."""
        points = self.left if side == LEFT else self.right
        at = self.wrap(s)
        period = self.lap_m if self.closed else None
        x = np.interp(at, self.s, points[:, 0], period=period)
        z = np.interp(at, self.s, points[:, 1], period=period)
        return np.array([x, z])

    def frame(self, s: float, side: str) -> Frame:
        """The edge point, outward normal and driving direction at `s` on `side`."""
        # Step 1: the outward normal points from the road's middle to the edge.
        edge = self.edge(s, side)
        middle = (edge + self.edge(s, opposite(side))) / 2.0
        normal = edge - middle
        # Step 2: forward from the middle a little ahead and behind.
        ahead = self.edge(s + TANGENT_STEP_M, LEFT) + self.edge(s + TANGENT_STEP_M, RIGHT)
        behind = self.edge(s - TANGENT_STEP_M, LEFT) + self.edge(s - TANGENT_STEP_M, RIGHT)
        forward = ahead - behind
        return Frame(edge, normal / np.linalg.norm(normal), forward / np.linalg.norm(forward))

    def gap(self, start: float, end: float) -> float:
        """Distance driven from `start` to `end` (wrapping on a closed track)."""
        return float((end - start) % self.lap_m) if self.closed else float(end - start)

    def on_main(self, s: float) -> bool:
        """Whether distance `s` lies on the main straight."""
        return self.gap(self.main[0], s) <= self.gap(self.main[0], self.main[1])


def corners(document: dict[str, Any], lap_m: float, kink_deg: float) -> tuple[Corner, ...]:
    """The document's corner elements, each with the distance since the last real corner.

    A corner turning less than `kink_deg` is a kink: it is listed, but the straight
    before the next corner runs through it.
    """
    found = [e for e in document.get("elements", []) if e.get("kind") == "corner"]
    real = [e for e in found if e["turnDeg"] >= kink_deg]
    out = []
    for element in found:
        start = float(element["sRange"][0])
        # Step 1: the end of the last real corner before this one (wrapping round the lap).
        ends = [float(e["sRange"][1]) for e in real if e is not element]
        gaps = [(start - end) % lap_m for end in ends]
        approach = min(gaps) if gaps else lap_m
        out.append(
            Corner(
                start,
                float(element["sRange"][1]),
                float(element["turnDeg"]),
                str(element["direction"]),
                float(approach),
            )
        )
    return tuple(out)


def track_from(
    document: dict[str, Any], s: np.ndarray, edges: np.ndarray, kink_deg: float
) -> Track:
    """The track for the document and the built road's edges.

    `edges` is (n, 2, 2): per row the right then left edge point, plan x, z.
    """
    # Step 1: lap and corners from the document.
    closed = bool(document["meta"]["closed"])
    lap = float(document["meta"].get("lapLengthM", s[-1]))
    right, left = edges[:, 0], edges[:, 1]
    found = corners(document, lap, kink_deg)
    # Step 2: start line and pit side, then the straight holding the start.
    middle = (left + right) / 2.0
    start_s = start_distance(document, s, middle)
    pit = pit_side(document, left, right)
    main = main_straight(document, start_s, lap)
    return Track(s, left, right, lap, closed, found, start_s, pit, main)


def start_distance(document: dict[str, Any], s: np.ndarray, middle: np.ndarray) -> float:
    """Distance of the start line (timing gate 0), or 0 when the document has none."""
    gates = [g for g in document.get("timing", {}).get("gates", []) if g.get("index") == 0]
    if not gates:
        return 0.0
    gate = gates[0]
    centre = (np.asarray(gate["left"])[[0, 2]] + np.asarray(gate["right"])[[0, 2]]) / 2.0
    return float(s[int(np.argmin(np.linalg.norm(middle - centre, axis=1)))])


def pit_side(document: dict[str, Any], left: np.ndarray, right: np.ndarray) -> str:
    """The side most pit lane points are nearer to, or DEFAULT_PIT_SIDE with no pit lane."""
    path = document.get("pitLane", {}).get("path", [])
    if not path:
        return DEFAULT_PIT_SIDE
    points = np.array([p["p"] for p in path], dtype=np.float64)[:, [0, 2]]
    to_left = np.min(np.linalg.norm(points[:, None] - left[None], axis=2), axis=1)
    to_right = np.min(np.linalg.norm(points[:, None] - right[None], axis=2), axis=1)
    return LEFT if int(np.sum(to_left < to_right)) * 2 > len(points) else RIGHT


def main_straight(document: dict[str, Any], start_s: float, lap_m: float) -> tuple[float, float]:
    """The range of the straight element holding the start line; the start alone when none."""
    for element in document.get("elements", []):
        low, high = (float(v) for v in element["sRange"])
        inside = (start_s - low) % lap_m <= (high - low) % lap_m
        if element.get("kind") == "straight" and inside:
            return low, high
    return start_s, start_s
