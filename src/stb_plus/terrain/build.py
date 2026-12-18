"""The terrain round the editor's ground: one mesh from the ground's border outwards.

The first loop of vertices is the border itself (the physics ground's own outer
vertices, coordinates unchanged), so the terrain and the editor's ground share every
seam vertex. Rings follow at growing distances out to `reach_m`, joined by a zipper
(`rings`), and every vertex but the border's takes its height from the height model
(`heights`). Positions are in the kn5 frame (x east, y up, z south); triangles face up.
"""

from __future__ import annotations

from collections.abc import Sequence
from dataclasses import dataclass, field, replace

import numpy as np

from stb_plus.ingest import TerrainArtefact
from stb_plus.terrain.border import Piece, ground_border
from stb_plus.terrain.cover import LandCoverMap
from stb_plus.terrain.detail import relief_detail
from stb_plus.terrain.erosion import ErosionOptions
from stb_plus.terrain.field import GridField
from stb_plus.terrain.heights import HeightModel, Seam, Spots, terrain_heights
from stb_plus.terrain.pockets import ON_HULL_M, hull_gap, pocket_triangles
from stb_plus.terrain.rings import Ring, border_ring, convex_hull, grown_ring, perimeter, zipper
from stb_plus.terrain.shape import FAR_SOURCES, NEAR_SOURCES, TerrainShape, chosen_heights
from stb_plus.terrain.verge import Verges
from stb_plus.terrain.work_masks import WorkMasks, work_masks
from stb_plus.terrain.working import WorkingGrid, working_grid

DEFAULT_REACH_M = 1200.0
"""How far the terrain reaches beyond the editor's ground, metres."""
DEFAULT_GROWTH = 1.3
"""Each ring's step outwards is this many times the one before."""
MAX_SPACING_M = 250.0
"""Coarsest spacing of vertices along a ring, metres."""
DETAIL_M = 10.0
"""Ring step and vertex spacing while the document's heights still count, metres: the
document's heightmap spacing, so its hills keep their crests (no saw-tooth skyline)."""


PAINT_PX = 2048
"""Side of the ground's masks, macros and relief, texels (`TerrainOptions.paint_px`)."""


@dataclass(frozen=True)
class TerrainOptions:
    """Shape of the terrain mesh and its height hand-over.

    Attributes:
        reach_m: distance from the border to the outermost ring, metres.
        growth: ratio of each ring step to the one before.
        detail_m: ring step and vertex spacing (about) out to where the document's
            heights stop counting (`heights.hold_m + heights.blend_m`).
        heights: where heights come from and how they hand over (sources are set by
            `build_terrain`; only the distances here are used).
        paint_px: side of the ground's masks, macros and relief, texels (a power of
            two; `look.paint_terrain`).
        relief_px: largest side of the baked relief (normal) map, texels, a power of
            two (the preset's `terrainReliefPx`); the map never passes `paint_px`.
        relief_detail: add the small knolls, ribs and swales (`detail`) beyond the
            border; off, the terrain follows its height sources alone.
        erosion: how hard the terrain is eroded on its working grid (`erosion`,
            `working`); None leaves it as displaced.

    """

    reach_m: float = DEFAULT_REACH_M
    growth: float = DEFAULT_GROWTH
    detail_m: float = DETAIL_M
    heights: HeightModel = field(default_factory=HeightModel)
    paint_px: int = PAINT_PX
    relief_px: int = PAINT_PX
    relief_detail: bool = True
    erosion: ErosionOptions | None = field(default_factory=ErosionOptions)


