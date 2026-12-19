"""Laying the visual road on the physics road, and proving it stays within tolerance.

Every grid vertex takes the physics surface's height under it, so the car sees what
the eye sees. The report records how far the document's design heights were from
the physics (a check on the contract) and the worst gap left after conforming,
measured at vertices and at quad centres, which is what the 1 cm rule tests.
"""

from __future__ import annotations

from dataclasses import dataclass, replace
from typing import Any

import numpy as np

from stb_plus.build.conform_misses import (
    MissStretch,
    describe,
    miss_stretches,
    nearest_gaps,
    stretch_dict,
)
from stb_plus.build.road import RoadGrid
from stb_plus.core import LayeredSurface, SurfaceIndex

Surface = SurfaceIndex | LayeredSurface
"""What the conform lays the road on: one surface, or several in order of preference."""
DEFAULT_TOLERANCE_M = 0.01
"""Largest allowed height gap between the visual and physics road (brief: 1 cm)."""
MEASURE_SLACK_M = 1e-4
"""Slack on every tolerance test (0.1 mm): kn5 positions are 32-bit floats, which round
by up to about 0.06 mm a kilometre from the origin, so a gap measured at the
tolerance must not fail on rounding."""
EDGE_STEP_M = 0.005
"""Step inward, along the row, when an edge vertex finds no road under it."""
EDGE_REACH_M = 0.10
"""Furthest an edge vertex may move inward to find the road. On a banked road the
physics edge is the half width measured along the slope, so in plan it sits up to a
few centimetres inside the level half width the document gives."""
LEVEL_REACH_M = 2.0
"""Furthest a surface may sit above or below a vertex's design height and still count
as under it. Design heights are within half a metre of the physics on real documents,
and a bridge deck clears the road under it by 4 m or more, so the road under a bridge
never takes the deck (T-69), and an edge past the lower road steps in rather than
jumping up to the deck over it."""


@dataclass(frozen=True)
class ConformReport:
    """What conforming found: design gap, remaining gap, and vertices with no road under.

    `level_misses` of the `misses` had a surface under them, but further than
    `LEVEL_REACH_M` in height (worst `level_gap_max_m`); the rest had none at all.
    `stretches` say where the misses are (T-78).
    """

    design_max_m: float
    design_mean_m: float
    after_max_m: float
    misses: int
    pulled_in: int
    tolerance_m: float
    level_misses: int = 0
    level_gap_max_m: float = 0.0
    stretches: tuple[MissStretch, ...] = ()

    @property
    def passed(self) -> bool:
        """True when every vertex found road and the remaining gap is within tolerance."""
        return self.misses == 0 and within_tolerance(self.after_max_m, self.tolerance_m)

    @property
    def problems(self) -> list[str]:
        """Why the road failed, one sentence per miss stretch and one for the gap."""
        problems = [describe(stretch, LEVEL_REACH_M) for stretch in self.stretches]
        if self.misses > sum(stretch.vertices for stretch in self.stretches):
            problems.append(f"{self.misses} missed vertices in all; only the first are listed")
        if not within_tolerance(self.after_max_m, self.tolerance_m):
            problems.append(
                f"road sits {self.after_max_m:.3f} m off the physics at a quad centre, "
                f"over the {self.tolerance_m:g} m tolerance"
            )
        return problems

    def summary(self) -> dict[str, Any]:
        """The JSON-ready report for `stb-plus export` (camelCase keys)."""
        return {
            "afterMaxM": self.after_max_m,
            "misses": self.misses,
            "levelMisses": self.level_misses,
            "levelGapMaxM": self.level_gap_max_m,
            "stretches": [stretch_dict(stretch) for stretch in self.stretches],
            "problems": self.problems,
            "passed": self.passed,
        }


def within_tolerance(gap_m: float, tolerance_m: float) -> bool:
    """True when `gap_m` is within `tolerance_m`, give or take `MEASURE_SLACK_M` of rounding."""
    return gap_m <= tolerance_m + MEASURE_SLACK_M


