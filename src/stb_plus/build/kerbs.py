"""Visual kerbs: built on the road's own rows, flush with its edge, laid on the KERB physics.

Each document kerb becomes a strip from the road edge outward. Its inner column is
the conformed road grid's edge, taken at each station by the same expression as the
road (dev bible: build on the host's cross-sections, flush at its borders), so no
crack can open between road and kerb. The other columns follow the kerb's design
shape and then take the KERB physics height under them, as the road does (FR-5);
what is left is checked at quad centres against the same 1 cm tolerance. A short
skirt under the outer edge hides the join with the ground.

The kerb draws with the editor's own `kerb` material and its UV layout (the red and
white texture runs across u 0.25 to 0.75, one red and one white block every 2 m), so
it looks like the editor's kerb on better geometry until a kerb pack replaces it.
"""

from __future__ import annotations

from dataclasses import dataclass
from typing import Any

import numpy as np

from stb_plus.build.conform import EDGE_REACH_M, EDGE_STEP_M, heights_under
from stb_plus.build.edge_frames import Track, at_stations, frames, outward, stations
from stb_plus.build.edge_mesh import EdgeMesh, MeshName, strip_meshes
from stb_plus.build.edge_sweep import limit_reach, sweep
from stb_plus.build.road import RoadGrid
from stb_plus.core import SurfaceIndex

KERB_MATERIAL = "kerb"
"""The editor's kerb material, reused as it is."""
KERB_COLUMNS = 13
"""Vertices across the kerb's top, inner edge to outer edge."""
KERB_TAPER_M = 2.0
"""Length over which a kerb narrows to nothing at each end (the editor's, on Cholla r2)."""
KERB_SKIRT_M = 0.05
"""How far the skirt under the outer edge reaches below it."""
KERB_U = (0.25, 0.75)
"""The editor's kerb texture across the kerb: u at the inner and outer edge."""
KERB_STRIPE_M = 2.0
"""Metres of kerb per texture repeat along (the editor's: v = s / 2)."""
PROFILES = ("flat", "ramp", "rounded")
"""Kerb profiles the schema allows."""


@dataclass(frozen=True)
class KerbReport:
    """How the kerbs fit the physics: worst gap, misses, and vertices moved in or narrowed."""

    kerbs: int
    skipped: int
    after_max_m: float
    misses: int
    pulled_in: int
    narrowed: int
    tolerance_m: float

    @property
    def passed(self) -> bool:
        """True when every kerb vertex found the physics and the gap is within tolerance."""
        return self.misses == 0 and self.after_max_m <= self.tolerance_m


@dataclass(frozen=True)
class KerbInputs:
    """What every kerb is built from: centreline, conformed road and the KERB surface."""

    track: Track
    road: RoadGrid
    surface: SurfaceIndex
    tolerance_m: float


def design_heights(profile: str, t: np.ndarray, height_m: float) -> np.ndarray:
    """The kerb's design rise above its inner edge at each t (0 inner, 1 outer).

    Raises ValueError for a profile the schema does not allow.
    """
    if profile == "flat":
        return np.zeros_like(t)
    if profile == "ramp":
        return np.asarray(height_m * t)
    if profile == "rounded":
        return np.asarray(height_m * np.sin(np.pi * t))
    raise ValueError(f"unknown kerb profile {profile!r}; expected one of {PROFILES}")


def taper(s: np.ndarray, width_m: float) -> np.ndarray:
    """The kerb's width at each distance: full in the middle, nothing at both ends."""
    from_ends = np.minimum(s - s[0], s[-1] - s)
    return np.asarray(width_m * np.clip(from_ends / KERB_TAPER_M, 0.0, 1.0))


def build_kerbs(
    kerbs: list[dict[str, Any]], inputs: KerbInputs
) -> tuple[list[EdgeMesh], KerbReport]:
    """Meshes for every document kerb, and the report of how they fit the physics."""
    meshes: list[EdgeMesh] = []
    totals = np.zeros(4)
    skipped = 0
    for kerb in kerbs:
        built = kerb_meshes(kerb, inputs)
        if built is None:
            skipped += 1
            continue
        meshes += built[0]
        totals = np.r_[max(totals[0], built[1][0]), totals[1:] + built[1][1:]]
    report = KerbReport(
        kerbs=len(kerbs) - skipped,
        skipped=skipped,
        after_max_m=float(totals[0]),
        misses=int(totals[1]),
        pulled_in=int(totals[2]),
        narrowed=int(totals[3]),
        tolerance_m=inputs.tolerance_m,
    )
    return meshes, report