@dataclass(frozen=True)
class TerrainSources:
    """The data terrain is built from, beyond the editor's ground.

    Attributes:
        heights: the document's heightmap (`heightmap_field`), or None.
        artefact: the ingest artefact (real heights and land cover), or None.
        verges: the service roads whose shoulders the ground is worn along, or None.
        shape: the document's relief, points and curves (`shape`), the next-best
            heights where the heightmap or the artefact is missing, or None.

    """

    heights: GridField | None = None
    artefact: TerrainArtefact | None = None
    verges: Verges | None = None
    shape: TerrainShape | None = None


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
        height_sources: names of the (near, far) height sources used (`shape`).
        work: the working grid the terrain was eroded on; None when it was not.
        masks: the working grid's masks, computed once for the paint and the scatter
            (`work_masks`); None without a grid.

    """

    positions: np.ndarray = field(repr=False)
    triangles: np.ndarray = field(repr=False)
    distance_m: np.ndarray = field(repr=False)
    border_count: int
    land_cover: LandCoverMap
    rings: int
    hull: np.ndarray = field(repr=False)
    outer: Ring | None = field(default=None, repr=False)
    height_sources: tuple[str, str] = (NEAR_SOURCES[2], FAR_SOURCES[2])
    work: WorkingGrid | None = field(default=None, repr=False)
    masks: WorkMasks | None = field(default=None, repr=False)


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


def detailed_distances(first_m: float, options: TerrainOptions) -> list[tuple[float, float]]:
    """(distance, step) of each ring, finer where the document's heights count.

    Steps grow from `first_m` but stay about `options.detail_m` (the last one, merged
    to avoid a sliver, up to 1.5 times it) out to where the document's heights stop
    counting (hold plus blend), then grow on to the reach.
    """
    near_m = min(options.heights.hold_m + options.heights.blend_m, options.reach_m)
    out, distance, step = [], 0.0, first_m
    while near_m - distance > 1e-9:
        step = min(step, options.detail_m)
        # why: a last step under half a step would make a thin sliver ring; merge it.
        if near_m - distance < 1.5 * step:
            step = near_m - distance
        distance += step
        out.append((distance, step))
        step *= options.growth
    if options.reach_m - distance > 1e-9:
        # why: a merged last fine step can be short; grow on from the fine step itself.
        step = max(step, options.detail_m * options.growth)
        tail = ring_distances(step, options.growth, options.reach_m - distance)
        out += [(distance + d, s) for d, s in tail]
    return out


def build_terrain(
    pieces: Sequence[Piece], sources: TerrainSources, options: TerrainOptions | None = None
) -> TerrainBuild:
    """The terrain round the ground made of `pieces` (see `ground_border`), from `sources`.

    Raises BorderError when the ground has no closed outer boundary.
    """
    options = options or TerrainOptions()
    # Step 1: the border, its hull, and the rings out to the reach. The first ring is
    # the border's points on the hull; any pockets of a concave border fill on their own.
    border = ground_border(pieces)
    plan = np.c_[border[:, 0], -border[:, 2]]
    hull = convex_hull(plan)
    total = float(perimeter(hull)[-1])
    on_hull = hull_gap(plan, hull) < ON_HULL_M
    first = border_ring(plan[on_hull], hull)
    spacing = float(np.median(np.linalg.norm(np.diff(plan, axis=0), axis=1)))
    rings: list[Ring] = [first]
    for distance, step in detailed_distances(spacing, options):
        rings.append(grown_ring(hull, distance, float(np.clip(step, spacing, MAX_SPACING_M))))
    # Step 2: one vertex list (the border first, in its own order) and the triangles.
    on_ring = np.roll(np.flatnonzero(on_hull), -first.start)
    triangles = np.vstack(
        [pocket_triangles(plan, on_hull), _zipped(rings, on_ring, len(plan), total)]
    )
    # Step 3: heights for every vertex outside the border; the border keeps its own.
    outside = np.vstack([r.plan for r in rings[1:]])
    distance_m = np.concatenate(
        [np.zeros(len(plan))] + [np.full(len(r.u), r.distance_m) for r in rings[1:]]
    )
    xz = np.c_[outside[:, 0], -outside[:, 1]]
    near, far, names = chosen_heights(
        (sources.heights, far_field(sources.artefact)), sources.shape, xz
    )
    model = replace(options.heights, near=near, far=far)
    seam = Seam(border[on_ring], first.u, total)
    spots = Spots(xz, np.concatenate([r.u for r in rings[1:]]), distance_m[len(plan) :])
    heights = terrain_heights(model, seam, spots)
    if options.relief_detail:
        heights = heights + relief_detail(xz, spots.distance_m)
    positions = np.vstack([border, np.c_[xz[:, 0], heights, xz[:, 1]]])
    # Step 4: erosion on the working grid, handed back to the vertices.
    work = eroded_grid([(positions, triangles), *pieces], hull, options.erosion)
    if work is not None:
        positions[len(border) :, 1] += work.change_at(xz[:, 0], xz[:, 1])
    cover = LandCoverMap.from_artefact(sources.artefact)
    masks = work_masks(work) if work is not None else None
    shared = (len(border), cover, len(rings) - 1, hull, rings[-1], names, work, masks)
    return TerrainBuild(positions, triangles, distance_m, *shared)


def eroded_grid(
    meshes: list[Piece], hull: np.ndarray, erosion: ErosionOptions | None
) -> WorkingGrid | None:
    """The working grid `meshes` are eroded on inside `hull`; None when erosion is off."""
    if erosion is None or erosion.strength <= 0.0:
        return None
    return working_grid(meshes, hull, erosion)


def _zipped(rings: list[Ring], on_ring: np.ndarray, border_count: int, total: float) -> np.ndarray:
    """(m, 3) vertex indices of the zipper between each pair of neighbouring rings.

    Ring 0's vertex i is border vertex `on_ring[i]`; the other rings follow the border
    in the vertex list, one after another. `total` is the hull's perimeter.
    """
    starts = np.cumsum([border_count] + [len(r.u) for r in rings[1:]])
    index = [on_ring] + [starts[k] + np.arange(len(r.u)) for k, r in enumerate(rings[1:])]
    out = []
    for k in range(len(rings) - 1):
        pairs = zipper(rings[k], rings[k + 1], total)
        out.append(np.where(pairs[..., 0] == 0, index[k][pairs[..., 1] % len(index[k])],
                            index[k + 1][pairs[..., 1] % len(index[k + 1])]))  # fmt: skip
    return np.vstack(out)


def far_field(artefact: TerrainArtefact | None) -> GridField | None:
    """The artefact's heights as a field, or None."""
    if artefact is None:
        return None
    grid = artefact.grid
    return GridField(grid.origin_m, grid.spacing_m, artefact.heights.astype(np.float64))
