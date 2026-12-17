"""The terrain round the editor's ground: one mesh from the ground's border outwards.

The first loop of vertices is the border itself (the physics ground's own outer
vertices, coordinates unchanged), so the terrain and the editor's ground share every
seam vertex. Rings follow at growing distances out to `reach_m`, joined by a zipper
(`rings`), and every vertex but the border's takes its height from the height model
(`heights`). Positions are in the kn5 frame (x east, y up, z south); triangles face up.
"""

from __future__ import annotations

from collections.abc import Sequence
from dataclasses import dataclass, field

import numpy as np

from stb_plus.ingest import TerrainArtefact
from stb_plus.terrain.border import Piece, ground_border
from stb_plus.terrain.cover import LandCoverMap
from stb_plus.terrain.field import GridField
from stb_plus.terrain.heights import HeightModel, Seam, Spots, terrain_heights
from stb_plus.terrain.rings import Ring, border_ring, convex_hull, grown_ring, perimeter, zipper

DEFAULT_REACH_M = 1200.0
"""How far the terrain reaches beyond the editor's ground, metres."""
DEFAULT_GROWTH = 1.3
"""Each ring's step outwards is this many times the one before."""
MAX_SPACING_M = 250.0
"""Coarsest spacing of vertices along a ring, metres."""


@dataclass(frozen=True)
class TerrainOptions:
    """Shape of the terrain mesh and its height hand-over.

    Attributes:
        reach_m: distance from the border to the outermost ring, metres.
        growth: ratio of each ring step to the one before.
        heights: where heights come from and how they hand over (sources are set by
            `build_terrain`; only the distances here are used).

    """

    reach_m: float = DEFAULT_REACH_M
    growth: float = DEFAULT_GROWTH
    heights: HeightModel = field(default_factory=HeightModel)


@dataclass(frozen=True)
class TerrainSources:
    """The data terrain is built from, beyond the editor's ground.

    Attributes:
        heights: the document's heightmap (`heightmap_field`), or None.
        artefact: the ingest artefact (real heights and land cover), or None.

    """

    heights: GridField | None = None
    artefact: TerrainArtefact | None = None


@dataclass(frozen=True)
class TerrainBuild:
    """The terrain mesh and what it was built from.

    Attributes:
        positions: (n, 3) kn5 points; the first `border_count` are the border's own.
        triangles: (m, 3) vertex indices, anticlockwise seen from above.
        distance_m: (n,) distance of each vertex outside the border's hull, metres.
        border_count: how many leading vertices are the ground's border.
        land_cover: the land-cover classes over the plan.
        rings: rings outside the border.
        hull: (h, 2) the border's anticlockwise convex hull, plan (east, north).
        outer: the outermost ring, whose vertices are the last of `positions` (the
            horizon starts there); None for a terrain built some other way.

    """

    positions: np.ndarray = field(repr=False)
    triangles: np.ndarray = field(repr=False)
    distance_m: np.ndarray = field(repr=False)
    border_count: int
    land_cover: LandCoverMap
    rings: int
    hull: np.ndarray = field(repr=False)
    outer: Ring | None = field(default=None, repr=False)


def ring_distances(first_m: float, growth: float, reach_m: float) -> list[tuple[float, float]]:
    """(distance, step) of each ring: steps start at `first_m`, grow, and end at `reach_m`."""
    if first_m <= 0.0 or growth < 1.0 or reach_m <= 0.0:
        raise ValueError("ring steps need first_m > 0, growth >= 1 and reach_m > 0")
    out, distance, step = [], 0.0, first_m
    while distance < reach_m:
        # why: a last step under half the next one would make a thin sliver ring; merge it.
        if reach_m - distance < 1.5 * step:
            step = reach_m - distance
        distance += step
        out.append((distance, step))
        step *= growth
    return out


def build_terrain(
    pieces: Sequence[Piece], sources: TerrainSources, options: TerrainOptions | None = None
) -> TerrainBuild:
    """The terrain round the ground made of `pieces` (see `ground_border`), from `sources`.

    Raises BorderError when the ground has no closed outer boundary.
    """
    options = options or TerrainOptions()
    # Step 1: the border, its hull, and the rings out to the reach.
    border = ground_border(pieces)
    plan = np.c_[border[:, 0], -border[:, 2]]
    hull = convex_hull(plan)
    total = float(perimeter(hull)[-1])
    first = border_ring(plan, hull)
    spacing = float(np.median(np.linalg.norm(np.diff(plan, axis=0), axis=1)))
    rings: list[Ring] = [first]
    for distance, step in ring_distances(spacing, options.growth, options.reach_m):
        rings.append(grown_ring(hull, distance, float(np.clip(step, spacing, MAX_SPACING_M))))
    # Step 2: one vertex list (border first, in its own order) and the zipped triangles.
    order = np.roll(np.arange(len(plan)), -first.start)
    starts = np.cumsum([0] + [len(r.u) for r in rings])
    triangles = []
    for k in range(len(rings) - 1):
        pairs = zipper(rings[k], rings[k + 1], total)
        triangles.append(starts[k + pairs[..., 0]] + pairs[..., 1])
    # Step 3: heights for every vertex outside the border; the border keeps its own.
    outside = np.vstack([r.plan for r in rings[1:]])
    distance_m = np.concatenate([np.full(len(r.u), r.distance_m) for r in rings])
    model = HeightModel(
        sources.heights,
        far_field(sources.artefact),
        options.heights.hold_m,
        options.heights.blend_m,
        options.heights.settle_m,
    )
    xz = np.c_[outside[:, 0], -outside[:, 1]]
    seam = Seam(border[order], first.u, total)
    spots = Spots(xz, np.concatenate([r.u for r in rings[1:]]), distance_m[len(first.u) :])
    positions = np.vstack(
        [seam.border, np.c_[xz[:, 0], terrain_heights(model, seam, spots), xz[:, 1]]]
    )
    cover = LandCoverMap.from_artefact(sources.artefact)
    count = len(rings) - 1
    return TerrainBuild(
        positions, np.vstack(triangles), distance_m, len(border), cover, count, hull, rings[-1]
    )


def far_field(artefact: TerrainArtefact | None) -> GridField | None:
    """The artefact's heights as a field, or None."""
    if artefact is None:
        return None
    grid = artefact.grid
    return GridField(grid.origin_m, grid.spacing_m, artefact.heights.astype(np.float64))
