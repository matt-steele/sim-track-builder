"""Where the road's painted lines go: stripes in road places, from the document.

A stripe is a rectangle of paint in the road's own coordinates: `s` along the lap
and `x` across from the right edge (or from the left edge, so a line keeps its
distance from that edge as the width changes). The layout follows the editor's own
marks and the document's racing furniture:

- edge lines: a solid white line just inside each road edge, as wide as the
  editor's MARKS lines (15 cm on Cholla r2);
- pit junctions: where the pit lane's surface meets a road edge (its entry and its
  exit), that edge's line becomes a broader dashed blend line;
- start/finish line: a white bar across the road at timing gate 0, where AC times
  the lap;
- grid boxes: a bracket in front of each grid slot (a bar across the car's width
  with short arms back towards it), and the rubber two rear tyres leave at a launch.

`wear_lines` draws the stripes into the wear maps and wears them.
"""

from __future__ import annotations

from dataclasses import dataclass
from typing import Any

import numpy as np

from stb_plus.build.kn5_road import continuous_s
from stb_plus.build.road import RoadGrid

EDGE_LINE_WIDTH_M = 0.15
"""Width of an edge line (the editor's MARKS lines on Cholla r2)."""
BLEND_LINE_WIDTH_M = 0.3
"""Width of the dashed line where the pit lane joins the road."""
BLEND_DASH_M = (1.0, 1.0)
"""Paint and gap lengths of the dashed blend line."""
PIT_TOUCH_M = 0.5
"""The pit lane meets a road edge where its surface comes this close to it."""
PIT_RISE_M = 1.0
"""...and is at most this far above or below the road there (not a bridge over it)."""
START_LINE_WIDTH_M = 0.3
"""Width of the start/finish line, along the road."""
GRID_BAR = (2.2, 0.15)
"""Grid box front bar: width across the road and thickness along it."""
GRID_ARM = (1.0, 0.15)
"""Grid box arms: length back towards the car and width."""
GRID_FRONT_M = 2.6
"""How far ahead of the slot point (the car's middle) the front bar sits."""
LAUNCH = (1.6, 5.0, 0.8, 0.22)
"""Launch rubber: rear axle behind the slot point, streak length, half the car's
track, and tyre width (metres)."""
FULL_WIDTH = float("inf")
"""Stripe end that reaches the far edge, whatever the width there."""
LENGTH_FLOOR = 1e-9
"""Lengths below this count as zero (repeated rows)."""
BLOCK = 512
"""Points per batch in the nearest-row search, so memory stays small."""


@dataclass(frozen=True)
class Stripe:
    """A rectangle of paint: `s0` to `s1` along, `x0` to `x1` across (metres).

    `x` is measured from the right edge, or from the left edge when `from_left`.
    `dash` (paint, gap) breaks the stripe along `s`, starting with paint at `s0`.
    """

    s0: float
    s1: float
    x0: float
    x1: float
    from_left: bool = False
    dash: tuple[float, float] | None = None


@dataclass(frozen=True)
class Launch:
    """A rear tyre's launch rubber: its `stripe`, darkest at `rear` and fading away from it."""

    stripe: Stripe
    rear: float


@dataclass(frozen=True)
class Markings:
    """Every stripe of the lap, the launch rubber streaks, and the lap length (0 if open)."""

    stripes: tuple[Stripe, ...]
    launches: tuple[Launch, ...]
    lap_m: float


@dataclass(frozen=True)
class RoadFrame:
    """Per road row (plus a closing row on a lap): distance, middle, right edge, axes."""

    s: np.ndarray
    centre: np.ndarray
    right: np.ndarray
    across: np.ndarray
    forward: np.ndarray
    width: np.ndarray

    def places(self, points: np.ndarray) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
        """(s, x, rise) of each of `points` (n, 3), in metres.

        `s` is along the lap, `x` across from the right edge and `rise` the height
        above the row's line across the road.

        Each point takes the nearest row in 3D (so a bridge never borrows the road
        under it), then its offset along and across that row.
        """
        points = np.asarray(points, dtype=np.float64).reshape(-1, 3)
        nearest = np.empty(len(points), dtype=np.int64)
        for start in range(0, len(points), BLOCK):
            chunk = points[start : start + BLOCK]
            gaps = np.sum((chunk[:, None, :] - self.centre[None, :, :]) ** 2, axis=2)
            nearest[start : start + BLOCK] = np.argmin(gaps, axis=1)
        offset = points - self.centre[nearest]
        s = self.s[nearest] + np.sum(offset * self.forward[nearest], axis=1)
        x = np.sum((points - self.right[nearest]) * self.across[nearest], axis=1)
        under = self.right[nearest] + self.across[nearest] * x[:, None]
        return s, x, points[:, 1] - under[:, 1]


