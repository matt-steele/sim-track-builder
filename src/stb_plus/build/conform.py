"""Laying the visual road on the physics road, and proving it stays within tolerance.

Every grid vertex takes the physics surface's height under it, so the car sees what
the eye sees. The report records how far the document's design heights were from
the physics (a check on the contract) and the worst gap left after conforming,
measured at vertices and at quad centres, which is what the 1 cm rule tests.
"""

from __future__ import annotations

from dataclasses import dataclass, replace

import numpy as np

from stb_plus.build.road import RoadGrid
from stb_plus.core import Hit, SurfaceIndex

DEFAULT_TOLERANCE_M = 0.01
"""Largest allowed height gap between the visual and physics road (brief: 1 cm)."""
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
    """What conforming found: design gap, remaining gap, and vertices with no road under."""

    design_max_m: float
    design_mean_m: float
    after_max_m: float
    misses: int
    pulled_in: int
    tolerance_m: float

    @property
    def passed(self) -> bool:
        """True when every vertex found road and the remaining gap is within tolerance."""
        return self.misses == 0 and self.after_max_m <= self.tolerance_m


def conform(
    grid: RoadGrid, surface: SurfaceIndex, tolerance_m: float = DEFAULT_TOLERANCE_M
) -> tuple[RoadGrid, ConformReport]:
    """The grid with every vertex on the surface, and the report of how well it fits."""
    # Step 1: the physics height under every vertex (NaN where nothing is there).
    flat = grid.positions.reshape(-1, 3)
    heights = heights_under(surface, flat)
    design_gap = np.abs(flat[:, 1] - heights)[~np.isnan(heights)]
    # Step 2: edge vertices with no road under them move inward until they find it.
    conformed = flat.copy()
    pulled = _pull_in_edges(grid, surface, conformed, heights)
    missed = np.isnan(heights)
    # Step 3: move found vertices onto the surface; misses keep their design height.
    conformed[~missed, 1] = heights[~missed]
    result = replace(grid, positions=conformed.reshape(grid.positions.shape))
    # Step 4: what is left, at quad centres (vertices now sit exactly on the surface).
    after = centre_gaps(result, surface)
    report = ConformReport(
        design_max_m=float(design_gap.max(initial=0.0)),
        design_mean_m=float(design_gap.mean()) if design_gap.size else 0.0,
        after_max_m=float(after.max(initial=0.0)),
        misses=int(missed.sum()),
        pulled_in=pulled,
        tolerance_m=tolerance_m,
    )
    return result, report


def _pull_in_edges(
    grid: RoadGrid, surface: SurfaceIndex, flat: np.ndarray, heights: np.ndarray
) -> int:
    """Moves missed edge vertices inward (in place) until they find road; returns how many.

    `flat` and `heights` are the grid's vertices and heights, row by row; both change.
    """
    rows, columns = grid.shape
    moved = 0
    for row in range(rows):
        for edge, neighbour in ((0, 1), (columns - 1, columns - 2)):
            index = row * columns + edge
            if not np.isnan(heights[index]):
                continue
            moved += _step_inward(surface, flat, heights, (index, row * columns + neighbour))
    return moved


def _step_inward(
    surface: SurfaceIndex, flat: np.ndarray, heights: np.ndarray, pair: tuple[int, int]
) -> int:
    """Steps vertex `pair[0]` towards `pair[1]` until it hits road; 1 if it did, else 0."""
    index, towards = pair
    direction = flat[towards] - flat[index]
    direction[1] = 0.0
    direction /= np.linalg.norm(direction)
    for step in np.arange(EDGE_STEP_M, EDGE_REACH_M + EDGE_STEP_M / 2, EDGE_STEP_M):
        point = flat[index] + direction * step
        hit = level_hit(surface, point)
        if hit is not None:
            flat[index, [0, 2]] = point[[0, 2]]
            heights[index] = hit.position[1]
            return 1
    return 0


def heights_under(surface: SurfaceIndex, points: np.ndarray) -> np.ndarray:
    """The surface height under each point's x, z; NaN where there is none.

    Where surfaces overlap (a bridge) it is the one at the point's own level.
    """
    heights = np.full(len(points), np.nan)
    for i, point in enumerate(points):
        hit = level_hit(surface, point)
        if hit is not None:
            heights[i] = hit.position[1]
    return heights


def level_hit(surface: SurfaceIndex, point: np.ndarray) -> Hit | None:
    """The surface under `point` at its own level: nearest its height, within reach.

    None when nothing is under it, or when the nearest surface is more than
    `LEVEL_REACH_M` away in height (a bridge deck over a road that ends here).
    """
    hit = surface.hit(float(point[0]), float(point[2]), float(point[1]))
    if hit is None or abs(float(hit.position[1]) - float(point[1])) > LEVEL_REACH_M:
        return None
    return hit


def centre_gaps(grid: RoadGrid, surface: SurfaceIndex) -> np.ndarray:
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
