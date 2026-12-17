"""Where the cars drive and how hard, per road row: the input of the wear layers.

The AI line (`ai/fast_lane.ai`) is the racing line the editor wrote; its detail block
carries the target speed at every point. Each road row takes the nearest point of the
line, and from the line's shape and speed the row gets the g the cars pull there:
cornering (v squared times curvature), braking and accelerating (v dv/ds). Loads are
averaged over `SMOOTH_WINDOW_M` of lap so the wear fades in and out over a corner.

Without an AI line (or with no speeds in it) the line runs down the middle and the
loads are zero: the road still gets its base rubber, cracks and patches.
"""

from __future__ import annotations

from dataclasses import dataclass

import numpy as np

from stb_plus.build.kn5_road import continuous_s
from stb_plus.build.road import RoadGrid
from stb_plus.build.wear_loads import BRAKE_REF_SPEED, LoadField, brake_zone, with_loads
from stb_plus.core import AiLine

GRAVITY = 9.81
"""m/s^2, to turn accelerations into g."""
SMOOTH_WINDOW_M = 30.0
"""Metres of lap each load is averaged over."""
LENGTH_FLOOR = 1e-9
"""Distances below this count as zero (repeated points)."""
HORIZONTAL = (0, 2)
"""The kn5 frame's ground axes (x, z); +Y is up."""


@dataclass(frozen=True)
class WearTrack:
    """Per road row (plus one closing row on a lap): the lap, the road and the line.

    `s` rises along the lap (metres); `width` is the road across (metres, right edge
    to left); `line` is the racing line's distance from the right edge; the g values
    are never negative; `speed` is the line's speed (m/s); `turn` is +1 where the line
    bends left, -1 right, 0 straight; `lap_m` is the lap length on a closed road, else 0.
    """

    s: np.ndarray
    width: np.ndarray
    line: np.ndarray
    cornering_g: np.ndarray
    braking_g: np.ndarray
    accel_g: np.ndarray
    speed: np.ndarray
    turn: np.ndarray
    lap_m: float
    brake_zone: np.ndarray | None = None

    def braking_zone(self) -> np.ndarray:
        """Braking g blurred by the spread of braking points (the raw g if none was made)."""
        return self.braking_g if self.brake_zone is None else self.brake_zone

    def at(self, s: np.ndarray, values: np.ndarray) -> np.ndarray:
        """One of this track's per-row `values` interpolated at distances `s`."""
        return np.asarray(np.interp(s, self.s, values))


def wear_track(grid: RoadGrid, line: AiLine | None, loads: LoadField | None = None) -> WearTrack:
    """The wear track of the conformed `grid`, driven along `line` (or the middle).

    The loads are estimated from `line`; a measured `loads` field replaces them.
    """
    track = estimated_track(grid, line)
    if loads is None:
        return track
    nearest = None
    if loads.positions is not None:
        nearest = nearest_points(row_middles(grid), loads.positions)
    return with_loads(track, loads, nearest)


