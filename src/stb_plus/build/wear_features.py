"""The one-off features of a worn road, placed along the lap: lists, not pixels.

Patch repairs, sealed and open transverse cracks, paving seams, and the tyre marks of
braking zones (lock-ups) and corner exits (wheelspin) are each a small record placed
by distance along the lap. Placement draws from `wear_noise.hash_unit`, never from a
random generator, so the same road always gets the same features on any platform.
Spacings are exponential around a mean, like real defects; braking and exit marks are
placed only where the racing line's loads (`wear_track`) say cars brake or spin up.
"""

from __future__ import annotations

from dataclasses import dataclass

import numpy as np

from stb_plus.build.wear_noise import hash_unit
from stb_plus.build.wear_track import WearTrack

SEEDS = {"patch": 11, "crack": 23, "seam": 37, "brake": 41, "exit": 53}
"""Hash seed per feature kind, so each kind is placed independently."""
PATCH_SPACING_M = 110.0
"""Mean lap distance between patch repairs."""
PATCH_LENGTH_M = (2.0, 9.0)
"""Shortest and longest patch, along the road."""
PATCH_WIDTH_M = (1.2, 4.5)
"""Narrowest and widest patch, across the road."""
PATCH_TONE = (0.86, 1.08)
"""Darkest (fresh) and lightest (old, oxidised) patch, as a colour multiplier."""
CRACK_SPACING_M = 22.0
"""Mean lap distance between transverse cracks."""
CRACK_SPAN = (0.25, 1.0)
"""Shortest and longest crack, as a share of the road width."""
CRACK_SEALED_SHARE = 0.75
"""Share of cracks that have been sealed (black overband)."""
SEAM_SPACING_M = 160.0
"""Mean lap distance between transverse paving seams (one day's paving)."""
BRAKE_MARK_G = 0.7
"""Braking above this many g lays lock-up marks (the editor's wear threshold)."""
EXIT_MARK_G = 0.4
"""Accelerating above this many g lays wheelspin marks (the editor's threshold)."""
BRAKE_MARKS = (3, 6)
"""Fewest and most lock-up marks per braking zone."""
BRAKE_MARK_LENGTH_M = (8.0, 32.0)
"""Shortest and longest lock-up mark."""
EXIT_MARK_LENGTH_M = (4.0, 14.0)
"""Shortest and longest wheelspin mark."""
WHEEL_OFFSET_M = 0.8
"""Half a car's track: a tyre runs this far either side of the racing line."""
EXIT_DRIFT_M = 0.6
"""How far a wheelspin mark drifts towards the outside of the corner over its length."""
MARK_STRENGTH = {"brake": (0.35, 0.8), "exit": (0.25, 0.55)}
"""Weakest and strongest mark of each kind (share of full darkening)."""
DRAWS_PER_FEATURE = 6
"""Hash values each feature consumes (position, size, tone, ...)."""


@dataclass(frozen=True)
class Patch:
    """A patch repair: from `s0` to `s1` along, `x0` to `x1` from the right edge (metres)."""

    s0: float
    s1: float
    x0: float
    x1: float
    tone: float


@dataclass(frozen=True)
class Crack:
    """A transverse crack at `s`, from `x0` to `x1` across; `seed` shapes its meander."""

    s: float
    x0: float
    x1: float
    sealed: bool
    seed: int


@dataclass(frozen=True)
class Mark:
    """A tyre mark from `s0` to `s1`, `offset0` to `offset1` metres left of the line."""

    s0: float
    s1: float
    offset0: float
    offset1: float
    strength: float


@dataclass(frozen=True)
class Features:
    """Every one-off feature of the lap, each list sorted by distance along."""

    patches: tuple[Patch, ...]
    cracks: tuple[Crack, ...]
    seams: tuple[float, ...]
    marks: tuple[Mark, ...]


def draws(index: int, seed: int) -> np.ndarray:
    """`DRAWS_PER_FEATURE` fixed values in [0, 1] for feature `index` of a kind."""
    j = np.arange(DRAWS_PER_FEATURE)
    return hash_unit(np.full(DRAWS_PER_FEATURE, index), j, seed)


