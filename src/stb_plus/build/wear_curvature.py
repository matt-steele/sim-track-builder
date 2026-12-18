"""The last source of the wear's loads: a racing line guessed from the road's curvature.

FR-35 and FR-40: the rubber follows the editor's measured g-loads (`racingLine`), else
the AI line's shape and speed, else this. A road with neither still gets load-driven
rubber: a line down the middle of the road, with the speed a car could carry at each
place. Corners cap the speed by grip (v squared times curvature no more than
`GRIP_G`), and the speed between them rises and falls no faster than a car
accelerates and brakes. The result is an AI line the wear reads like the editor's.
"""

from __future__ import annotations

from typing import Literal

import numpy as np

from stb_plus.build.road import RoadGrid
from stb_plus.core import AiLine

GRAVITY = 9.81
"""m/s^2."""
GRIP_G = 1.3
"""Lateral g a car pulls at the limit of grip in a corner."""
TOP_SPEED_MPS = 70.0
"""Speed on the longest straights."""
ACCEL_G = 0.5
"""How fast the guessed car gains speed out of a corner, g."""
BRAKE_G = 1.2
"""How fast it sheds speed into one, g."""
CURVE_WINDOW_M = 20.0
"""Metres of road the curvature is averaged over (the road's rows are short and noisy)."""
DETAIL_FLOATS = 18
"""Floats per AI detail record; slot 0 is the speed (`stb_plus.core.ai`)."""
LENGTH_FLOOR = 1e-9
"""Distances below this count as zero."""
BEND_FLOOR = 1e-6
"""Curvature (1/m) below this counts as straight: the grip limit is then beyond top speed."""
HORIZONTAL = (0, 2)
"""The kn5 frame's ground axes (x, z); +Y is up."""


def curvature_line(grid: RoadGrid) -> AiLine:
    """A racing line down the middle of the conformed `grid`, with a grip-limited speed."""
    middles = grid.positions[:, grid.shape[1] // 2]
    steps = _steps(middles, grid.closed)
    along = np.r_[0.0, np.cumsum(steps)[:-1]]
    speed = speed_profile(curvature(middles, steps, grid.closed), steps, grid.closed)
    detail = np.zeros((len(middles), DETAIL_FLOATS))
    detail[:, 0] = speed
    return AiLine(middles.copy(), along, detail)


def _steps(points: np.ndarray, closed: bool) -> np.ndarray:
    """Ground distance from each point to the next (an open road's last repeats the one before)."""
    flat = points[:, HORIZONTAL]
    ahead = np.roll(flat, -1, axis=0) - flat if closed else np.diff(flat, axis=0)
    lengths = np.linalg.norm(ahead, axis=1)
    if not closed:
        lengths = np.r_[lengths, lengths[-1:]]
    return np.asarray(np.maximum(lengths, LENGTH_FLOOR))


def curvature(points: np.ndarray, steps: np.ndarray, closed: bool) -> np.ndarray:
    """Unsigned curvature (1/m) at each point, averaged over `CURVE_WINDOW_M` of road."""
    # Step 1: heading change from each point to the next, wrapped to a half turn. A
    # repeated point has no heading of its own: it keeps the last real one.
    flat = points[:, HORIZONTAL]
    ahead = np.roll(flat, -1, axis=0) - flat
    if not closed:
        # why: an open road's last point has no next one; it keeps the step before.
        ahead[-1] = ahead[-2]
    heading = held_heading(ahead, closed)
    turn = np.diff(heading, append=heading[:1] if closed else heading[-1:])
    turn = (turn + np.pi) % (2.0 * np.pi) - np.pi
    # Step 2: the turn summed over the window, divided by the road it spans.
    window = max(1, round(CURVE_WINDOW_M / float(np.median(steps)))) | 1
    kernel = np.ones(window)
    mode: Literal["wrap", "edge"] = "wrap" if closed else "edge"
    turned = np.convolve(np.pad(turn, window // 2, mode=mode), kernel, mode="valid")
    spanned = np.convolve(np.pad(steps, window // 2, mode=mode), kernel, mode="valid")
    return np.asarray(np.abs(turned) / spanned)


def held_heading(ahead: np.ndarray, closed: bool) -> np.ndarray:
    """The ground heading of each step `ahead` (n, 2); a step under `LENGTH_FLOOR` keeps the last.

    On a lap the steps before the first real one keep the last real step's heading;
    on an open road they take the first real one. No real step at all: heading 0.
    """
    real = np.linalg.norm(ahead, axis=1) > LENGTH_FLOOR
    if not real.any():
        return np.zeros(len(ahead))
    heading = np.arctan2(ahead[:, 1], ahead[:, 0])
    # The index of the last real step at or before each step (-1 before the first).
    last = np.maximum.accumulate(np.where(real, np.arange(len(ahead)), -1))
    fallback = int(np.flatnonzero(real)[-1 if closed else 0])
    return np.asarray(heading[np.where(last < 0, fallback, last)])


def speed_profile(bend: np.ndarray, steps: np.ndarray, closed: bool) -> np.ndarray:
    """Speed (m/s) at each point: grip-limited in corners, accelerating and braking between.

    A lap is swept twice each way, so a corner near the start line limits the speed
    before it at the end of the lap.
    """
    limit = np.minimum(TOP_SPEED_MPS, np.sqrt(GRIP_G * GRAVITY / np.maximum(bend, BEND_FLOOR)))
    speed = limit.copy()
    count = len(speed)
    sweeps = 2 if closed else 1
    for _ in range(sweeps):
        for i in range(count if closed else count - 1):
            nxt = (i + 1) % count
            reach = np.sqrt(speed[i] ** 2 + 2.0 * ACCEL_G * GRAVITY * steps[i])
            speed[nxt] = min(speed[nxt], reach)
    for _ in range(sweeps):
        for i in range(count - 1, 0 if not closed else -1, -1):
            before = (i - 1) % count
            reach = np.sqrt(speed[i] ** 2 + 2.0 * BRAKE_G * GRAVITY * steps[before])
            speed[before] = min(speed[before], reach)
    return np.asarray(speed)
