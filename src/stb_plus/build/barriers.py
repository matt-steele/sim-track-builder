"""Visual barriers: concrete walls, armco, tyre walls and catch fences on the physics walls.

Each document wall becomes one or more parts. Its face runs along the road's rows at
the wall's offset from the road edge (the line the physics wall stands on); the top
and foot at each station come from the physics wall itself (`wall_lines`), so the
barrier is exactly as tall as what the car hits and reaches into the same ground.
Swept parts (a concrete section, an armco rail, a fence panel) follow the stations;
placed parts (posts, tyre stacks) repeat at a fixed spacing. Nothing stands in front
of the face. The check: every station and every mid-chord must lie within
`WALL_FACE_TOLERANCE_M` of a physics wall in plan.
"""

from __future__ import annotations

from dataclasses import dataclass, replace
from typing import Any

import numpy as np

from stb_plus.build.barrier_parts import KINDS, PlacedPart, SweptPart
from stb_plus.build.barrier_shapes import Placement, perimeter_v, section_heights
from stb_plus.build.edge_frames import Track, at_stations, frames, outward, stations
from stb_plus.build.edge_mesh import EDGE_CHUNK_M, EdgeMesh, MeshName, strip_meshes
from stb_plus.build.edge_sweep import cap, limit_reach, sweep
from stb_plus.build.wall_lines import WallLine, probe

WALL_FACE_TOLERANCE_M = 0.05
"""Furthest a barrier's face may be from its physics wall in plan."""
WALL_SEARCH_M = 0.5
"""A physics wall further than this from a station does not count as found there."""
FALLBACK_DEPTH_M = 0.3
"""With no physics wall found, how far below the centreline the foot goes."""
WALL_UV_ALONG_M = 4.0
"""Metres of wall per texture repeat along (the editor's wall UVs)."""
WALL_UV_ACROSS_M = 2.0
"""Metres per texture repeat up and round the section (the editor's wall UVs)."""


@dataclass(frozen=True)
class WallFrame:
    """A wall's stations: distance, face point, level outward and forward, top and foot."""

    s: np.ndarray
    face: np.ndarray
    out: np.ndarray
    forward: np.ndarray
    top: np.ndarray
    bottom: np.ndarray
    side: str


@dataclass(frozen=True)
class BarrierReport:
    """How the barriers fit the physics walls: stations with none found, worst face gap."""

    barriers: int
    skipped: int
    misses: int
    face_max_m: float
    walls: tuple[str, ...]
    tolerance_m: float

    @property
    def passed(self) -> bool:
        """True when every station found its wall and every face is within tolerance."""
        return self.misses == 0 and self.face_max_m <= self.tolerance_m


@dataclass(frozen=True)
class Fit:
    """What one wall's probes found: misses, worst face distance, physics walls met."""

    misses: int
    face_max_m: float
    walls: frozenset[str]


def build_barriers(
    walls: list[dict[str, Any]], track: Track, lines: list[WallLine]
) -> tuple[list[EdgeMesh], BarrierReport]:
    """Meshes for every document wall, and the report of how they fit the physics walls."""
    meshes: list[EdgeMesh] = []
    total = Fit(0, 0.0, frozenset())
    skipped = 0
    for wall in walls:
        framed = wall_frame(wall, track, lines)
        if framed is None:
            skipped += 1
            continue
        frame, fit = framed
        meshes += barrier_meshes(wall, frame)
        total = Fit(
            total.misses + fit.misses,
            max(total.face_max_m, fit.face_max_m),
            total.walls | fit.walls,
        )
    report = BarrierReport(
        barriers=len(walls) - skipped,
        skipped=skipped,
        misses=total.misses,
        face_max_m=total.face_max_m,
        walls=tuple(sorted(total.walls)),
        tolerance_m=WALL_FACE_TOLERANCE_M,
    )
    return meshes, report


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
    return WallFrame(where.s, face, out, forward, top, bottom, wall["side"]), fit


def barrier_meshes(wall: dict[str, Any], frame: WallFrame) -> list[EdgeMesh]:
    """Every part of one wall, by its kind. Raises ValueError for an unknown kind."""
    if wall["kind"] not in KINDS:
        raise ValueError(f"unknown wall kind {wall['kind']!r}; expected one of {sorted(KINDS)}")
    meshes: list[EdgeMesh] = []
    for part in KINDS[wall["kind"]]:
        name = MeshName("barrier", wall["id"], part.part)
        if isinstance(part, SweptPart):
            meshes += swept_meshes(name, part, frame)
        else:
            meshes += placed_meshes(name, part, frame)
    return meshes