def spaced(start: float, end: float, mean_m: float, seed: int) -> list[tuple[float, np.ndarray]]:
    """Places along [start, end) with exponential gaps of mean `mean_m`, each with its draws."""
    out: list[tuple[float, np.ndarray]] = []
    s = start
    while True:
        values = draws(len(out), seed)
        # why: 1 - u is in (0, 1], so the log is finite; the gap is at least a metre.
        s += max(1.0, -mean_m * float(np.log(1.0 - values[0] * 0.999)))
        if s >= end:
            return out
        out.append((s, values))


def lerp(span: tuple[float, float], t: float) -> float:
    """The value `t` of the way from span[0] to span[1]."""
    return span[0] + (span[1] - span[0]) * t


def wear_features(track: WearTrack) -> Features:
    """Every feature for the lap of `track`."""
    end = float(track.s[-1])
    width = float(np.median(track.width))
    patches = []
    for s, u in spaced(float(track.s[0]), end, PATCH_SPACING_M, SEEDS["patch"]):
        across = min(lerp(PATCH_WIDTH_M, u[2]), width)
        x0 = (width - across) * u[3]
        length = lerp(PATCH_LENGTH_M, u[1])
        patches.append(Patch(s, min(s + length, end), x0, x0 + across, lerp(PATCH_TONE, u[4])))
    cracks = []
    for index, (s, u) in enumerate(spaced(float(track.s[0]), end, CRACK_SPACING_M, SEEDS["crack"])):
        span = lerp(CRACK_SPAN, u[1]) * width
        x0 = (width - span) * u[2]
        cracks.append(Crack(s, x0, x0 + span, bool(u[3] < CRACK_SEALED_SHARE), index))
    seams = tuple(s for s, _ in spaced(float(track.s[0]), end, SEAM_SPACING_M, SEEDS["seam"]))
    marks = sorted(braking_marks(track) + exit_marks(track), key=lambda m: m.s0)
    return Features(tuple(patches), tuple(cracks), seams, tuple(marks))


def zones(s: np.ndarray, active: np.ndarray) -> list[tuple[float, float]]:
    """The (start, end) distances of each run of rows where `active` holds."""
    edges = np.flatnonzero(np.diff(np.r_[0, active.astype(np.int8), 0]))
    return [
        (float(s[a]), float(s[min(b, len(s) - 1)]))
        for a, b in zip(edges[::2], edges[1::2], strict=True)
    ]


def braking_marks(track: WearTrack) -> list[Mark]:
    """Lock-up marks in each braking zone: single tyres, mostly in the zone's second half."""
    marks = []
    for number, (start, end) in enumerate(zones(track.s, track.braking_g > BRAKE_MARK_G)):
        u = draws(number, SEEDS["brake"])
        count = int(lerp(BRAKE_MARKS, u[0]) + 0.5)
        for index in range(count):
            v = draws(number * 100 + index, SEEDS["brake"] + 1)
            length = min(lerp(BRAKE_MARK_LENGTH_M, v[0]), end - start)
            # A lock-up ends near the turn-in point; it starts up to half the zone earlier.
            stop = end - (end - start) * 0.5 * v[1]
            side = WHEEL_OFFSET_M if v[2] < 0.5 else -WHEEL_OFFSET_M
            offset = side + (v[3] - 0.5) * 0.4
            strength = lerp(MARK_STRENGTH["brake"], v[4])
            marks.append(Mark(max(start, stop - length), stop, offset, offset, strength))
    return marks


def exit_marks(track: WearTrack) -> list[Mark]:
    """Wheelspin pairs at the start of each hard acceleration zone, drifting wide."""
    marks = []
    for number, (start, end) in enumerate(zones(track.s, track.accel_g > EXIT_MARK_G)):
        u = draws(number, SEEDS["exit"])
        length = min(lerp(EXIT_MARK_LENGTH_M, u[0]), end - start)
        # why: the outside of a left turn is to the right, which is a negative offset.
        outward = -float(track.at(np.array([start]), track.turn)[0]) * EXIT_DRIFT_M
        strength = lerp(MARK_STRENGTH["exit"], u[1])
        for side in (-WHEEL_OFFSET_M, WHEEL_OFFSET_M):
            marks.append(Mark(start, start + length, side, side + outward, strength))
    return marks
