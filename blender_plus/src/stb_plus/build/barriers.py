"""Visual barriers planned on the physics walls: each wall's frame and how it fits (T-120).

Each document wall becomes one frame. Its face runs along the road's rows at the wall's
offset from the road edge (the line the physics wall stands on); the top and foot at
each station come from the physics wall itself (`wall_lines`), so the barrier is exactly
as tall as what the car hits and reaches into the same ground. The parts' meshes come
from the `.blend`'s barrier node groups (`barrier_frames` holds what they are given,
`barrier_reads` takes them back). The check: every station and every mid-chord must lie
within `WALL_FACE_TOLERANCE_M` of a physics wall in plan, and every planned part must be
built by the scene.
"""

from __future__ import annotations

from dataclasses import dataclass
from typing import Any

import numpy as np

from stb_plus.build.barrier_parts import KINDS, PlacedPart, SweptPart, parts_for
from stb_plus.build.edge_frames import Track, at_stations, frames, outward, stations
from stb_plus.build.edge_sweep import station_reach
from stb_plus.build.wall_lines import WallLine, probe

WALL_FACE_TOLERANCE_M = 0.05
"""Furthest a barrier's face may be from its physics wall in plan."""
WALL_SEARCH_M = 0.5
"""A physics wall further than this from a station does not count as found there."""
FALLBACK_DEPTH_M = 0.3
"""With no physics wall found, how far below the centreline the foot goes."""
FREE_REACH_M = 1000.0
"""A station's reach where no bend limits it (finite, for the group's float attribute)."""


@dataclass(frozen=True)
class WallFrame:
    """A wall's stations: distance, face point, level outward and forward, top and foot.

    `reach` is how far outward a section may go at each station before it would cross
    its neighbour's on the inside of a bend (`FREE_REACH_M` where nothing limits it).
    """

    s: np.ndarray
    face: np.ndarray
    out: np.ndarray
    forward: np.ndarray
    top: np.ndarray
    bottom: np.ndarray
    side: str
    reach: np.ndarray


@dataclass(frozen=True)
class BarrierReport:
    """How the barriers fit the physics walls: stations with none found, worst face gap."""

    barriers: int
    skipped: int
    misses: int
    face_max_m: float
    walls: tuple[str, ...]
    tolerance_m: float
    unread: int = 0
    """Planned parts the scene did not build (no read-back): a fault, not an empty stretch."""

    @property
    def passed(self) -> bool:
        """True when every part was built, every station found its wall, faces within tolerance."""
        return self.unread == 0 and self.misses == 0 and self.face_max_m <= self.tolerance_m


@dataclass(frozen=True)
class Fit:
    """What one wall's probes found: misses, worst face distance, physics walls met."""

    misses: int
    face_max_m: float
    walls: frozenset[str]


@dataclass(frozen=True)
class BarrierFrame:
    """One document wall planned: its id, kind, frame and energy diffusion layers."""

    element: str
    kind: str
    frame: WallFrame
    layers: int = 0
    ad: bool = False

    @property
    def parts(self) -> tuple[SweptPart | PlacedPart, ...]:
        """The parts the wall's kind, layers and ad surface are made of."""
        return parts_for(self.kind, self.layers, self.ad)


@dataclass(frozen=True)
class BarrierPlan:
    """The frames of a document's walls and how they fit the physics walls."""

    frames: tuple[BarrierFrame, ...]
    report: BarrierReport


def barrier_plan(walls: list[dict[str, Any]], track: Track, lines: list[WallLine]) -> BarrierPlan:
    """Every document wall's frame and the report of how they fit the physics walls.

    Raises ValueError for a wall kind the schema does not allow, or layers on one that cannot.
    """
    planned: list[BarrierFrame] = []
    total = Fit(0, 0.0, frozenset())
    for wall in walls:
        if wall["kind"] not in KINDS:
            raise ValueError(f"unknown wall kind {wall['kind']!r}; expected one of {sorted(KINDS)}")
        layers, ad = int(wall.get("layers", 0)), bool(wall.get("adSurface", False))
        parts_for(wall["kind"], layers, ad)  # refuses layers a kind cannot have
        framed = wall_frame(wall, track, lines)
        if framed is None:
            continue
        frame, fit = framed
        planned.append(BarrierFrame(wall["id"], wall["kind"], frame, layers, ad))
        walls_met = total.walls | fit.walls
        total = Fit(total.misses + fit.misses, max(total.face_max_m, fit.face_max_m), walls_met)
    report = BarrierReport(
        barriers=len(planned),
        skipped=len(walls) - len(planned),
        misses=total.misses,
        face_max_m=total.face_max_m,
        walls=tuple(sorted(total.walls)),
        tolerance_m=WALL_FACE_TOLERANCE_M,
    )
    return BarrierPlan(tuple(planned), report)


def wall_frame(
    wall: dict[str, Any], track: Track, lines: list[WallLine]
) -> tuple[WallFrame, Fit] | None:
    """A wall's stations with top and foot from the physics; None when its stretch is empty."""
    # Step 1: the face line, `offsetM` beyond the road edge on the wall's side.
    where = stations(track, (wall["sRange"][0], wall["sRange"][1]))
    if len(where) < 2:
        return None
    centre, left, forward = frames(track, where)
    out = outward(left, wall["side"])
    reach = at_stations(track.half_widths[wall["side"]], where) + float(wall["offsetM"])
    face = centre + out * reach[:, None]
    # Step 2: top and foot from the nearest physics wall, at stations and mid-chords.
    found = [probe(lines, float(x), float(z)) for x, _, z in face]
    middles = [probe(lines, float(x), float(z)) for x, _, z in (face[1:] + face[:-1]) / 2.0]
    near = [p for p in found + middles if p is not None and p.distance_m <= WALL_SEARCH_M]
    top = face[:, 1] + float(wall["heightM"])
    bottom = face[:, 1] - FALLBACK_DEPTH_M
    for i, hit in enumerate(found):
        if hit is not None and hit.distance_m <= WALL_SEARCH_M:
            top[i], bottom[i] = hit.top, hit.bottom
    misses = sum(p is None or p.distance_m > WALL_SEARCH_M for p in found)
    worst = max((p.distance_m for p in near), default=0.0)
    fit = Fit(misses, worst, frozenset(p.name for p in near))
    # Step 3: how far a section may reach outward before it folds on a bend.
    limit = np.minimum(station_reach(face, out), FREE_REACH_M)
    frame = WallFrame(where.s, face, out, forward, top, bottom, wall["side"], limit)
    return frame, fit


def keepout_points(plan: BarrierPlan | None) -> np.ndarray:
    """(k, 2) plan points over every planned barrier: its face and its parts' back lines.

    For the scatter and props, which are placed before the scene builds the barriers:
    tyre stacks and fence posts stand behind the physics wall line, so they keep clear
    of how deep the parts reach, at every station and mid-chord.
    """
    if plan is None or not plan.frames:
        return np.zeros((0, 2))
    lines = []
    for planned in plan.frames:
        frame = planned.frame
        face = np.concatenate([frame.face, (frame.face[1:] + frame.face[:-1]) / 2.0])
        out = np.concatenate([frame.out, (frame.out[1:] + frame.out[:-1]) / 2.0])
        for depth in sorted({0.0, *(part.depth_m for part in planned.parts)}):
            lines.append((face + out * depth)[:, [0, 2]])
    return np.concatenate(lines)