def conform(
    grid: RoadGrid,
    surface: SurfaceIndex,
    tolerance_m: float = DEFAULT_TOLERANCE_M,
    fallback: SurfaceIndex | None = None,
) -> tuple[RoadGrid, ConformReport]:
    """The grid with every vertex on the surface, and the report of how well it fits.

    `surface` is the road's own physics; `fallback` (kerbs, joining roads) is used only
    where a vertex finds none of it, even after stepping in from the edge. So a road
    edge that a 2 cm higher pit lane or kerb rib overlaps stays on the road it belongs
    to instead of straddling the step, which no quad can follow.
    """
    # Step 1: the physics height under every vertex (NaN where nothing is there).
    flat = grid.positions.reshape(-1, 3)
    heights = heights_under(surface, flat)
    design_gap = np.abs(flat[:, 1] - heights)[~np.isnan(heights)]
    # Step 2: edge vertices with no road under them move inward until they find it; then
    # the same on the fallback for what is still missed.
    conformed = flat.copy()
    pulled = _pull_in_edges(grid, surface, conformed, heights)
    if fallback is not None:
        pulled += _onto_fallback(grid, fallback, conformed, heights)
    both: Surface = (
        surface if fallback is None else LayeredSurface((surface, fallback), LEVEL_REACH_M)
    )
    missed = np.isnan(heights)
    # Step 3: move found vertices onto the surface; misses keep their design height.
    conformed[~missed, 1] = heights[~missed]
    result = replace(grid, positions=conformed.reshape(grid.positions.shape))
    # Step 4: what is left, at quad centres (vertices now sit exactly on the surface).
    after = centre_gaps(result, both)
    # Step 5: why each miss missed, and where (T-78); probed only for the misses.
    gaps = miss_gaps(grid, both, missed)
    shape = grid.shape
    stretches = miss_stretches(grid.positions, grid.s, missed.reshape(shape), gaps.reshape(shape))
    report = ConformReport(
        design_max_m=float(design_gap.max(initial=0.0)),
        design_mean_m=float(design_gap.mean()) if design_gap.size else 0.0,
        after_max_m=float(after.max(initial=0.0)),
        misses=int(missed.sum()),
        pulled_in=pulled,
        tolerance_m=tolerance_m,
        level_misses=int((~np.isnan(gaps)).sum()),
        level_gap_max_m=float(np.nanmax(gaps, initial=0.0)),
        stretches=stretches,
    )
    return result, report


def _onto_fallback(
    grid: RoadGrid, fallback: SurfaceIndex, flat: np.ndarray, heights: np.ndarray
) -> int:
    """Vertices (in place) still missed on the road, laid on `fallback`; returns how many pulled in.

    A missed vertex takes the fallback under it, then missed edge vertices step in on it.
    """
    missed = np.isnan(heights)
    heights[missed] = heights_under(fallback, flat[missed])
    return _pull_in_edges(grid, fallback, flat, heights)


def _pull_in_edges(grid: RoadGrid, surface: Surface, flat: np.ndarray, heights: np.ndarray) -> int:
    """Moves missed edge vertices inward (in place) until they find road; returns how many.

    `flat` and `heights` are the grid's vertices and heights, row by row; both change.
    Each missed edge vertex steps towards its neighbour in the row, `EDGE_STEP_M` at a
    time up to `EDGE_REACH_M`, and takes the first step with road under it.
    """
    # Step 1: the missed edge vertices and the neighbour each steps towards.
    # why: with three or more columns no neighbour is an edge, so no vertex's search
    # depends on another's move and all can be searched at once.
    pairs = edge_pairs(grid.shape, np.isnan(heights))
    if not pairs:
        return 0
    index = np.array([p[0] for p in pairs])
    # Step 2: every step of every vertex, probed in one batch.
    # why: unit directions one by one, as the per-vertex search did, to the last bit.
    directions = np.array([_plan_direction(flat[i], flat[t]) for i, t in pairs])
    steps = np.arange(EDGE_STEP_M, EDGE_REACH_M + EDGE_STEP_M / 2, EDGE_STEP_M)
    candidates = flat[index][:, None, :] + directions[:, None, :] * steps[None, :, None]
    step, position = first_hits(surface, candidates, np.ones(candidates.shape[:2], bool))
    # Step 3: the vertices that found road move there and take its height.
    found = step >= 0
    moved = index[found]
    flat[moved[:, None], [0, 2]] = candidates[found, step[found]][:, [0, 2]]
    heights[moved] = position[found, 1]
    return int(found.sum())