def road_frame(grid: RoadGrid) -> RoadFrame:
    """The frame of the conformed `grid`: each row's distance, middle, edge and axes."""
    rows = np.arange(grid.shape[0])
    if grid.closed:
        rows = np.r_[rows, 0]
    s = continuous_s(grid, rows)
    centre = grid.positions[rows, grid.shape[1] // 2]
    right, left = grid.positions[rows, 0], grid.positions[rows, -1]
    width = np.linalg.norm(left - right, axis=1)
    across = (left - right) / np.maximum(width, LENGTH_FLOOR)[:, None]
    # why: np.gradient on a lap's closing row (row 0 again) still steps forward.
    forward = np.gradient(centre, axis=0)
    forward /= np.maximum(np.linalg.norm(forward, axis=1), LENGTH_FLOOR)[:, None]
    return RoadFrame(s, centre, right, across, forward, width)


def road_markings(document: dict[str, Any], grid: RoadGrid) -> Markings:
    """The painted lines of `document` on its conformed road `grid`."""
    # Step 1: the frame that turns document points into road places.
    frame = road_frame(grid)
    lap = float(frame.s[-1]) if grid.closed else 0.0
    start, end = float(frame.s[0]), float(frame.s[-1])
    # Step 2: edge lines, dashed where the pit lane joins, then the start line and grid.
    joins = pit_joins(document.get("pitLane"), frame)
    stripes = edge_lines((start, end), joins)
    stripes += start_line(document.get("timing"), frame)
    boxes, launches = grid_boxes(document.get("grid"), frame)
    return Markings(tuple(stripes + boxes), tuple(launches), lap)


def edge_lines(
    span: tuple[float, float], joins: dict[bool, list[tuple[float, float]]]
) -> list[Stripe]:
    """Both edge lines over `span`, solid except over each side's pit `joins` (dashed).

    `joins` maps `from_left` to that side's (start, end) stretches, sorted.
    """
    stripes = []
    for from_left in (False, True):
        cursor = span[0]
        for a, b in joins.get(from_left, []):
            if a > cursor:
                stripes.append(Stripe(cursor, a, 0.0, EDGE_LINE_WIDTH_M, from_left))
            stripes.append(Stripe(a, b, 0.0, BLEND_LINE_WIDTH_M, from_left, BLEND_DASH_M))
            cursor = max(cursor, b)
        if cursor < span[1]:
            stripes.append(Stripe(cursor, span[1], 0.0, EDGE_LINE_WIDTH_M, from_left))
    return stripes


def pit_joins(
    pit: dict[str, Any] | None, frame: RoadFrame
) -> dict[bool, list[tuple[float, float]]]:
    """Stretches where the pit lane's surface meets a road edge, per side (`from_left`)."""
    if not pit or not pit.get("path"):
        return {}
    path = pit["path"]
    s, x, rise = frame.places(np.array([p["p"] for p in path]))
    half = np.array([max(p["halfWidthLeft"], p["halfWidthRight"]) for p in path])
    width = np.interp(s, frame.s, frame.width)
    # Gap from the pit lane's near side to each road edge (negative: it overlaps).
    gaps = {False: -x - half, True: x - width - half}
    out: dict[bool, list[tuple[float, float]]] = {}
    for from_left, gap in gaps.items():
        touching = (gap <= PIT_TOUCH_M) & (gap >= -half * 2.0) & (np.abs(rise) <= PIT_RISE_M)
        runs = np.flatnonzero(np.diff(np.r_[0, touching.astype(np.int8), 0]))
        stretches = [
            (float(s[a:b].min()), float(s[a:b].max()))
            for a, b in zip(runs[::2], runs[1::2], strict=True)
        ]
        out[from_left] = sorted(stretch for stretch in stretches if stretch[1] > stretch[0])
    return out


def start_line(timing: dict[str, Any] | None, frame: RoadFrame) -> list[Stripe]:
    """The start/finish bar across the road at timing gate 0 (none without one)."""
    gates = [g for g in (timing or {}).get("gates", []) if g.get("index") == 0]
    if not gates:
        return []
    middle = (np.asarray(gates[0]["left"]) + np.asarray(gates[0]["right"])) / 2.0
    s, _, _ = frame.places(middle[None, :])
    half = START_LINE_WIDTH_M / 2.0
    return [Stripe(float(s[0]) - half, float(s[0]) + half, 0.0, FULL_WIDTH)]


def grid_boxes(grid: dict[str, Any] | None, frame: RoadFrame) -> tuple[list[Stripe], list[Launch]]:
    """(box stripes, launch streaks) for each grid slot: a bracket ahead, rubber behind."""
    slots = (grid or {}).get("slots", [])
    if not slots:
        return [], []
    s, x, _ = frame.places(np.array([slot["p"] for slot in slots]))
    boxes: list[Stripe] = []
    launches: list[Launch] = []
    for slot, along, across in zip(slots, s, x, strict=True):
        # why: a slot facing against the lap puts its bracket at smaller s.
        row = int(np.argmin(np.abs(frame.s - along)))
        sign = 1.0 if float(np.dot(slot["forward"], frame.forward[row])) >= 0.0 else -1.0
        boxes += box_stripes(float(along), float(across), sign)
        launches += launch_stripes(float(along), float(across), sign)
    return boxes, launches


def box_stripes(s: float, x: float, sign: float) -> list[Stripe]:
    """The three stripes of one grid box for a slot at (s, x) facing `sign` along the lap."""
    (bar_w, bar_t), (arm_l, arm_w) = GRID_BAR, GRID_ARM
    front = s + sign * GRID_FRONT_M
    back = front - sign * arm_l
    lo, hi = x - bar_w / 2.0, x + bar_w / 2.0
    bar = Stripe(front - bar_t / 2.0, front + bar_t / 2.0, lo, hi)
    near, far = min(back, front), max(back, front)
    arms = [Stripe(near, far, a, a + arm_w) for a in (lo, hi - arm_w)]
    return [bar, *arms]


def launch_stripes(s: float, x: float, sign: float) -> list[Launch]:
    """The two rear tyres' launch streaks of a slot at (s, x), facing `sign` along the lap."""
    axle, length, half_track, tyre = LAUNCH
    rear = s - sign * axle
    near, far = min(rear, rear + sign * length), max(rear, rear + sign * length)
    return [
        Launch(Stripe(near, far, x + side - tyre / 2.0, x + side + tyre / 2.0), rear)
        for side in (-half_track, half_track)
    ]