def kerb_meshes(
    kerb: dict[str, Any], inputs: KerbInputs
) -> tuple[list[EdgeMesh], np.ndarray] | None:
    """One kerb's meshes and its (worst gap, misses, pulled in, narrowed); None if empty."""
    # Step 1: stations on the road's rows, and the road edge at each, shared exactly.
    where = stations(inputs.track, (kerb["sRange"][0], kerb["sRange"][1]))
    if len(where) < 2:
        return None
    side = kerb["side"]
    edge_column = 0 if side == "right" else inputs.road.shape[1] - 1
    inner = at_stations(inputs.road.positions[:, edge_column], where)
    _, left, _ = frames(inputs.track, where)
    out = outward(left, side)
    # Step 2: the design section, swept and kept from folding on tight bends.
    t = np.linspace(0.0, 1.0, KERB_COLUMNS)
    widths = taper(where.s, float(kerb["widthM"]))
    rise = design_heights(kerb["profile"], t, float(kerb["heightM"]))
    offsets = np.stack(np.broadcast_arrays(widths[:, None] * t, rise[None, :]), axis=2)
    narrowed = limit_reach(inner, out, offsets)
    points = sweep(inner, out, offsets)
    # Step 3: every column but the shared one onto the physics, then the gap left.
    misses, pulled = lay_on(points, inputs.surface)
    worst = top_gap(points, inputs.surface)
    # Step 4: the skirt, the editor's UVs, and meshes the right way up.
    grid = with_skirt(points, uvs_for(where.s, KERB_COLUMNS))
    if side == "right":
        grid = (grid[0][:, ::-1], grid[1][:, ::-1])
    name = MeshName("kerb", kerb["id"])
    meshes = strip_meshes(name, KERB_MATERIAL, grid, where.s)
    return meshes, np.array([worst, misses, pulled, narrowed], dtype=np.float64)


def lay_on(points: np.ndarray, surface: SurfaceIndex) -> tuple[int, int]:
    """Moves columns 1.. onto the surface (in place); returns (misses, pulled in).

    A vertex with nothing under it steps towards the inner edge, as road edges do, up
    to `EDGE_REACH_M`; if it still finds nothing it keeps its design height.
    """
    # Step 1: columns collapsed onto the inner edge (a tapered end) take its point.
    stations_count, columns = points.shape[:2]
    plan = points[:, 1:, [0, 2]] - points[:, :1, [0, 2]]
    collapsed = np.linalg.norm(plan, axis=2) < EDGE_STEP_M
    points[:, 1:][collapsed] = np.repeat(points[:, :1], columns - 1, axis=1)[collapsed]
    # Step 2: the height under every other vertex, stepping in where there is none.
    flat = points[:, 1:].reshape(-1, 3)
    heights = heights_under(surface, flat)
    heights[collapsed.reshape(-1)] = flat[collapsed.reshape(-1), 1]
    pulled = 0
    for index in np.flatnonzero(np.isnan(heights)):
        station = index // (columns - 1)
        found = step_inward(surface, flat[index], points[station, 0])
        if found is not None:
            flat[index] = found
            heights[index] = found[1]
            pulled += 1
    hit = ~np.isnan(heights)
    flat[hit, 1] = heights[hit]
    points[:, 1:] = flat.reshape(stations_count, columns - 1, 3)
    return int((~hit).sum()), pulled


def step_inward(surface: SurfaceIndex, point: np.ndarray, towards: np.ndarray) -> np.ndarray | None:
    """`point` moved towards `towards` (in plan) onto the surface, or None within reach."""
    direction = towards - point
    direction[1] = 0.0
    length = float(np.linalg.norm(direction))
    if length == 0.0:
        return None
    direction /= length
    for step in np.arange(EDGE_STEP_M, min(EDGE_REACH_M, length) + EDGE_STEP_M / 2, EDGE_STEP_M):
        moved = point + direction * step
        hit = surface.hit(float(moved[0]), float(moved[2]))
        if hit is not None:
            return np.asarray(hit.position)
    return None


def top_gap(points: np.ndarray, surface: SurfaceIndex) -> float:
    """Largest height gap between a top quad's centre and the surface under it."""
    centres = (points[:-1, :-1] + points[1:, :-1] + points[:-1, 1:] + points[1:, 1:]) / 4.0
    flat = centres.reshape(-1, 3)
    heights = heights_under(surface, flat)
    found = ~np.isnan(heights)
    return float(np.abs(flat[found, 1] - heights[found]).max(initial=0.0))


def uvs_for(s: np.ndarray, columns: int) -> np.ndarray:
    """The editor's kerb UVs (stations, columns, 2): u across, v = s / stripe length."""
    u = np.linspace(KERB_U[0], KERB_U[1], columns)
    v = s / KERB_STRIPE_M
    return np.stack(np.broadcast_arrays(u[None, :], v[:, None]), axis=2)


def with_skirt(points: np.ndarray, uvs: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
    """The grid with one more column: the outer edge, `KERB_SKIRT_M` lower."""
    skirt = points[:, -1:].copy()
    skirt[:, :, 1] -= KERB_SKIRT_M
    return (np.concatenate([points, skirt], axis=1), np.concatenate([uvs, uvs[:, -1:]], axis=1))