def miss_gaps(grid: RoadGrid, surface: Surface, missed: np.ndarray) -> np.ndarray:
    """Each missed vertex's height gap to the nearest surface, NaN elsewhere (T-78).

    `missed` is flat, row by row. A missed edge vertex with nothing under it is probed
    again `EDGE_REACH_M` inward, where its pull-in search ended: if road is there, it
    missed by height (its search found road out of level reach), not by plan.
    """
    # Step 1: the gap under each missed vertex's own design position.
    flat = grid.positions.reshape(-1, 3)
    gaps = np.full(len(flat), np.nan)
    gaps[missed] = nearest_gaps(surface, flat[missed])
    # Step 2: edge vertices with nothing under them, probed at the end of their search.
    pairs = edge_pairs(grid.shape, missed & np.isnan(gaps))
    if pairs:
        index = np.array([p[0] for p in pairs])
        inward = np.array(
            [flat[i] + _plan_direction(flat[i], flat[t]) * EDGE_REACH_M for i, t in pairs]
        )
        gaps[index] = nearest_gaps(surface, inward)
    return gaps


def edge_pairs(shape: tuple[int, int], chosen: np.ndarray) -> list[tuple[int, int]]:
    """(edge vertex, its neighbour in the row) for each edge vertex `chosen` marks.

    `shape` is the grid's (rows, columns); `chosen` and the indices are flat, row by row.
    """
    rows, columns = shape
    return [
        (row * columns + edge, row * columns + neighbour)
        for row in range(rows)
        for edge, neighbour in ((0, 1), (columns - 1, columns - 2))
        if chosen[row * columns + edge]
    ]


def _plan_direction(point: np.ndarray, towards: np.ndarray) -> np.ndarray:
    """The unit plan direction (y = 0) from `point` to `towards`."""
    direction = towards - point
    direction[1] = 0.0
    direction /= np.linalg.norm(direction)
    return np.asarray(direction)


def first_hits(
    surface: Surface, candidates: np.ndarray, allowed: np.ndarray
) -> tuple[np.ndarray, np.ndarray]:
    """For each row of `candidates` (n, m, 3), the first allowed one with surface under it.

    Args:
        surface: the surface probed from above.
        candidates: m points per row, in the order they are tried.
        allowed: (n, m) which candidates may be taken.

    Returns:
        (step, position): the index of the first allowed candidate that hit (-1 where
        none did) and the surface point under it ((n, 3), NaN where none did).

    """
    under = level_positions(surface, candidates.reshape(-1, 3)).reshape(*allowed.shape, 3)
    found = ~np.isnan(under[:, :, 1]) & allowed
    step = np.where(found.any(axis=1), found.argmax(axis=1), -1)
    position = np.full((len(step), 3), np.nan)
    rows = np.flatnonzero(step >= 0)
    position[rows] = under[rows, step[rows]]
    return step, position


def heights_under(surface: Surface, points: np.ndarray) -> np.ndarray:
    """The surface height under each point's x, z; NaN where there is none.

    Where surfaces overlap (a bridge) it is the one at the point's own level.
    """
    points = np.asarray(points, dtype=np.float64).reshape(-1, 3)
    return np.asarray(level_positions(surface, points)[:, 1])


def level_positions(surface: Surface, points: np.ndarray) -> np.ndarray:
    """The surface point (n, 3) under each of `points` (n, 3) at its own level.

    The surface nearest each point's height, NaN where nothing is under it or the
    nearest surface is more than `LEVEL_REACH_M` away in height (a bridge deck over a
    road that ends here).
    """
    position = surface.hits(points[:, 0], points[:, 2], points[:, 1]).position.copy()
    # why: NaN (nothing under) compares False, so misses stay misses.
    position[np.abs(position[:, 1] - points[:, 1]) > LEVEL_REACH_M] = np.nan
    return position


def centre_gaps(grid: RoadGrid, surface: Surface) -> np.ndarray:
    """Height gap between each quad's centre and the surface under it (misses skipped)."""
    p = grid.positions
    rows = np.vstack([p[1:], p[:1]]) if grid.closed else p[1:]
    starts = p if grid.closed else p[:-1]
    # A quad's centre is the mean of its four corners.
    centres = (starts[:, :-1] + starts[:, 1:] + rows[:, :-1] + rows[:, 1:]) / 4.0
    flat = centres.reshape(-1, 3)
    heights = heights_under(surface, flat)
    found = ~np.isnan(heights)
    return np.asarray(np.abs(flat[found, 1] - heights[found]))