def swept_meshes(name: MeshName, part: SweptPart, frame: WallFrame) -> list[EdgeMesh]:
    """A swept part along the wall's stations, its open ends capped."""
    # Step 1: the section in plan (kept from folding), then its heights from the physics.
    count, columns = len(frame.s), len(part.section)
    offsets = np.zeros((count, columns, 2))
    offsets[:, :, 0] = part.section[:, 0]
    limit_reach(frame.face, frame.out, offsets)
    points = sweep(frame.face, frame.out, offsets)
    points[:, :, 1] = section_heights(part.section, frame.top, frame.bottom)
    # Step 2: UVs: along by distance, round the section by perimeter (or one band).
    v = perimeter_v(part.section, points[:, :, 1]) / WALL_UV_ACROSS_M
    if part.band_v is not None:
        v = np.full_like(v, part.band_v)
    u = np.broadcast_to(frame.s[:, None] / WALL_UV_ALONG_M, v.shape)
    uvs = np.stack([u, v], axis=2)
    # Step 3: columns reversed on the right (and for a back face), so faces point out.
    if (frame.side == "right") != part.back:
        points, uvs = points[:, ::-1], uvs[:, ::-1]
    meshes = strip_meshes(name, part.material, (points, uvs), frame.s)
    return _capped(meshes, columns, frame.forward)


def _capped(meshes: list[EdgeMesh], columns: int, forward: np.ndarray) -> list[EdgeMesh]:
    """The first mesh capped at its start and the last at its end."""
    first = meshes[0]
    start = cap(first.positions.reshape(-1, columns, 3), 0, -forward[0])
    meshes[0] = replace(first, triangles=np.concatenate([first.triangles, start]))
    last = meshes[-1]
    rows = len(last.positions) // columns
    end = cap(last.positions.reshape(-1, columns, 3), rows - 1, forward[-1])
    meshes[-1] = replace(last, triangles=np.concatenate([last.triangles, end]))
    return meshes


def placed_meshes(name: MeshName, part: PlacedPart, frame: WallFrame) -> list[EdgeMesh]:
    """Solids repeated every `part.spacing_m` along the wall, grouped into chunks."""
    # Step 1: where each solid stands, by distance along the wall.
    at = np.arange(frame.s[0] + part.spacing_m / 2.0, frame.s[-1], part.spacing_m)
    groups: dict[int, list[Any]] = {}
    for d in at:
        where = _placement(frame, float(d))
        groups.setdefault(int((d - frame.s[0]) // EDGE_CHUNK_M), []).append(part.make(where))
    # Step 2: each chunk's solids merged into one mesh.
    meshes = []
    for index, solids in enumerate(groups[key] for key in sorted(groups)):
        offsets = np.cumsum([0] + [len(solid.positions) for solid in solids[:-1]])
        meshes.append(
            EdgeMesh(
                name.format(index),
                name.element,
                part.material,
                np.concatenate([solid.positions for solid in solids]),
                _banded(np.concatenate([solid.uvs for solid in solids]), part.band_v),
                np.concatenate([s.triangles + o for s, o in zip(solids, offsets, strict=True)]),
            )
        )
    return meshes


def _banded(uvs: np.ndarray, band_v: float | None) -> np.ndarray:
    """`uvs` with every v set to `band_v`, or unchanged when it is None."""
    if band_v is None:
        return uvs
    return np.stack([uvs[:, 0], np.full(len(uvs), band_v)], axis=1)


def _placement(frame: WallFrame, d: float) -> Placement:
    """The face point, directions and height at distance `d`, interpolated between stations."""
    face = np.array([np.interp(d, frame.s, frame.face[:, k]) for k in range(3)])
    out = np.array([np.interp(d, frame.s, frame.out[:, k]) for k in range(3)])
    forward = np.array([np.interp(d, frame.s, frame.forward[:, k]) for k in range(3)])
    top, bottom = np.interp(d, frame.s, frame.top), np.interp(d, frame.s, frame.bottom)
    face[1] = bottom
    unit = np.linalg.norm
    return Placement(face, out / unit(out), forward / unit(forward), float(top - bottom))
