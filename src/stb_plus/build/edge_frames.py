"""Stations along a kerb or wall: where its cross-sections go, built on the road's own rows.

An edge element (a kerb or a wall) covers a stretch `sRange` of the centreline. Its
cross-sections sit on every centreline sample inside that stretch, the same rows the
road grid uses, plus one interpolated station at each end. Each station records the
sample row it starts from and a fraction towards the next row, so any per-row value
(a centre point, a road edge vertex) is taken at the station by one shared
expression, `at_stations`. On a whole row the fraction is exactly 0 and the value is
the row's own, bit for bit: that is what lets a kerb share the road edge's vertices.

On a closed lap a stretch may run past the start line (`sRange[1] < sRange[0]`); its
distances then keep growing past the lap length, so they never step back. A stretch of
zero length on a closed lap means nothing, never the whole lap.
"""

from __future__ import annotations

from dataclasses import dataclass
from typing import Any

import numpy as np

from stb_plus.build.road import UP, left_vector

SNAP_M = 1e-3
"""An end closer than this to a sample row uses the row itself (no sliver quad)."""
SIDES = ("left", "right")
"""The two sides an edge element may be on."""


@dataclass(frozen=True)
class Track:
    """The centreline as arrays, one entry per sample (the road grid's rows)."""

    s: np.ndarray
    points: np.ndarray
    left: np.ndarray
    half_widths: dict[str, np.ndarray]
    closed: bool
    lap_m: float

    @property
    def count(self) -> int:
        """Number of samples (road grid rows)."""
        return len(self.s)


@dataclass(frozen=True)
class Stations:
    """Where one element's cross-sections go: row, fraction and distance of each.

    `row[i]` is a sample index and `fraction[i]` in [0, 1) the share of the way to the
    next sample (row 0 after the last on a closed lap); `s` is the distance along,
    increasing even across the start line.
    """

    row: np.ndarray
    fraction: np.ndarray
    s: np.ndarray

    def __len__(self) -> int:
        """Number of stations."""
        return len(self.row)


def track_of(document: dict[str, Any]) -> Track:
    """The document's centreline as a `Track`."""
    samples = document["centreline"]["samples"]
    s = np.array([sample["s"] for sample in samples], dtype=np.float64)
    points = np.array([sample["p"] for sample in samples], dtype=np.float64)
    left = np.array([left_vector(sample) for sample in samples])
    widths = {
        "left": np.array([sample["halfWidthLeft"] for sample in samples], dtype=np.float64),
        "right": np.array([sample["halfWidthRight"] for sample in samples], dtype=np.float64),
    }
    meta = document["meta"]
    lap = float(meta.get("lapLengthM", s[-1]))
    return Track(s, points, left, widths, bool(meta["closed"]), lap)


def stations(track: Track, s_range: tuple[float, float]) -> Stations:
    """The stations of an element covering `s_range` on `track`.

    Fewer than two stations come back when the stretch is empty (zero length, or
    wholly off the end of an open track); callers build nothing then.
    """
    # Step 1: the samples as one increasing run; a closed lap is laid out twice so a
    # stretch across the start line reads straight on.
    start, end = _stretch(track, s_range)
    s_run = np.r_[track.s, track.s + track.lap_m] if track.closed else track.s
    rows = np.arange(len(s_run)) % track.count
    if end - start < SNAP_M:
        return Stations(np.zeros(0, np.int64), np.zeros(0), np.zeros(0))
    # Step 2: whole rows strictly inside, plus the two ends (snapped onto near rows).
    inside = np.flatnonzero((s_run > start + SNAP_M) & (s_run < end - SNAP_M))
    first, last = _locate(s_run, start), _locate(s_run, end)
    index = np.r_[first[0], inside, last[0]]
    fraction = np.r_[first[1], np.zeros(len(inside)), last[1]]
    s = np.r_[start, s_run[inside], end]
    # why: a snapped end lands on its row exactly, so it takes the row's own distance.
    s[0], s[-1] = _snapped_s(s_run, first, start), _snapped_s(s_run, last, end)
    return Stations(rows[index].astype(np.int64), fraction, s)


def _stretch(track: Track, s_range: tuple[float, float]) -> tuple[float, float]:
    """The stretch as increasing distances: wrapped past the lap, or clipped when open."""
    start, end = float(s_range[0]), float(s_range[1])
    if track.closed:
        start %= track.lap_m
        end %= track.lap_m
        return (start, end + track.lap_m if end < start else end)
    return (max(start, float(track.s[0])), min(end, float(track.s[-1])))


def _locate(s_run: np.ndarray, at: float) -> tuple[int, float]:
    """(run index, fraction to the next) of distance `at`; snapped to a row within SNAP_M."""
    # The run index of the last sample at or before `at`, kept off the very last one.
    index = int(np.clip(np.searchsorted(s_run, at, side="right") - 1, 0, len(s_run) - 2))
    span = s_run[index + 1] - s_run[index]
    fraction = float(np.clip((at - s_run[index]) / span, 0.0, 1.0))
    if (at - s_run[index]) < SNAP_M:
        return (index, 0.0)
    if (s_run[index + 1] - at) < SNAP_M:
        return (index + 1, 0.0)
    return (index, fraction)


def _snapped_s(s_run: np.ndarray, located: tuple[int, float], at: float) -> float:
    """The row's own distance when `located` landed on a row, else `at`."""
    index, fraction = located
    return float(s_run[index]) if fraction == 0.0 else at


def at_stations(values: np.ndarray, where: Stations) -> np.ndarray:
    """Per-row `values` (rows, ...) at each station, by linear interpolation.

    The one expression every builder uses, so a kerb and the road read the same
    number at a shared row: with a fraction of 0 the result is the row's own value.
    """
    count = len(values)
    after = (where.row + 1) % count
    weight = where.fraction.reshape(-1, *([1] * (values.ndim - 1)))
    return np.asarray(values[where.row] * (1.0 - weight) + values[after] * weight)


def frames(track: Track, where: Stations) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
    """(centre points, unit level left vectors, unit level forward vectors) at stations."""
    points = at_stations(track.points, where)
    left = at_stations(track.left, where)
    left[:, 1] = 0.0
    left /= np.linalg.norm(left, axis=1, keepdims=True)
    # Left is UP x forward, so forward is left x UP.
    forward = np.cross(left, UP)
    return points, left, forward


def outward(left: np.ndarray, side: str) -> np.ndarray:
    """Unit vectors pointing away from the road on `side` ("left" or "right").

    Raises ValueError for any other side.
    """
    if side not in SIDES:
        raise ValueError(f"unknown side {side!r}; expected one of {SIDES}")
    return left if side == "left" else -left