def row_middles(grid: RoadGrid) -> np.ndarray:
    """The middle of each road row (plus the closing row on a lap), matching `WearTrack.s`."""
    rows = np.arange(grid.shape[0])
    if grid.closed:
        rows = np.r_[rows, 0]
    return np.asarray(grid.positions[rows, grid.shape[1] // 2])


def estimated_track(grid: RoadGrid, line: AiLine | None) -> WearTrack:
    """The wear track with loads estimated from the racing line's shape and speed."""
    # Step 1: each row's s on the lap, its edges and width; a lap repeats row 0 at the end.
    rows = np.arange(grid.shape[0])
    if grid.closed:
        rows = np.r_[rows, 0]
    s = continuous_s(grid, rows)
    right = grid.positions[rows, 0]
    left = grid.positions[rows, -1]
    width = np.linalg.norm(left - right, axis=1)
    zeros = np.zeros_like(s)
    lap = float(s[-1]) if grid.closed else 0.0
    if line is None or len(line.positions) < 3 or not np.any(line.speed > 0):
        return WearTrack(s, width, width / 2.0, zeros, zeros, zeros, zeros, zeros, lap)
    # Step 2: the nearest line point to each row's middle, and the line across there.
    nearest = nearest_points(grid.positions[rows, grid.shape[1] // 2], line.positions)
    across = (left - right) / np.maximum(width, LENGTH_FLOOR)[:, None]
    offset = np.sum((line.positions[nearest] - right) * across, axis=1)
    # Step 3: the line's loads, smoothed along it, then read at each row.
    cornering, braking, accel, speed, turn = (
        load[nearest] for load in line_loads(line, grid.closed)
    )
    line_across = np.clip(offset, 0.0, width)
    zone = brake_zone(s, braking * speed / BRAKE_REF_SPEED, lap)
    return WearTrack(s, width, line_across, cornering, braking, accel, speed, turn, lap, zone)


def nearest_points(points: np.ndarray, line: np.ndarray) -> np.ndarray:
    """Index into `line` (m, 3) of the nearest line point to each of `points` (n, 3).

    Measured on the ground plane, in blocks so memory stays small on long laps.
    """
    flat_line = line[:, HORIZONTAL]
    out = np.empty(len(points), dtype=np.int64)
    block = 512
    for start in range(0, len(points), block):
        chunk = points[start : start + block][:, HORIZONTAL]
        gaps = np.sum((chunk[:, None, :] - flat_line[None, :, :]) ** 2, axis=2)
        out[start : start + block] = np.argmin(gaps, axis=1)
    return out


def line_loads(line: AiLine, closed: bool) -> tuple[np.ndarray, ...]:
    """(cornering g, braking g, accel g, speed, turn sign) at each line point, smoothed.

    Curvature is the turn of the ground-plane heading per metre; braking and
    accelerating come from v dv/ds.
    """
    # Step 1: each point's step to the next on the ground; an open line's last point
    # reuses the step before it (a zero step would have no heading).
    flat = line.positions[:, HORIZONTAL]
    if closed:
        steps = np.roll(flat, -1, axis=0) - flat
    else:
        steps = np.diff(flat, axis=0)
        steps = np.r_[steps, steps[-1:]]
    lengths = np.maximum(np.linalg.norm(steps, axis=1), LENGTH_FLOOR)
    heading = np.arctan2(steps[:, 1], steps[:, 0])
    # Step 2: the real distance each central difference spans (one step at an open
    # end), then signed curvature (heading change per metre, wrapped to a half turn)
    # and speed change per metre.
    along = np.r_[0.0, np.cumsum(lengths)[:-1]]
    span = np.r_[lengths[-1:], lengths[:-1]] + lengths if closed else _central(along, closed)
    span = np.maximum(span, LENGTH_FLOOR)
    turn = (_central(heading, closed) + np.pi) % (2.0 * np.pi) - np.pi
    turn_rate = turn / span
    speed = np.maximum(line.speed, 0.0)
    dv = _central(speed, closed) / span
    # Step 3: loads in g, smoothed over the window.
    window = max(1, round(SMOOTH_WINDOW_M / float(np.median(lengths))))
    cornering = smoothed(speed**2 * np.abs(turn_rate) / GRAVITY, window, closed)
    longitudinal = smoothed(speed * dv / GRAVITY, window, closed)
    # why: the ground frame is x and z with +Y up, so a positive heading rate turns right.
    turn = -np.sign(smoothed(turn_rate, window, closed))
    braking, accel = np.maximum(-longitudinal, 0.0), np.maximum(longitudinal, 0.0)
    return cornering, braking, accel, smoothed(speed, window, closed), turn


def smoothed(values: np.ndarray, window: int, closed: bool) -> np.ndarray:
    """`values` averaged over `window` neighbouring points (wrapping on a lap)."""
    if window <= 1:
        return values
    kernel = np.ones(window) / window
    if closed:
        padded = np.r_[values[-window:], values, values[:window]]
        return np.asarray(np.convolve(padded, kernel, mode="same")[window:-window])
    padded = np.r_[np.full(window, values[0]), values, np.full(window, values[-1])]
    return np.asarray(np.convolve(padded, kernel, mode="same")[window:-window])


def _central(values: np.ndarray, closed: bool) -> np.ndarray:
    """Next minus previous value at each point (one-sided at the ends of an open line)."""
    if closed:
        diff = np.roll(values, -1) - np.roll(values, 1)
        return np.asarray(diff)
    padded = np.r_[values[0], values, values[-1]]
    return np.asarray(padded[2:] - padded[:-2])
